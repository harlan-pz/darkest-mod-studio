import { tr } from "./i18n";
import React, { useEffect, useState } from "react";
import {
  Box,
  ChevronLeft,
  ChevronRight,
  Star,
  FolderOpen,
  ExternalLink,
  Expand,
  X,
  AlertTriangle,
  Plus,
  Trash2,
} from "lucide-react";
import { invoke } from "./bridge";
import { Mod, workshopTargets } from "./model";

export function Brand() {
  return (
    <svg width="39" height="44" viewBox="0 0 46 54" aria-hidden>
      <path
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        d="M17 7 2 27l21 25 21-25L29 7"
      />
      <path
        fill="currentColor"
        d="m26 1-2 17 8-5-1 8 5 4-2 10-11 9-11-9-3-12 6-9 1 9Z"
      />
      <path fill="#17171b" d="m24 24 4 9-5 9-6-9z" />
    </svg>
  );
}
export const size = (bytes: number) =>
  bytes > 1048576
    ? (bytes / 1048576).toFixed(1) + " MB"
    : Math.ceil(bytes / 1024) + " KB";
export function Empty({ children }: { children: React.ReactNode }) {
  return (
    <div className="empty">
      <Box size={32} strokeWidth={1.3} />
      {children}
    </div>
  );
}
export function Dialog({
  title,
  close,
  children,
}: {
  title: string;
  close: () => void;
  children: React.ReactNode;
}) {
  const ref = React.useRef<HTMLDialogElement>(null);
  useEffect(() => {
    ref.current?.showModal();
  }, []);
  return (
    <dialog
      ref={ref}
      onCancel={(e) => {
        e.preventDefault();
        close();
      }}
      onClick={(e) => {
        if (e.target === ref.current) close();
      }}
    >
      <section>
        <div className="flex">
          <h2>{title}</h2>
          <button className="icon push" aria-label={tr("关闭")} onClick={close}>
            <X />
          </button>
        </div>
        {children}
      </section>
    </dialog>
  );
}
const mediaCache = new Map<string, Promise<string>>();
export function refreshMedia() {
  mediaCache.clear();
}
export function Picture({ m, i = 0 }: { m: Mod; i?: number }) {
  const [src, set] = useState("");
  useEffect(() => {
    let live = true;
    set("");
    if (!m.imageCount) return;
    const k = m.id + "#" + i;
    if (!mediaCache.has(k)) {
      if (mediaCache.size > 100)
        mediaCache.delete(mediaCache.keys().next().value!);
      mediaCache.set(
        k,
        invoke<string>("media", { id: m.id, index: i }).catch(() => ""),
      );
    }
    mediaCache.get(k)?.then((r) => {
      if (live) set(r);
    });
    return () => {
      live = false;
    };
  }, [m, i]);
  return src ? (
    <img src={src} alt={m.title} draggable={false} />
  ) : (
    <span className="stub">
      <Box />
    </span>
  );
}
export function Favorite({
  title,
  fav,
  star,
}: {
  title: string;
  fav: boolean;
  star: () => void;
}) {
  const action = fav ? tr("取消收藏") : tr("收藏");
  return (
    <button
      className="icon favorite"
      title={action}
      aria-label={action + " " + title}
      aria-pressed={fav}
      onClick={(e) => {
        e.stopPropagation();
        star();
      }}
    >
      <Star fill={fav ? "currentColor" : "none"} />
    </button>
  );
}
export function Details({
  m,
  items,
  fav,
  star,
  needs,
  setNeeds,
  toast,
}: {
  m: Mod;
  items: Mod[];
  fav: boolean;
  star: () => void;
  needs: string[];
  setNeeds: (ids: string[]) => void;
  toast: (s: string) => void;
}) {
  const [tab, T] = useState("概览"),
    [i, I] = useState(0),
    [big, B] = useState(false),
    [files, F] = useState<string[]>([]),
    [q, Q] = useState("");
  useEffect(() => {
    if (tab === "文件")
      invoke<string[]>("files", { id: m.id })
        .then(F)
        .catch((e) => toast(String(e)));
  }, [tab]);
  const go = (d: number) => I((i + d + m.imageCount) % m.imageCount);
  const arrows = m.imageCount > 1 && (
    <>
      <button className="prev" aria-label={tr("上一张")} onClick={() => go(-1)}>
        <ChevronLeft />
      </button>
      <button className="next" aria-label={tr("下一张")} onClick={() => go(1)}>
        <ChevronRight />
      </button>
      <small>
        {i + 1} / {m.imageCount}
      </small>
    </>
  );
  const open = (workshop = false) =>
    invoke("reveal", { id: m.id, workshop }).catch((e) => toast(String(e)));
  return (
    <aside className="details">
      <div className="art">
        <div className="blur">
          <Picture m={m} i={i} />
        </div>
        <button
          className="cover"
          onClick={() => B(true)}
          title={tr("放大图片")}
        >
          <Picture m={m} i={i} />
          <Expand size={15} />
        </button>
        {arrows}
      </div>
      <div className="detailsTitle">
        <div className="flex">
          <h2>{m.title}</h2>
          <Favorite title={m.title} fav={fav} star={star} />
        </div>
        <div className="muted">
          {m.steam ? tr("Steam 创意工坊") : tr("本地模组")}　·　v{m.version}
          　·　
          {size(m.size)}
        </div>
      </div>
      <div className="tabs">
        {["概览", "图片", "文件", "依赖"].map((t) => (
          <button
            key={t}
            className={tab === t ? "chosen" : ""}
            onClick={() => T(t)}
          >
            {tr(t)}
          </button>
        ))}
      </div>
      <div className="detailBody">
        {tab === "概览" && (
          <>
            <div className="tags">
              {[
                ...new Set([
                  ...(m.requiresDme ? [tr("需要 DME")] : []),
                  ...m.cats.map(tr),
                  ...m.tags.filter((t) => !/^\d+$/.test(t)),
                ]),
              ]
                .slice(0, 7)
                .map((t) => (
                  <span key={t}>{t}</span>
                ))}
            </div>
            <h4>{tr("模组介绍")}</h4>
            <p>
              {m.description ||
                tr("作者未提供介绍。") +
                  (m.heroes.length
                    ? tr("包含 ") +
                      m.heroes.join(tr("、")) +
                      tr(" 的相关资源。")
                    : "") +
                  tr("已索引 ") +
                  m.fileCount +
                  tr(" 个内容文件。")}
            </p>
            <h4>{tr("内容索引")}</h4>
            <div className="meta">
              <span>{tr("内容文件")}</span>
              <b>{m.fileCount}</b>
              <span>{tr("可预览图片")}</span>
              <b>{m.imageCount}</b>
              {m.heroes.length > 0 && (
                <>
                  <span>{tr("关联角色")}</span>
                  <b>{m.heroes.join(tr("、"))}</b>
                </>
              )}
              {!!m.published && (
                <>
                  <span>{tr("工坊 ID")}</span>
                  <b>{m.published}</b>
                </>
              )}
            </div>
          </>
        )}
        {tab === "图片" && (
          <div className="gallery">
            {Array.from({ length: m.imageCount }, (_, n) => (
              <button
                key={n}
                onClick={() => {
                  I(n);
                  B(true);
                }}
              >
                <Picture m={m} i={n} />
              </button>
            ))}
            {!m.imageCount && tr("无可预览图片")}
          </div>
        )}
        {tab === "文件" && (
          <>
            <p className="path">{m.path}</p>
            <input
              value={q}
              placeholder={tr("查找文件")}
              onChange={(e) => Q(e.target.value)}
            />
            {files
              .filter((v) => v.toLowerCase().includes(q.toLowerCase()))
              .map((f) => (
                <div key={f} className="file">
                  {f}
                </div>
              ))}
          </>
        )}
        {tab === "依赖" && (
          <>
            <h4>{tr("手动指定前置模组")}</h4>
            <p>
              {tr(
                "添加后，检查器会提示未启用的前置项。饰品引用的增益会在冲突页单独检查。",
              )}
            </p>
            <select
              value=""
              onChange={(e) => {
                if (e.target.value) setNeeds([...needs, e.target.value]);
              }}
            >
              <option value="">{tr("＋ 选择前置模组")}</option>
              {items
                .filter((x) => x.id !== m.id && !needs.includes(x.id))
                .map((x) => (
                  <option key={x.id} value={x.id}>
                    {x.title}
                  </option>
                ))}
            </select>
            {needs.map((id) => (
              <div className="flex line" key={id}>
                {items.find((x) => x.id === id)?.title || id}
                <button
                  className="icon push"
                  onClick={() => setNeeds(needs.filter((x) => x !== id))}
                >
                  <Trash2 />
                </button>
              </div>
            ))}
          </>
        )}
      </div>
      <div className="detailsFoot flex">
        <button onClick={() => open()}>
          <FolderOpen />
          {tr("打开目录")}
        </button>
        {workshopTargets([m]).length > 0 && (
          <button onClick={() => open(true)}>
            <ExternalLink />
            {tr("工坊页面")}
          </button>
        )}
      </div>
      {big && (
        <Dialog title={m.title} close={() => B(false)}>
          <div className="fullImage">
            <Picture m={m} i={i} />
            {arrows}
          </div>
        </Dialog>
      )}
    </aside>
  );
}
