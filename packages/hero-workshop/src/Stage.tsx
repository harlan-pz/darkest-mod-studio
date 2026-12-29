import React, { useEffect, useRef, useState } from "react";
import { Bone, Pause, Play, ZoomIn, ZoomOut, RotateCcw } from "lucide-react";
import { bounds, pose, type Atlas } from "./pose";
import type { Rig } from "./spine";
import { renderer, showAtlas } from "./renderer";

export type Sheet = {
  image: HTMLImageElement;
  atlas: Atlas;
  rig?: Rig;
  warning?: string;
  pma: boolean;
};
export function Stage({
  sheet,
  focus,
  tr = (s) => s,
  diagnostic = (s) => s,
}: {
  sheet: Sheet;
  focus: string;
  tr?: (s: string) => string;
  diagnostic?: (s: string) => string;
}) {
  const { rig, image, atlas } = sheet;
  const surface = useRef<HTMLCanvasElement>(null),
    overlay = useRef<HTMLCanvasElement>(null),
    timeline = useRef<HTMLInputElement>(null),
    time = useRef<HTMLOutputElement>(null);
  const [clip, index] = useState(0),
    [playing, play] = useState(
      () => !matchMedia("(prefers-reduced-motion: reduce)").matches,
    );
  const [bones, show] = useState(false),
    [atlasMode, toggle] = useState(!rig),
    [zoom, scale] = useState(1),
    [speed, rate] = useState(1),
    [error, fail] = useState("");
  const duration = rig?.clips[clip]?.duration || 0;
  const settings = useRef({ playing, bones, zoom, speed, focus, t: 0 });
  Object.assign(settings.current, { playing, bones, zoom, speed, focus });
  const flat = atlasMode || !!error;
  useEffect(() => {
    const canvas = surface.current!,
      top = overlay.current!,
      state = settings.current;
    state.t = 0;
    let id = 0,
      last = performance.now(),
      key = "",
      gpu: ReturnType<typeof renderer> | undefined;
    const resize = new ResizeObserver(() => {
      const box = top.getBoundingClientRect();
      canvas.width = top.width = Math.max(
        1,
        Math.round(box.width * devicePixelRatio),
      );
      canvas.height = top.height = Math.max(
        1,
        Math.round(box.height * devicePixelRatio),
      );
      key = "";
    });
    resize.observe(top);
    try {
      const frame = (t: number) => pose(rig!, atlas, clip, t);
      const box = flat
        ? undefined
        : bounds(
            Array.from({ length: duration ? 10 : 1 }, (_, i) =>
              frame((duration * i) / 10),
            ),
          );
      if (!flat) gpu = renderer(canvas, image);
      const loop = (now: number) => {
        try {
          if (!flat && state.playing && duration)
            state.t =
              (state.t + (Math.min(100, now - last) * state.speed) / 1000) %
              duration;
          last = now;
          const next = [state.t, state.bones, state.focus, state.zoom].join(
            "/",
          );
          if (next !== key) {
            key = next;
            if (flat) showAtlas(top, image, atlas, state.focus, state.zoom);
            else
              gpu!.draw(
                frame(state.t),
                box!,
                state.focus,
                top,
                state.bones,
                state.zoom,
              );
            if (timeline.current) timeline.current.value = String(state.t);
            if (time.current)
              time.current.value =
                state.t.toFixed(2) + " / " + duration.toFixed(2) + " s";
          }
          id = requestAnimationFrame(loop);
        } catch (e) {
          fail(String(e));
        }
      };
      id = requestAnimationFrame(loop);
    } catch (e) {
      fail(String(e));
    }
    return () => {
      cancelAnimationFrame(id);
      resize.disconnect();
      gpu?.dispose();
    };
  }, [sheet, flat, clip, duration]);
  return (
    <div className="hw-stage">
      <div className="hw-toolbar">
        <button
          aria-pressed={!flat}
          disabled={!rig || !!error}
          onClick={() => toggle(false)}
        >
          {tr("动作")}
        </button>
        <button aria-pressed={flat} onClick={() => toggle(true)}>
          {tr("图集")}
        </button>
        {!flat && (
          <button
            className="hw-bones"
            aria-pressed={bones}
            onClick={() => show(!bones)}
          >
            <Bone />
            {tr("骨骼")}
          </button>
        )}
        <span className="hw-grow" />
        <button
          title={tr("缩小")}
          disabled={zoom <= 0.5}
          onClick={() => scale(zoom - 0.25)}
        >
          <ZoomOut />
        </button>
        <button title={tr("还原缩放")} onClick={() => scale(1)}>
          {Math.round(zoom * 100)}%
        </button>
        <button
          title={tr("放大")}
          disabled={zoom >= 3}
          onClick={() => scale(zoom + 0.25)}
        >
          <ZoomIn />
        </button>
      </div>
      <div className="hw-viewport">
        <canvas ref={surface} hidden={flat} />
        <canvas
          ref={overlay}
          aria-label={flat ? tr("图集布局") : tr("骨骼动画")}
        />
        {(sheet.warning || error) && (
          <p className="hw-warning">
            {diagnostic(sheet.warning || error)}
            {tr("，已切换到图集。")}
          </p>
        )}
      </div>
      <div className="hw-player">
        {flat ? (
          <small>
            {atlas.width} × {atlas.height} px　·　{atlas.regions.length}{" "}
            {tr("个部件　·")}　{sheet.pma ? tr("预乘 Alpha") : tr("直通 Alpha")}
          </small>
        ) : (
          <>
            {duration > 0 ? (
              <>
                <button
                  title={playing ? tr("暂停") : tr("播放")}
                  onClick={() => play(!playing)}
                >
                  {playing ? <Pause /> : <Play />}
                </button>
                <input
                  ref={timeline}
                  type="range"
                  aria-label={tr("播放位置")}
                  min={0}
                  max={duration}
                  step={0.001}
                  defaultValue="0"
                  onChange={(e) => {
                    settings.current.t = Number(e.target.value);
                    play(false);
                  }}
                />
                <output ref={time} />
                <button
                  title={tr("切换倍速")}
                  onClick={() => rate(speed === 2 ? 0.5 : speed * 2)}
                >
                  {speed}×
                </button>
              </>
            ) : (
              <small>{tr("静态姿势　·　此动作没有时间轴关键帧")}</small>
            )}
            {rig && rig.clips.length > 1 && (
              <button
                title={tr("下一个动画片段")}
                onClick={() => index((clip + 1) % rig.clips.length)}
              >
                <RotateCcw />
                {rig.clips[clip].name}
              </button>
            )}
          </>
        )}
      </div>
    </div>
  );
}
