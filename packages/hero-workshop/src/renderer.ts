import { bounds, type Frame, type Atlas, type Region } from "./pose";

// Positions are in Spine's Y-up coordinates. Texture V starts at the top of the PNG.
export function renderer(canvas: HTMLCanvasElement, image: HTMLImageElement) {
  const gl = canvas.getContext("webgl", {
    alpha: true,
    premultipliedAlpha: true,
    antialias: true,
    preserveDrawingBuffer: true,
  });
  if (!gl) throw Error("未启用 WebGL，仍可查看图集");
  const program = gl.createProgram()!;
  function shader(type: number, source: string) {
    const s = gl!.createShader(type)!;
    gl!.shaderSource(s, source);
    gl!.compileShader(s);
    gl!.attachShader(program, s);
    gl!.deleteShader(s);
  }
  shader(
    gl.VERTEX_SHADER,
    `attribute vec4 point;
 uniform vec4 view;
 varying vec2 tex;
 void main(){tex=point.zw;gl_Position=vec4((point.xy-view.xy)*view.zw,0.,1.);}`,
  );
  shader(
    gl.FRAGMENT_SHADER,
    `precision mediump float;
 varying vec2 tex;
 uniform sampler2D page;
 uniform vec4 tint;
 void main(){vec4 pixel=texture2D(page,tex);gl_FragColor=vec4(pixel.rgb*tint.rgb,pixel.a)*tint.a;}`,
  );
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS))
    throw Error("无法初始化网格渲染器");
  gl.useProgram(program);
  const view = gl.getUniformLocation(program, "view"),
    tint = gl.getUniformLocation(program, "tint");
  const tex = gl.createTexture(),
    buf = gl.createBuffer();
  gl.bindTexture(gl.TEXTURE_2D, tex);
  gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, true);
  gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR);
  for (const key of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T])
    gl.texParameteri(gl.TEXTURE_2D, key, gl.CLAMP_TO_EDGE);
  if (gl.getError()) throw Error("显卡无法加载此尺寸的图集");
  gl.enable(gl.BLEND);
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  const loc = gl.getAttribLocation(program, "point");
  gl.vertexAttribPointer(loc, 4, gl.FLOAT, false, 0, 0);
  gl.enableVertexAttribArray(loc);
  let data = new Float32Array(0);
  return {
    draw(
      frame: Frame,
      box: ReturnType<typeof bounds>,
      focus: string,
      overlay: HTMLCanvasElement,
      showBones: boolean,
      zoom: number,
    ) {
      const w = canvas.width,
        h = canvas.height,
        k = 0.85 * Math.min(w / box.w, h / box.h) * zoom;
      gl.viewport(0, 0, w, h);
      gl.clear(gl.COLOR_BUFFER_BIT);
      gl.uniform4f(view, box.cx, box.cy, (2 * k) / w, (2 * k) / h);
      const size = frame.layers.reduce((n, l) => n + l.tri.length * 4, 0);
      if (data.length < size) data = new Float32Array(size);
      let i = 0;
      for (const l of frame.layers)
        for (const j of l.tri) {
          for (let n = 0; n < 4; n++) data[i++] = l.vertices[j * 4 + n];
        }
      gl.bufferData(gl.ARRAY_BUFFER, data, gl.DYNAMIC_DRAW);
      let offset = 0;
      for (const l of frame.layers) {
        const [r, g, b, a] = l.color;
        gl.uniform4f(
          tint,
          r,
          g,
          b,
          a * (focus && l.region.file !== focus ? 0.16 : 1),
        );
        gl.blendFunc(gl.ONE, l.blend === 1 ? gl.ONE : gl.ONE_MINUS_SRC_ALPHA);
        gl.drawArrays(gl.TRIANGLES, offset, l.tri.length);
        offset += l.tri.length;
      }
      const ctx = overlay.getContext("2d")!;
      ctx.clearRect(0, 0, w, h);
      if (!showBones) return;
      ctx.save();
      ctx.translate(w / 2, h / 2);
      ctx.scale(k, -k);
      ctx.translate(-box.cx, -box.cy);
      const px = devicePixelRatio / k;
      ctx.strokeStyle = "#f5c17b";
      ctx.fillStyle = "#201d1a";
      ctx.lineWidth = 1.4 * px;
      for (const m of frame.matrices) {
        if (!m.length) continue;
        ctx.beginPath();
        ctx.moveTo(m.x, m.y);
        ctx.lineTo(m.x + m.a * m.length, m.y + m.c * m.length);
        ctx.stroke();
        ctx.beginPath();
        ctx.arc(m.x, m.y, 2.7 * px, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
      }
      ctx.restore();
    },
    dispose() {
      gl.deleteTexture(tex);
      gl.deleteBuffer(buf);
      gl.deleteProgram(program);
    },
  };
}
export function showAtlas(
  canvas: HTMLCanvasElement,
  image: HTMLImageElement,
  atlas: Atlas,
  focus: string,
  zoom: number,
) {
  const ctx = canvas.getContext("2d")!,
    w = canvas.width,
    h = canvas.height;
  const scale = 0.92 * Math.min(w / atlas.width, h / atlas.height) * zoom;
  ctx.clearRect(0, 0, w, h);
  ctx.save();
  ctx.translate((w - atlas.width * scale) / 2, (h - atlas.height * scale) / 2);
  ctx.scale(scale, scale);
  ctx.drawImage(image, 0, 0);
  ctx.lineWidth = devicePixelRatio / scale;
  for (const r of atlas.regions) {
    const a = r.rotate ? r.h : r.w,
      b = r.rotate ? r.w : r.h;
    ctx.strokeStyle = r.file === focus ? "#f5c17b" : "#ffffff44";
    if (focus && r.file !== focus) {
      ctx.fillStyle = "#131419af";
      ctx.fillRect(r.x, r.y, a, b);
    }
    ctx.strokeRect(r.x, r.y, a, b);
  }
  ctx.restore();
}
export function thumb(
  canvas: HTMLCanvasElement,
  image: HTMLImageElement,
  r: Region,
) {
  const c = canvas.getContext("2d")!,
    s = Math.min(canvas.width / r.w, canvas.height / r.h);
  c.clearRect(0, 0, canvas.width, canvas.height);
  c.save();
  c.translate(canvas.width / 2, canvas.height / 2);
  if (r.rotate) c.rotate(Math.PI / 2);
  const w = r.rotate ? r.h : r.w,
    h = r.rotate ? r.w : r.h;
  c.drawImage(image, r.x, r.y, w, h, (-w * s) / 2, (-h * s) / 2, w * s, h * s);
  c.restore();
}
