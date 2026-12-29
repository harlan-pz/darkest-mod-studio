"""Build the optional DMS component. Accept only the pinned SDL release."""
import shutil
import sys
from pathlib import Path
from build_lab import build

base = Path(__file__).resolve().parent
work = Path(sys.argv[2]).resolve()
dll = build(Path(sys.argv[1]), work, "steam.c")
out = base / "dist"
out.mkdir(exist_ok=True)
license_file = work / 'LICENSE.txt'
license_file.write_bytes((work/'SDL2-2.30.9/LICENSE.txt').read_bytes()+b'\nLua 5.4.8\n'+(base/'vendor/LUA-LICENSE.txt').read_bytes())
for src in (license_file, dll):
    target = out / src.name
    shutil.copyfile(src, target.with_suffix(".part"))
    target.with_suffix(".part").replace(target)
