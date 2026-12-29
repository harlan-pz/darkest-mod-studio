"""Build an isolated SDL2 + DME test DLL with MSVC x64. Never install it."""
import hashlib
import subprocess
import sys
import tarfile
from pathlib import Path

SDL_SHA256 = "24b574f71c87a763f50704bbb630cbe38298d544a1f890f099a4696b1d6beba4"


def build(archive, dest, adapter_name="lab.c"):
    if hashlib.sha256(archive.read_bytes()).hexdigest() != SDL_SHA256:
        raise ValueError("Expected the official SDL2-2.30.9.tar.gz release")
    dest = dest.resolve()
    dest.mkdir(parents=True, exist_ok=False)
    with tarfile.open(archive, "r:gz") as tar:
        # Only extract the exact pinned release verified above.
        tar.extractall(dest)
    src = dest / "SDL2-2.30.9"
    video = src / "src/video/SDL_video.c"
    code = video.read_text(encoding="utf-8")
    point = "    SDL_GL_SwapWindowWithResult(window);"
    if code.count(point) != 1:
        raise ValueError("Unexpected SDL video source")
    call = "    extern void dme_lab_frame(void);\n    dme_lab_frame();\n"
    video.write_text(code.replace(point, call + point), encoding="utf-8")
    if adapter_name == "steam.c":
        events = src / "src/events/SDL_events.c"
        code = events.read_text(encoding="utf-8")
        push = "int SDL_PushEvent(SDL_Event *event)\n{\n"
        if code.count(push) != 1:
            raise ValueError("Unexpected SDL event source")
        gate = "    extern int dme_ui_event(SDL_Event *);\n    if (dme_ui_event(event)) return 0;\n"
        events.write_text(code.replace(push, push + gate), encoding="utf-8")
    if adapter_name not in ("lab.c", "steam.c"):
        raise ValueError("Unknown adapter")
    package = Path(__file__).resolve().parent
    adapter = (package if adapter_name == "steam.c" else package.parents[1] / "tests/dme/experiments") / adapter_name
    with (src / "CMakeLists.txt").open("a", encoding="utf-8") as f:
        f.write(f'\ntarget_sources(SDL2 PRIVATE "{adapter.as_posix()}")\nset_source_files_properties("{adapter.as_posix()}" PROPERTIES COMPILE_OPTIONS "/utf-8")\n')
    if adapter_name == 'steam.c':
        lua = adapter.parent / 'vendor/lua-5.4.8.tar.gz'
        if hashlib.sha256(lua.read_bytes()).hexdigest() != '4f18ddae154e793e46eeab727c59ef1c0c0c2b744e7b94219710d76f530629ae':
            raise ValueError('Lua source archive does not match pinned release')
        with tarfile.open(lua, 'r:gz') as tar:
            tar.extractall(dest)
        engine = dest / 'lua-5.4.8/src'
        omit = {'lua.c','luac.c','linit.c','ldblib.c','liolib.c','loadlib.c','loslib.c','lcorolib.c'}
        files = ' '.join(f'"{p.as_posix()}"' for p in sorted(engine.glob('*.c')) if p.name not in omit)
        with (src / 'CMakeLists.txt').open('a',encoding='utf8') as f:
            f.write(f'\ntarget_include_directories(SDL2 PRIVATE "{engine.as_posix()}")\ntarget_sources(SDL2 PRIVATE {files})\n')
    out = dest / "native"
    subprocess.run(["cmake", "-S", src, "-B", out, "-G", "Ninja",
                    "-DCMAKE_BUILD_TYPE=Release", "-DSDL_SHARED=ON",
                    "-DSDL_STATIC=OFF", "-DSDL_LIBC=ON", "-DSDL_TEST=OFF",
                    "-DSDL_TESTS=OFF"], check=True)
    subprocess.run(["cmake", "--build", out, "--target", "SDL2", "--parallel", "6"],
                   check=True)
    print(out / "SDL2.dll")
    return out / "SDL2.dll"


if __name__ == "__main__":
    build(*(Path(arg) for arg in sys.argv[1:]))
