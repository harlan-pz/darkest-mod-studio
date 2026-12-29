"""Build a disposable set of mounted roots. Local libraries are opt-in, read only."""
import json
import os
import shutil
import subprocess
import xml.etree.ElementTree as ET
from pathlib import Path


def test(tmp, mod):
    game = tmp / 'steamapps/common/Game'
    game.mkdir(parents=True)
    shutil.copytree(mod,game/'module')
    shutil.copyfile(Path(__file__).with_suffix('.lua'), game/'module/main.lua')
    steam = tmp / 'steamapps/workshop/content/262060'
    names, ids = [], set()
    real = os.getenv('DME_CATALOG_GAME')
    if real:
        root = Path(real)
        for folder, dest in [(root/'mods', game/'mods'),
                             (root.parent.parent/'workshop/content/262060',steam)]:
            for src in sorted(folder.iterdir()):
                files=list(src.glob('trinkets/*.entries.trinkets.json'))
                if not files or not (src/'project.xml').is_file():
                    continue
                name=ET.parse(src/'project.xml').getroot().findtext('Title')
                names.append('s'+src.name if dest==steam else 'l'+name)
                for f in files:
                    for t in json.loads(f.read_text(encoding='utf-8-sig'))['entries']:
                        if t['rarity']!='kickstarter':
                            ids.add(t['id'])
                for pattern in ['project.xml','trinkets/*.entries.trinkets.json','shared/buffs/*.buffs.json',
                                'localization/*schinese.loc*','localization/*english.loc*']:
                    for f in src.glob(pattern):
                        target=dest/src.name/f.relative_to(src)
                        target.parent.mkdir(exist_ok=True,parents=True)
                        shutil.copyfile(f,target)
    else:
        names=['l石 & Jade','s444']
        ids={'probe_plain','probe_unique'}
        for place, title, rows in [
            (game/'mods/example','石 &amp; Jade',[
                dict(id='probe_plain',buffs=['swift'],limit=0,rarity='very_rare'),
                dict(id='probe_ks',rarity='kickstarter'),
                dict(id='focus_ring',rarity='custom')]),
            (game/'mods/off','Inactive',[dict(id='probe_inactive')]),
            (steam/'444','Remote',[dict(id='probe_unique',hero_class_requirements=['abc'],
                rarity='unknown',limit=1),dict(id='probe_plain',limit=1)])]:
            (place/'trinkets').mkdir(parents=True)
            (place/'project.xml').write_text(f'<project><Title>{title}</Title></project>',encoding='utf8')
            (place/'trinkets/a.entries.trinkets.json').write_text(json.dumps(dict(entries=rows)),encoding='utf-8-sig')
            (place/'trinkets/b.entries.trinkets.json').write_text('{"entries":[{"id":"broken"}')
        buffs=game/'mods/example/shared/buffs'
        buffs.mkdir(parents=True)
        (buffs/'probe.buffs.json').write_text('{"buffs":[{"id":"swift","stat_sub_type":"speed_rating"}]}')
    (game/'mounts.txt').write_text('\n'.join(names),encoding='utf8')
    (game/'expected.txt').write_text('\n'.join(sorted(ids)),encoding='utf8')
    run=subprocess.run([tmp/'catalog.exe'],cwd=game,timeout=60)
    if run.returncode:
        print((game/'dme.log').read_text(encoding='utf8',errors='replace'))
    run.check_returncode()
