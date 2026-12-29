"""Compile the reviewed design snapshot into a declarative DME table and DD1 buffs."""
import json
from pathlib import Path
import struct

repo = Path(__file__).resolve().parents[2]
out = repo/'mods/RandomTrinkets'
source = json.loads((repo/'docs/饰品词条池/data.json').read_text('utf8'))
# DD uses zero-based ranks and fractions for life (but raw torch levels).
conditions = {
    'open': ('firstroundonly',0,''), 'light': ('lightabove',75,''),
    'dark': ('lightbelow',25,''), 'low': ('hpbelow',.4,''),
    'healthy': ('hpabove',.99,''), 'front': ('in_rank',0,''),
    'back': ('in_rank',3,''), 'guard': ('is_guarding',0,''),
    'camp': ('in_camp',0,''), 'riposte': ('riposte',0,''),
    'melee': ('meleeonly',0,''), 'ranged': ('rangedonly',0,''),
    'mark': ('actorStatus',0,'tagged'), 'bleeding': ('actorStatus',0,'bleeding'),
    'poison': ('actorStatus',0,'poisoned'), 'stunned': ('actorStatus',0,'stunned'),
}
def definition(a, v, name):
    k=a['id']
    stat=a['stat']
    if stat in ('attack_rating','speed_rating','defense_rating','crit_chance','protection_rating'):
        typ,sub='combat_stat_add',stat
    elif stat in ('damage_low','max_hp'):
        typ,sub='combat_stat_multiply',stat
    elif k.startswith('r_') or k in ('death','trap'):
        typ,sub='resistance',stat
    elif k=='eat':
        typ,sub='hp_heal_received_percent','eat'
    else:
        typ,sub=stat,''
    condition=('always',0,'')
    if a['family']!=k:
        condition=('monsterType',0,k[3:]) if k.startswith('vs_') else conditions[k.split('_')[0]]
    rule,n,s=condition
    return dict(id=name,stat_type=typ,stat_sub_type=sub,amount=v if stat=='speed_rating' else v/100,
                remove_if_not_active=False,rule_type=rule,is_false_rule=False,rule_data=dict(float=n,string=s))

def hashid(text):
    h=0
    for b in text.encode():h=(h*53+b)&0xffffffff
    return h

def field(text,size):
    b=text.encode()
    if len(b)>=size: raise ValueError(text)
    return b.ljust(size,b'\0')

def limits(a,t):
    span=source['B'][a['band']][t]
    if not span:return (0,0)
    signs=a['sign'] if t else -a['sign']
    nums=[signs*int(x) for x in span.split('-')]
    return min(nums),max(nums)

# Instance buffs signal combat events through native effect lists. Hidden
# transient buffs live on the recipient, with a distinct ID per tier.
EVENTS = {
    'finish': 'kill_performer', 'aid': 'friendly', 'grit': 'was_hit',
    'sidestep': 'on_dodge', 'guarded': 'was_hit', 'clear': 'was_hit',
}

def event_definition(a, tier, name, defs, effects):
    key = a['id']
    signal = f'rt4_{key}_{tier}'
    target = 'target' if key == 'aid' else 'performer'
    effect = f'RT4 {key} {tier}'
    proxy = dict(id='meta', family='meta', stat='speed_rating')
    item = definition(proxy, 0, name)
    item['has_description'] = False
    item[EVENTS[key] + '_additional_effect_ids'] = [effect]
    defs.append(item)
    marker = definition(proxy, 0, signal)
    marker.update(has_description=False, is_clear_debuff_valid=False, suppress_apply_poptext=True)
    if key in ('sidestep', 'guarded'):
        marker.update(stat_sub_type='defense_rating' if key == 'sidestep' else 'protection_rating',
                      remove_on_battle_complete=True)
        duration = '.duration 2'
    else:
        duration = '.duration 1 .buff_duration_type combat_end'
    defs.append(marker)
    hit = 'false' if key == 'sidestep' else 'true'
    miss = 'true' if key in ('finish','sidestep','aid') else 'false'
    effects.append(f'effect: .name "{effect}" .target "{target}" .chance 100% .buff_ids "{signal}" '
                   f'{duration} .on_hit {hit} .on_miss {miss} .queue true .can_apply_on_death true')

def emit():
    effects=[]
    defs=[]
    caps=[]
    # A distinct, zero-effect buff persists capacity without changing item IDs.
    for cap in range(6,16):
        name=f'RT3_CAP_{cap}'
        marker=definition(dict(id='meta',family='meta',stat='speed_rating'),0,name)
        marker['has_description']=False
        defs.append(marker)
        caps.append(hashid(name))
    aff=source['A']
    items=source['I']
    order={a['id']:i for i,a in enumerate(aff)}
    pool=bytearray(struct.pack('<8sHH10I',b'DMELOOT4',len(aff),len(items),*caps))
    for a in aff:
        k=a['id']
        limits6=[limits(a,i) for i in range(6)]
        pool+=field(k,24)+field(a['n'],48)
        pool+=struct.pack('<4B12b',order[a['family']],a['w'],a['unit']=='%',a['stat']=='damage_low',
                          *(x for pair in limits6 for x in pair))
        pool+=bytes(source['weights'][a['mask']])
        for tier,(lo,hi) in enumerate(limits6):
            if not lo:continue
            for value in range(lo,hi+1):
                name=f'RT3_{k}_{tier}_{abs(value)}'
                if k in EVENTS:
                    event_definition(a,tier,name,defs,effects)
                    continue
                x=definition(a,value,name)
                defs.append(x)
                if a['stat']=='damage_low':
                    defs.append(dict(x,id=name+'_H',stat_sub_type='damage_high'))
    for t in items:
        pool+=field(t['id'],64)+field(t['n'],112)
        # Integer weights in tenths of a percent.
        pool+=struct.pack('<10H',*(round(x*10) for x in source['P'][t['group']]))
        pool+=bytes(source['weights'][t['profile']])
        pool+=bytes((5 if a['tag'] in t['tags'] else 4) if a['id'] in t['fun'] else 1 if a['id'] in t['nat'] else 2 if a['id'] in t['typ'] else 3 if a['id'] in t['cand'] else 0 for a in aff)
        pool+=bytes(int(d['id'] in t['donors']) for d in items)
    assert len({hashid(d['id']) for d in defs})==len(defs)
    (out/'effects').mkdir(exist_ok=True)
    (out/'effects/rt4.effects.darkest').write_text('\n'.join(effects)+'\n',encoding='utf8')
    folder=out/'shared/buffs'
    folder.mkdir(parents=True,exist_ok=True)
    (folder/'rt3.buffs.json').write_text('{"buffs":[\n'+',\n'.join(json.dumps(x,separators=(',',':')) for x in defs)+'\n]}\n',encoding='utf8')
    (out/'dme/affixes.bin').write_bytes(pool)
    # Metadata for restricting compatible donors to the base hero's class.
    classes = ''.join(f"{t['id']}\t{t['h']}\n" for t in items if t['h'])
    (out/'dme/classes.tsv').write_text(classes, encoding='utf8')
    gates = ''.join(f"gate\t{a['id']}\t{a['gate']}\n" for a in aff if a['gate'])
    gates += ''.join(f"hero\t{hero}\t{','.join(skills)}\n" for hero, skills in source['cap'].items())
    (out/'dme/gates.tsv').write_text(gates, encoding='utf8')
    hints = ''.join(f"{a['id']}\t{a['when']}\n" for a in aff)
    (out/'dme/conditions.tsv').write_text(hints, encoding='utf8')
    colours=out/'colours'
    colours.mkdir(exist_ok=True)
    (colours/'rt3.colours.darkest').write_text('colour: .id "dme_tip_t0" .rgba #ea8279\n'+(repo/'tools/random-trinkets/dme_preview.colours.darkest').read_text(),encoding='utf8')
    print(len(aff),'attributes,',len(items),'items,',len(defs),'native buffs')
if __name__=='__main__':emit()
