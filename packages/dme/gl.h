/* One transparent surface, composited immediately before SDL swaps. All calls
   stay on the game render thread. No SDL renderer or extra window. */
#pragma once
#include "SDL_opengl.h"
#pragma comment(lib, "opengl32.lib")
enum { FW = 1280, FH = 720 };
static uint32_t *canvas;
#define API_LIST(X)                                                                                    \
    X(GLCREATEPROGRAM, CreateProgram)                                                                  \
    X(GLCREATESHADER, CreateShader) X(GLSHADERSOURCE, ShaderSource) X(GLCOMPILESHADER, CompileShader)  \
        X(GLATTACHSHADER, AttachShader) X(GLLINKPROGRAM, LinkProgram) X(GLGETPROGRAMIV, GetProgramiv)  \
            X(GLUSEPROGRAM, UseProgram) X(GLDELETESHADER, DeleteShader)                                \
                X(GLDELETEPROGRAM, DeleteProgram) X(GLGENVERTEXARRAYS, GenVertexArrays)                \
                    X(GLBINDVERTEXARRAY, BindVertexArray) X(GLACTIVETEXTURE, ActiveTexture)            \
                        X(GLBLENDFUNCSEPARATE, BlendFuncSeparate)                                      \
                            X(GLBLENDEQUATIONSEPARATE, BlendEquationSeparate)                          \
                                X(GLBINDBUFFER, BindBuffer)
#define DECL(t, n) static PFN##t##PROC fg##n;
API_LIST(DECL)
#undef DECL
static GLuint fg_tex, fg_program, fg_vao;
static int panel_gl(void) {
    static SDL_GLContext context;
    SDL_GLContext c = SDL_GL_GetCurrentContext();
    if (!c) return 0;
    if (c == context) return fg_program != 0;
    context = c;
    fg_program = 0;
#define LOAD(t, n)                                                                                     \
    if (!(fg##n = (PFN##t##PROC)SDL_GL_GetProcAddress("gl" #n))) return 0;
    API_LIST(LOAD)
#undef LOAD
    if (!canvas) canvas = calloc(FW * FH, 4);
    if (!canvas) return 0;
    const char *shaders[] = {
        "#version 130\nout vec2 uv;void "
        "main(){uv=vec2(gl_VertexID&1,gl_VertexID>>1);gl_Position=vec4(uv.x*2.-1.,1.-uv.y*2.,0.,1.);}",
        "#version 130\nin vec2 uv;uniform sampler2D tex;out vec4 color;void "
        "main(){color=texture(tex,uv);}"};
    GLuint p = fgCreateProgram();
    for (int i = 0; i < 2; i++) {
        GLuint s = fgCreateShader(i ? GL_FRAGMENT_SHADER : GL_VERTEX_SHADER);
        fgShaderSource(s, 1, &shaders[i], NULL);
        fgCompileShader(s);
        fgAttachShader(p, s);
        fgDeleteShader(s);
    }
    GLint ok = 0;
    fgLinkProgram(p);
    fgGetProgramiv(p, GL_LINK_STATUS, &ok);
    if (!ok) {
        fgDeleteProgram(p);
        return 0;
    }
    glGenTextures(1, &fg_tex);
    fgGenVertexArrays(1, &fg_vao);
    fg_program = p;
    return 2;
}
#undef API_LIST
static void panel_blit(int dirty, int x, int y, int w, int h) {
    GLint prog, vao, active, tex, vp[4], blend[6];
    const GLenum params[] = {GL_BLEND_SRC_RGB,   GL_BLEND_DST_RGB,      GL_BLEND_SRC_ALPHA,
                             GL_BLEND_DST_ALPHA, GL_BLEND_EQUATION_RGB, GL_BLEND_EQUATION_ALPHA};
    const GLenum flags[] = {GL_SCISSOR_TEST, GL_DEPTH_TEST, GL_STENCIL_TEST, GL_CULL_FACE, GL_BLEND};
    GLboolean saved[5];
    for (int i = 0; i < 5; i++) {
        saved[i] = glIsEnabled(flags[i]);
        glDisable(flags[i]);
    }
    for (int i = 0; i < 6; i++)
        glGetIntegerv(params[i], blend + i);
    glGetIntegerv(GL_CURRENT_PROGRAM, &prog);
    glGetIntegerv(GL_VERTEX_ARRAY_BINDING, &vao);
    glGetIntegerv(GL_VIEWPORT, vp);
    glGetIntegerv(GL_ACTIVE_TEXTURE, &active);
    fgActiveTexture(GL_TEXTURE0);
    glGetIntegerv(GL_TEXTURE_BINDING_2D, &tex);
    glBindTexture(GL_TEXTURE_2D, fg_tex);
    if (dirty) {
        const GLenum unpack[] = {GL_UNPACK_ROW_LENGTH, GL_UNPACK_SKIP_ROWS, GL_UNPACK_SKIP_PIXELS,
                                 GL_UNPACK_ALIGNMENT};
        GLint old[4], pbo;
        glGetIntegerv(GL_PIXEL_UNPACK_BUFFER_BINDING, &pbo);
        if (pbo) fgBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);
        for (int i = 0; i < 4; i++) {
            glGetIntegerv(unpack[i], old + i);
            glPixelStorei(unpack[i], i == 3 ? 4 : 0);
        }
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, FW, FH, 0, GL_BGRA, GL_UNSIGNED_BYTE, canvas);
        for (int i = 0; i < 4; i++)
            glPixelStorei(unpack[i], old[i]);
        if (pbo) fgBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbo);
    }
    glViewport(x, y, w, h);
    glEnable(GL_BLEND);
    fgBlendEquationSeparate(GL_FUNC_ADD, GL_FUNC_ADD);
    fgBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
    fgUseProgram(fg_program);
    fgBindVertexArray(fg_vao);
    glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
    fgBindVertexArray(vao);
    fgUseProgram(prog);
    glViewport(vp[0], vp[1], vp[2], vp[3]);
    glBindTexture(GL_TEXTURE_2D, tex);
    fgActiveTexture(active);
    fgBlendFuncSeparate(blend[0], blend[1], blend[2], blend[3]);
    fgBlendEquationSeparate(blend[4], blend[5]);
    for (int i = 0; i < 5; i++)
        if (saved[i])
            glEnable(flags[i]);
        else
            glDisable(flags[i]);
}
