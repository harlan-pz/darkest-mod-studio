"""MSVC x64 regression runner. All generated files live in a new temporary folder."""
import hashlib
import shutil
import subprocess
import tarfile
import tempfile
from pathlib import Path

here = Path(__file__).resolve().parent
root = here.parents[1]
pkg = root / 'packages/dme'
mod = root / 'mods/RandomTrinkets/dme'
ref = here / 'reference07'
archive = pkg / 'vendor/lua-5.4.8.tar.gz'
sha = '4f18ddae154e793e46eeab727c59ef1c0c0c2b744e7b94219710d76f530629ae'


def run(*args, **opts):
    subprocess.run(args, check=True, **opts)


def main():
    if hashlib.sha256(archive.read_bytes()).hexdigest() != sha:
        raise ValueError('Unexpected Lua archive')
    with tempfile.TemporaryDirectory(prefix='dme-regression-') as path:
        tmp = Path(path)
        with tarfile.open(archive) as tar:
            tar.extractall(tmp)
        src = tmp / 'lua-5.4.8/src'
        cl = ['cl', '/nologo', '/std:c11', '/O2', '/MD', '/utf-8',
              '/D_CRT_SECURE_NO_WARNINGS', '/I', src]
        # The standalone interpreter loads the test script from disk.
        # Link only the restricted library subset for the embedded host test.
        sources = sorted(p for p in src.glob('*.c') if p.name != 'luac.c')
        run(*cl, *sources, '/Fe:lua.exe', cwd=tmp)
        omitted = {'lua', 'linit', 'ldblib', 'liolib', 'loadlib', 'loslib', 'lcorolib'}
        objects = [tmp / (p.stem + '.obj') for p in sources if p.stem not in omitted]
        run(*cl, here / 'runtime.c', *objects, '/Fe:host.exe', cwd=tmp)
        run(tmp / 'host.exe', cwd=tmp)
        import catalog
        run(*cl, here / 'catalog.c', *objects, '/Fe:catalog.exe', cwd=tmp)
        catalog.test(tmp, mod)
        run(*cl, here / 'test_steam.c', cwd=tmp)
        run(tmp / 'test_steam.exe', here / 'test_v1.ini', cwd=tmp)
        shutil.copyfile(ref / 'loot.ini', tmp / 'loot.ini')
        shutil.copyfile(mod / 'affixes.bin', tmp / 'affixes.bin')
        run(*cl, ref / 'test_v3.c', cwd=tmp)
        run(tmp / 'test_v3.exe', tmp / 'loot.ini', cwd=tmp)
        run(*cl, ref / 'vectors.c', cwd=tmp)
        with (tmp / 'vectors.txt').open('wb') as f:
            run(tmp / 'vectors.exe', cwd=tmp, stdout=f)
        run(tmp / 'lua.exe', here / 'differential.lua', tmp / 'vectors.txt', cwd=mod)


if __name__ == '__main__':
    main()
