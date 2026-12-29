// DD uses the 2.1.27 binary layout, before region paths were interned.
class Reader {
  pos = 0;
  view: DataView;
  decoder = new TextDecoder();
  constructor(data: Uint8Array) {
    this.view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  }
  byte = () => this.view.getUint8(this.pos++);
  short = () => {
    this.pos += 2;
    return this.view.getUint16(this.pos - 2);
  };
  float = () => {
    this.pos += 4;
    const f = this.view.getFloat32(this.pos - 4);
    if (!Number.isFinite(f)) throw Error("无效坐标");
    return f;
  };
  int = () => {
    let n = 0;
    for (let i = 0; i < 35; i += 7) {
      const b = this.byte();
      n |= (b & 127) << i;
      if (b < 128) return n;
    }
    throw Error("无效索引");
  };
  str = () => {
    const n = this.int() - 1;
    if (n <= 0) return "";
    this.pos += n;
    return this.decoder.decode(
      new Uint8Array(this.view.buffer, this.view.byteOffset + this.pos - n, n),
    );
  };
  list = <T>(read: (i: number) => T, n = this.int()): T[] => {
    if (n < 0 || n > 200000 || n > this.view.byteLength - this.pos)
      throw Error("无效数组 " + n + " @" + this.pos);
    return Array.from({ length: n }, (_, i) => read(i));
  };
  color = () => this.list(() => this.byte() / 255, 4);
}
type Key = { t: number; v: number[]; curve?: number[]; name?: string };
export type Track = { kind: string; index: number; keys: Key[]; name?: string };
export type Attachment = {
  path: string;
  color: number[];
  uv: number[];
  tri: number[];
  xy: number[];
  weights: number[][][];
  region?: number[];
};
export function parse(data: Uint8Array) {
  const r = new Reader(data),
    { int, str, float, byte, list, color } = r;
  str();
  const version = str();
  if (version && version !== "2.1.27") throw Error("暂不支持 Spine " + version);
  float();
  float();
  const extra = byte();
  if (extra) str();
  const bones = list(() => {
    const b = {
      name: str(),
      parent: int() - 1,
      x: float(),
      y: float(),
      sx: float(),
      sy: float(),
      angle: float(),
      length: float(),
      flipX: byte(),
      flipY: byte(),
      scale: byte(),
      rotate: byte(),
    };
    if (extra) color();
    return b;
  });
  const ik = list(() => ({
    name: str(),
    joints: list(int),
    target: int(),
    mix: float(),
    bend: byte(),
  }));
  const slots = list(() => ({
    name: str(),
    bone: int(),
    color: color(),
    attachment: str(),
    blend: byte(),
  }));
  function attachment(key: string): Attachment {
    const name = str() || key,
      type = byte();
    const a: Attachment = {
      path: "",
      color: [1, 1, 1, 1],
      uv: [],
      tri: [],
      xy: [],
      weights: [],
    };
    if (type === 1) {
      list(float);
      return a;
    }
    a.path = str() || name;
    if (type === 0) {
      a.region = list(float, 7);
      a.uv = [0, 1, 0, 0, 1, 0, 1, 1];
      a.tri = [0, 1, 2, 2, 3, 0];
      a.color = color();
    } else if (type === 2 || type === 3) {
      a.uv = list(float);
      a.tri = list(r.short);
      if (type === 2) a.xy = list(float);
      else {
        const count = int();
        for (let i = 0; i < count;) {
          const n = float();
          i += 1 + 4 * n;
          a.weights.push(list(() => list(float, 4), n));
        }
      }
      a.color = color();
      int();
      if (extra) {
        list(int);
        float();
        float();
      }
    } else throw Error("附件类型 " + type + " @" + r.pos);
    return a;
  }
  function skin() {
    const map = new Map<string, Attachment>();
    list(() => {
      const slot = int();
      list(() => {
        const key = str();
        map.set(slot + ":" + key, attachment(key));
      });
    });
    return map;
  }
  const skins = [
    skin(),
    ...list(() => {
      str();
      return skin();
    }),
  ];
  const events = list(() => [str(), int(), float(), str()]);
  function clip() {
    const name = str(),
      tracks: Track[] = [];
    let duration = 0;
    function time() {
      const t = float();
      duration = Math.max(duration, t);
      return t;
    }
    function track(
      kind: string,
      index: number,
      frame: () => Omit<Key, "t">,
      interp = true,
      name?: string,
    ) {
      const count = int();
      const keys = list((i) => {
        const k: Key = { t: time(), ...frame() };
        if (interp && i < count - 1) {
          const type = byte();
          if (type === 1) k.curve = [];
          else if (type === 2) k.curve = list(float, 4);
          else if (type !== 0) throw Error("曲线类型 " + type + " @" + r.pos);
        }
        return k;
      }, count);
      if (keys.length) tracks.push({ kind, index, keys, name });
    }
    list(() => {
      const index = int();
      list(() => {
        const type = byte();
        if (type === 3)
          track("attachment", index, () => ({ name: str(), v: [] }), false);
        else if (type === 4) track("color", index, () => ({ v: color() }));
        else throw Error("插槽轨道 " + type + " @" + r.pos);
      });
    });
    list(() => {
      const index = int();
      list(() => {
        const type = byte(),
          kind = ["scale", "rotate", "translate", "", "", "flipX", "flipY"][
            type
          ];
        if (!kind) throw Error("骨骼轨道 " + type + " @" + r.pos);
        track(
          kind,
          index,
          () => ({ v: type >= 5 ? [byte()] : list(float, type === 1 ? 1 : 2) }),
          type < 5,
        );
      });
    });
    list(() => track("ik", int(), () => ({ v: [float(), byte()] })));
    list(() => {
      int();
      list(() => {
        const slot = int();
        list(() => {
          const key = str();
          track(
            "deform",
            slot,
            () => {
              const n = int(),
                start = n ? int() : 0;
              return { v: [start, ...list(float, n)] };
            },
            true,
            key,
          );
        });
      });
    });
    const order: Key[] = list(() => {
      const v = slots.map(() => -1),
        rest: number[] = [];
      let s = 0;
      list(() => {
        const slot = int();
        if (slot < s || slot >= slots.length) throw Error("图层索引错误");
        while (s < slot) rest.push(s++);
        const dest = s + int();
        if (dest < 0 || dest >= v.length) throw Error("图层偏移错误");
        v[dest] = s++;
      });
      while (s < slots.length) rest.push(s++);
      return { t: time(), v: v.map((i) => (i < 0 ? rest.shift()! : i)) };
    });
    if (order.length) tracks.push({ kind: "order", index: 0, keys: order });
    list(() => {
      time();
      int();
      int();
      float();
      if (byte()) str();
    });
    return { name, duration, tracks };
  }
  const clips = list(clip);
  if (r.pos !== data.length) throw Error("未识别数据 " + (data.length - r.pos));
  return { version, bones, ik, slots, skins, events, clips };
}
export type Rig = ReturnType<typeof parse>;
