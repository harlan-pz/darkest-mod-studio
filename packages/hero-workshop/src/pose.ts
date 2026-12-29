import type { Rig, Track } from "./spine";
export type Region = {
  name: string;
  file: string;
  rotate: boolean;
  x: number;
  y: number;
  w: number;
  h: number;
  ow: number;
  oh: number;
  dx: number;
  dy: number;
};
export type Atlas = { width: number; height: number; regions: Region[] };
const rad = Math.PI / 180;
const wrap = (n: number) => n - 360 * Math.floor((n + 180) / 360);
function cubic(x: number, c1: number, c2: number) {
  const y = 1 - x;
  return 3 * y * y * x * c1 + 3 * y * x * x * c2 + x * x * x;
}
function sample(track: Track, t: number) {
  const keys = track.keys;
  if (t < keys[0].t) return;
  let left = 0,
    right = keys.length;
  while (right - left > 1) {
    const m = (left + right) >> 1;
    if (keys[m].t <= t) left = m;
    else right = m;
  }
  const a = keys[left],
    b = keys[right];
  let f = 0;
  if (b && a.curve?.length !== 0) {
    f = (t - a.t) / (b.t - a.t);
    if (a.curve) {
      const [x1, y1, x2, y2] = a.curve;
      let l = 0,
        h = 1;
      for (let j = 0; j < 12; j++) {
        const mid = (l + h) / 2;
        if (cubic(mid, x1, x2) < f) l = mid;
        else h = mid;
      }
      f = cubic((l + h) / 2, y1, y2);
    }
  }
  return { a, b, f };
}
type Bone = Rig["bones"][number];
type World = {
  length: number;
  x: number;
  y: number;
  sx: number;
  sy: number;
  angle: number;
  fx: number;
  fy: number;
  a: number;
  b: number;
  c: number;
  d: number;
};
function transform(m: World, x: number, y: number) {
  return [m.x + x * m.a + y * m.b, m.y + x * m.c + y * m.d];
}
function world(bones: Bone[], constraints: Rig["ik"]) {
  const matrices: World[] = [];
  function update(start: number) {
    for (let i = start; i < bones.length; i++) {
      const b = bones[i],
        p = matrices[b.parent];
      const [x, y] = p ? transform(p, b.x, b.y) : [b.x, b.y];
      const angle = b.angle + (p && b.rotate ? p.angle : 0);
      const sx = b.sx * (p && b.scale ? p.sx : 1),
        sy = b.sy * (p && b.scale ? p.sy : 1);
      const fx = (b.flipX ? -1 : 1) * (p?.fx ?? 1),
        fy = (b.flipY ? -1 : 1) * (p?.fy ?? 1);
      const c = Math.cos(angle * rad),
        s = Math.sin(angle * rad);
      matrices[i] = {
        length: b.length,
        x,
        y,
        angle,
        sx,
        sy,
        fx,
        fy,
        a: c * sx * fx,
        b: -s * sy * fx,
        c: s * sx * fy,
        d: c * sy * fy,
      };
    }
  }
  update(0);
  // Solve each chain in world space, then refresh the dependent transforms.
  for (const { joints, target, mix, bend } of constraints) {
    if (!mix || !joints.length) continue;
    const [i, j] = joints,
      p = matrices[i],
      goal = matrices[target];
    const dx = (goal.x - p.x) * p.fx,
      dy = (goal.y - p.y) * p.fy;
    let aim = Math.atan2(dy, dx) / rad;
    if (j === undefined) {
      bones[i].angle += mix * wrap(aim - p.angle);
      update(i);
      continue;
    }
    const q = matrices[j];
    const ux = (q.x - p.x) * p.fx,
      uy = (q.y - p.y) * p.fy;
    const l1 = Math.hypot(ux, uy),
      l2 = Math.abs(bones[j].length * q.sx);
    if (!l1 || !l2) continue;
    const cos = (dx * dx + dy * dy - l1 * l1 - l2 * l2) / (2 * l1 * l2);
    const elbow =
      (bend === 1 ? 1 : -1) * Math.acos(Math.min(1, Math.max(-1, cos)));
    aim -= Math.atan2(l2 * Math.sin(elbow), l1 + l2 * Math.cos(elbow)) / rad;
    const delta = wrap(aim - Math.atan2(uy, ux) / rad);
    bones[i].angle += mix * delta;
    bones[j].angle +=
      mix * wrap(aim + elbow / rad - q.angle - (bones[j].rotate ? delta : 0));
    update(i);
  }
  return matrices;
}
export function pose(rig: Rig, atlas: Atlas, clip: number, t: number) {
  const bones = rig.bones.map((b) => ({ ...b })),
    slots = rig.slots.map((s) => ({ ...s })),
    ik = rig.ik.map((i) => ({ ...i }));
  let order = slots.map((_, i) => i);
  const deform = new Map<string, ReturnType<typeof sample>>();
  for (const track of rig.clips[clip]?.tracks ?? []) {
    const k = sample(track, t);
    if (!k) continue;
    const { kind, index } = track,
      { a, b, f } = k;
    const mix = (i: number) => a.v[i] + (b ? f * (b.v[i] - a.v[i]) : 0);
    const bone = bones[index];
    switch (kind) {
      case "rotate":
        bone.angle += a.v[0] + (b ? f * wrap(b.v[0] - a.v[0]) : 0);
        break;
      case "translate":
        bone.x += mix(0);
        bone.y += mix(1);
        break;
      case "scale":
        bone.sx *= mix(0);
        bone.sy *= mix(1);
        break;
      case "flipX":
      case "flipY":
        bone[kind] = a.v[0];
        break;
      case "color":
        slots[index].color = [0, 1, 2, 3].map(mix);
        break;
      case "attachment":
        slots[index].attachment = a.name!;
        break;
      case "ik":
        ik[index].mix = mix(0);
        ik[index].bend = a.v[1];
        break;
      case "order":
        order = a.v;
        break;
      case "deform":
        deform.set(index + ":" + track.name, k);
        break;
    }
  }
  const matrices = world(bones, ik);
  const layers = [];
  for (const i of order) {
    const slot = slots[i],
      key = i + ":" + slot.attachment;
    const a =
      rig.skins[0]?.get(key) ?? rig.skins.find((s) => s.has(key))?.get(key);
    if (!a?.path || !a.tri.length) continue;
    const region = atlas.regions.find((r) => r.name === a.path);
    if (!region) throw Error("图集缺少附件 " + a.path);
    const r = region,
      m = matrices[slot.bone],
      def = deform.get(key);
    function offset(j: number) {
      if (!def) return 0;
      const { a, b, f } = def;
      const val = (v: number[]) => (j < v[0] ? 0 : (v[1 + j - v[0]] ?? 0));
      return val(a.v) * (1 - f) + (b ? val(b.v) * f : 0);
    }
    const vertices: number[] = [];
    let wi = 0;
    for (let n = 0; n < a.uv.length; n += 2) {
      const u = a.uv[n],
        v = a.uv[n + 1];
      let x = 0,
        y = 0;
      if (a.region) {
        const [cx, cy, sx, sy, angle, w, h] = a.region;
        const lx = ((r.dx + u * r.w) / r.ow - 0.5) * w * sx,
          ly = ((r.dy + (1 - v) * r.h) / r.oh - 0.5) * h * sy;
        const c = Math.cos(angle * rad),
          s = Math.sin(angle * rad);
        [x, y] = transform(m, cx + lx * c - ly * s, cy + lx * s + ly * c);
      } else if (a.weights.length) {
        for (const [joint, px, py, weight] of a.weights[n / 2]) {
          const [tx, ty] = transform(
            matrices[joint],
            px + offset(wi++),
            py + offset(wi++),
          );
          x += tx * weight;
          y += ty * weight;
        }
      } else {
        [x, y] = transform(m, a.xy[n] + offset(n), a.xy[n + 1] + offset(n + 1));
      }
      const tx = r.x + (r.rotate ? v * r.h : u * r.w),
        ty = r.y + (r.rotate ? (1 - u) * r.w : v * r.h);
      vertices.push(x, y, tx / atlas.width, ty / atlas.height);
    }
    layers.push({
      region,
      vertices,
      tri: a.tri,
      color: a.color.map((c, j) => c * slot.color[j]),
      blend: slot.blend,
    });
  }
  if (!layers.length) throw Error("此帧没有可显示的附件");
  return { layers, matrices };
}
export type Frame = ReturnType<typeof pose>;
export function bounds(frames: Frame[]) {
  let l = Infinity,
    r = -Infinity,
    b = Infinity,
    t = -Infinity;
  for (const frame of frames)
    for (const layer of frame.layers) {
      const v = layer.vertices;
      for (let j = 0; j < v.length; j += 4) {
        l = Math.min(l, v[j]);
        r = Math.max(r, v[j]);
        b = Math.min(b, v[j + 1]);
        t = Math.max(t, v[j + 1]);
      }
    }
  if (!Number.isFinite(l + r + b + t) || r <= l || t <= b)
    throw Error("动作范围无效");
  return { cx: (l + r) / 2, cy: (t + b) / 2, w: r - l, h: t - b };
}
