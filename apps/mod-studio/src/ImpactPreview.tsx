import React, { useEffect, useState } from "react";
import { parse } from "../../../packages/hero-workshop/src/spine";
import {
  bounds,
  pose,
  type Atlas,
} from "../../../packages/hero-workshop/src/pose";
import { renderer } from "../../../packages/hero-workshop/src/renderer";
import { invoke } from "./bridge";
import { t } from "./impact";
import { uniq } from "./model";

type Sheet = { atlas: Atlas; image: string; skel: string };
type Sprite = {
  portrait?: string;
  portraitId?: string;
  sources?: string[];
  sheet?: Sheet;
};
type Props = {
  order: string[];
  path?: string;
  poseKey?: [string, string, string];
  name: (id: string) => string;
};

async function draw(sheet: Sheet) {
  const rig = parse(Uint8Array.from(atob(sheet.skel), (c) => c.charCodeAt(0)));
  const frame = pose(rig, sheet.atlas, 0, 0);
  const image = new Image();
  image.src = "data:image/png;base64," + sheet.image;
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = 600;
  canvas.height = 500;
  const gpu = renderer(canvas, image);
  try {
    gpu.draw(
      frame,
      bounds([frame]),
      "",
      document.createElement("canvas"),
      false,
      1.08,
    );
    return canvas.toDataURL();
  } finally {
    gpu.dispose();
    canvas
      .getContext("webgl")
      ?.getExtension("WEBGL_lose_context")
      ?.loseContext();
  }
}
export function ImpactPreview({ order, path, poseKey, name }: Props) {
  const [result, set] = useState<{
    image?: string;
    portrait?: string;
    sources?: string[];
    portraitId?: string;
  }>();
  const key = JSON.stringify({ ids: order, path, pose: poseKey });
  useEffect(() => {
    let stale = false;
    set(undefined);
    async function load() {
      const data = await invoke<string | Sprite>(
        "impact_preview",
        JSON.parse(key),
      );
      if (stale) return;
      if (typeof data === "string") {
        set({ image: data });
        return;
      }
      const { portrait, sources, portraitId, sheet } = data;
      const image = sheet
        ? await draw(sheet).catch(() => undefined)
        : undefined;
      if (!stale) set({ portrait, sources, portraitId, image });
    }
    load().catch(() => {
      if (!stale) set({});
    });
    return () => {
      stale = true;
    };
  }, [key]);
  const source = (id: string) =>
    id ? name(id) : t("原版 / DLC", "Base / DLC");
  return (
    <div className="impactVisual">
      {result?.portrait && (
        <img
          className="impactPortrait"
          alt={t("名册头像", "Roster portrait")}
          title={source(result.portraitId || "")}
          src={"data:image/png;base64," + result.portrait}
        />
      )}
      {result?.image ? (
        <img
          className="impactArt"
          alt={t("资源预览", "Resource preview")}
          src={result.image}
          onError={() => set({ ...result, image: undefined })}
        />
      ) : (
        <span>
          {!result
            ? t("读取中…", "Loading…")
            : poseKey
              ? t(
                  "无法还原站姿，检查贴图、骨骼与图集是否匹配。",
                  "Pose unavailable. Check textures, skeleton and atlas.",
                )
              : t("无法预览这张图片", "No preview available")}
        </span>
      )}
      {result?.sources && uniq(result.sources).length > 1 && (
        <small className="yellow">
          {t("混合来源，可能错位", "Mixed sources, alignment may differ")} ·{" "}
          {result.sources
            .map(
              (s, i) =>
                [
                  t("贴图", "Texture"),
                  t("图集", "Atlas"),
                  t("骨骼", "Skeleton"),
                ][i] +
                " — " +
                source(s),
            )
            .join(" · ")}
        </small>
      )}
    </div>
  );
}
