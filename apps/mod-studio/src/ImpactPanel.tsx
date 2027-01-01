import React, { useEffect, useMemo, useRef, useState } from "react";
import {
  AlertTriangle,
  ChevronRight,
  Check,
  Search,
  ShieldAlert,
  Image as Picture,
  Layers3,
  Undo2,
  Redo2,
} from "lucide-react";
import { invoke } from "./bridge";
import { language, tr } from "./i18n";
import { Dropdown } from "./Dropdown";
import { ImpactPreview } from "./ImpactPreview";
import {
  describe,
  importance,
  t,
  prefer,
  groupReport,
  type Issue,
  type Report,
  type Kind,
  type Group,
} from "./impact";
import { uniq, type Mod } from "./model";
import "./impact.css";

export function useImpacts(
  ids: string[],
  mods: Map<string, Mod>,
  issues: Issue[],
) {
  const english = language() === "en";
  const request = useMemo(
    () => ({ ids: ids.filter((id) => mods.has(id)), english }),
    [ids, mods, english],
  );
  const [state, set] = useState<{
    request: typeof request;
    report?: Report;
    error?: string;
  }>();
  const pending = useRef(Promise.resolve());
  useEffect(() => {
    let stale = false;
    const timer = setTimeout(() => {
      // Serialise disk scans. Skip superseded requests if the user keeps dragging.
      pending.current = pending.current.then(async () => {
        if (stale) return;
        try {
          const report = await invoke<Report>("impact_report", request);
          if (!stale) set({ request, report });
        } catch (e) {
          if (!stale) set({ request, error: String(e) });
        }
      });
    }, 350);
    return () => {
      stale = true;
      clearTimeout(timer);
    };
  }, [request]);
  const report = state?.request === request ? state.report : undefined;
  const error = state?.request === request ? state.error : undefined;
  const groups = useMemo(
    () =>
      groupReport(
        report ?? { items: [], names: {}, skins: {}, icons: {}, skipped: 0 },
        issues,
        !!error,
      ),
    [issues, report, error],
  );
  const count = report ? groups.filter((g) => g.kind !== "same").length : null;
  return { groups, report, error, count };
}
type Props = {
  data: ReturnType<typeof useImpacts>;
  ids: string[];
  name: (id: string) => string;
  visit: (id: string) => void;
  enable: (id: string) => void;
  focus?: string[];
  smart: () => void;
  apply: (ids: string[], remember?: { id: string; others: string[] }) => void;
  undo: (redo?: boolean) => void;
  back: boolean;
  future: boolean;
  mods: Map<string, Mod>;
};
const labels = () => ({
  all: tr("全部"),
  required: t("缺少前置", "Required"),
  review: t("需核对", "Review"),
  appearance: t("外观", "Appearance"),
  feature: t("功能", "Gameplay"),
  same: t("相同文件", "Identical"),
});
const icon = {
  required: ShieldAlert,
  review: AlertTriangle,
  appearance: Picture,
  feature: Layers3,
  same: Check,
};
export function ImpactPanel(props: Props) {
  const {
    data: { report, groups, error, count },
    ids,
    name,
  } = props;
  const [filter, select] = useState<Kind | "all">("all");
  const [query, search] = useState("");
  const [selected, pick] = useState(
    groups.find(
      (g) =>
        g.kind !== "same" &&
        props.focus?.length &&
        props.focus.every((id) => g.ids.includes(id)),
    )?.key ?? "",
  );
  const q = query.toLowerCase().trim();
  const tabs = labels();
  const result = groups.filter(
    (g) =>
      (filter === "all" ? g.kind !== "same" : filter === g.kind) &&
      (!q ||
        [
          g.title,
          g.hint,
          ...g.ids.flatMap((id) => [name(id), id]),
          ...g.files.flatMap((f) => [
            ...f.paths,
            ...f.changes.flatMap((c) => [
              describe(c, report?.names || {}, g.hero),
              c.id,
              c.field,
            ]),
          ]),
        ]
          .join(" ")
          .toLowerCase()
          .includes(q)),
  );
  const active = result.find((g) => g.key === selected) || result[0];
  const severity = (kind: Kind) =>
    kind === "required"
      ? t("严重问题", "Serious issue")
      : kind === "same" || kind === "appearance"
        ? t("正常覆盖", "Override")
        : t("请注意", "Review");
  const hidden = groups
    .filter((g) => g.kind === "same")
    .reduce((sum, g) => sum + g.files.length, 0);
  return (
    <section className="impact">
      <div className="impactFilters flex wrap">
        {(Object.keys(tabs) as (Kind | "all")[]).map((k) => (
          <button
            key={k}
            aria-pressed={filter === k}
            onClick={() => {
              select(k);
              pick("");
            }}
          >
            {tabs[k]}{" "}
            <small>
              {k === "all"
                ? (count ?? "…")
                : k === "same"
                  ? hidden
                  : groups.filter((g) => g.kind === k).length}
            </small>
          </button>
        ))}
        <button className="push smartButton" onClick={props.smart}>
          {t("智能排序", "Smart sort")}
        </button>
        <button
          className="icon"
          title={tr("撤销")}
          disabled={!props.back}
          onClick={() => props.undo()}
        >
          <Undo2 />
        </button>
        <button
          className="icon"
          title={tr("重做")}
          disabled={!props.future}
          onClick={() => props.undo(true)}
        >
          <Redo2 />
        </button>
      </div>
      {error && (
        <p className="warning">
          {t(
            "分析失败，请重新扫描。仅显示基础检查。",
            "Analysis failed. Rescan to retry. Showing basic checks only.",
          )}{" "}
          {error}
        </p>
      )}
      {!!report?.skipped && (
        <p className="warning">
          {t(
            "部分文件无法读取或超出解析预算，结果可能不完整。",
            "Some files could not be read or exceeded the analysis budget. Results may be incomplete.",
          )}{" "}
          ({report.skipped})
        </p>
      )}
      <div className="impactBody">
        <div className="impactRail">
          <label className="search">
            <Search />
            <input
              placeholder={t(
                "搜索功能、模组或文件",
                "Search features, mods or files",
              )}
              value={query}
              onChange={(e) => search(e.target.value)}
            />
          </label>
          <div className="impactList" key={filter + query}>
            {result.map((g) => {
              const Icon = icon[g.kind];
              return (
                <button
                  key={g.key}
                  aria-pressed={active === g}
                  onClick={() => pick(g.key)}
                >
                  <Icon className={g.kind} />
                  <span>
                    <b>{g.title}</b>
                    <small>
                      <em className={"severity " + g.kind}>
                        {severity(g.kind)}
                      </em>
                      {g.issues.length ? tr(g.hint) : name(g.ids[0])} ·{" "}
                      {g.ids.length} {t("项", "mods")}
                    </small>
                  </span>
                  <ChevronRight />
                </button>
              );
            })}
            {!result.length && (
              <p>
                {!report && !error
                  ? t("正在比较内容…", "Comparing…")
                  : t("此处没有匹配项", "No matches here")}
              </p>
            )}
          </div>
        </div>
        {active ? (
          <article className="impactDetail" key={active.key}>
            {active.issues.length ? (
              <Dependencies {...props} group={active} />
            ) : (
              report && <Comparison {...props} group={active} report={report} />
            )}
          </article>
        ) : (
          <div className="empty">
            {!report
              ? error
                ? t("未能完成检查", "Checks incomplete")
                : t(
                    "正在比较启用模组的资源与定义…",
                    "Comparing enabled resources and definitions…",
                  )
              : filter === "all" && !q && !report.skipped
                ? tr("当前检查范围内未发现冲突")
                : t("没有匹配的结果", "No matching results")}
          </div>
        )}
      </div>
      <small className="impactNote">
        {ids.length}{" "}
        {t(
          "项已启用 · 相同文件默认折叠。预览基于磁盘内容，脚本和运行时合并需在游戏中确认。",
          "enabled · Identical files hidden by default. Disk previews cannot verify scripts or runtime merges.",
        )}
      </small>
    </section>
  );
}
function Dependencies({
  group,
  name,
  visit,
  enable,
  mods,
}: Props & { group: Group }) {
  const { need } = group.issues[0];
  return (
    <>
      <small className="yellow">{tr(group.hint)}</small>
      <h2>{need ? name(need) : tr(group.hint)}</h2>
      <p>
        {group.kind === "required"
          ? t(
              "以下模组需要此前置，缺少时无法启动。",
              "These mods require this dependency to launch.",
            )
          : need
            ? t(
                "饰品引用的增益可能由此模组提供，请核对。",
                "This mod may supply a referenced buff. Check before enabling.",
              )
            : t(
                "以下来源共用标识，请核对版本及来源。",
                "These sources share an identifier. Check versions and sources.",
              )}
      </p>
      <div className="flex wrap">
        {group.ids.map((id) => (
          <button key={id} onClick={() => visit(id)}>
            {name(id)} ↗
          </button>
        ))}
      </div>
      {need && mods.has(need) && (
        <button className="primary" onClick={() => enable(need)}>
          {tr("启用")} {name(need)}
        </button>
      )}
      <details>
        <summary>
          {t("相关标识", "References")} · {group.issues.length}
        </summary>
        {group.issues.map((x, i) => (
          <p key={i}>{x.label}</p>
        ))}
      </details>
    </>
  );
}
function Comparison({
  group: g,
  ids,
  report,
  name,
  apply,
  visit,
  mods,
}: Props & { group: Group; report: Report }) {
  const [selected, set] = useState(g.ids[0]);
  const [skin, variant] = useState("");
  const [action, stance] = useState("idle");
  const [image, choose] = useState("");
  const [limit, more] = useState(12);
  const [page, show] = useState(0);
  const outcome = useRef<HTMLDivElement>(null);
  const definition = g.files[0].definition;
  const same = g.kind === "same",
    uncertain = definition || g.files.some((f) => f.unreadable.length > 0);
  const simulate = !same && !uncertain && g.kind !== "review";
  const order = prefer(ids, g.ids, selected);
  const pending = order !== ids;
  useEffect(() => {
    if (pending) outcome.current?.scrollIntoView({ block: "nearest" });
  }, [pending, selected]);
  const variants =
    g.hero && Object.hasOwn(report.skins, g.hero) ? report.skins[g.hero] : [];
  const slot = variants.includes(skin) ? skin : variants[0];
  const pictures = g.files
    .map((f) => f.paths[0])
    .filter(
      (p) => p.endsWith(".png") && !p.includes("/anim/") && !p.includes("/fx/"),
    );
  const canPose = !!(
    !same &&
    g.hero &&
    slot &&
    g.files.some((f) => f.paths[0].includes("/anim/"))
  );
  const hasPose = canPose && !image;
  const path = pictures.includes(image) ? image : pictures[0];
  const deltas = g.files
    .flatMap((f) => f.changes.map((c) => ({ c, f })))
    .sort((a, b) => importance(a.c) - importance(b.c));
  const total = g.files.reduce((n, f) => n + f.total, 0);
  const limits = deltas.filter(({ c }) => c.field === "max_slots");
  const capacity = limits.length === 1 ? limits[0] : undefined;
  const columns = deltas.find(
    ({ c }) =>
      c.kind === "hero_trinket_grid_layout" && c.field === "number_of_columns",
  );
  const icons = g.hero ? Object.entries(report.icons[g.hero] || {}) : [];
  const retained = icons.filter(
    ([path, id]) =>
      id !== selected &&
      !report.items.some(
        (f) => f.paths[0] === path && f.ids.includes(selected),
      ),
  );
  const changes = pending
    ? new Set(
        report.items
          .filter(
            (f) =>
              !f.definition &&
              !f.identical &&
              f.ids.includes(selected) &&
              order.find((id) => f.ids.includes(id)) !== f.ids[0],
          )
          .map((f) => f.paths[0]),
      ).size
    : 0;
  const compared = g.ids.slice(page, page + 2);
  const heading = labels()[g.kind];
  const other = g.ids.filter((id) => id !== selected);
  const blocked = other.filter((id) => {
    const n = mods.get(id)?.fileCount;
    return (
      n &&
      report.items.filter(
        (f) =>
          !f.definition &&
          !f.unreadable.length &&
          f.ids.includes(id) &&
          order.find((k) => f.ids.includes(k)) !== id,
      ).length === n
    );
  });
  return (
    <>
      <div className="flex wrap">
        <small className={g.kind}>{heading}</small>
        <small>
          · {g.files.length}{" "}
          {definition
            ? t(
                "组重复定义",
                g.files.length === 1
                  ? "definition conflict"
                  : "definition conflicts",
              )
            : t("个文件", g.files.length === 1 ? "file" : "files")}
        </small>
      </div>
      <h2>{g.title}</h2>
      <p>{g.hint}</p>
      {!same && pictures.length > (canPose ? 0 : 1) && (
        <Dropdown
          label={t("预览图片", "Preview image")}
          value={hasPose ? "" : path}
          onChange={choose}
          options={[
            ...(canPose
              ? [{ label: t("人物站姿", "Hero pose"), value: "" }]
              : []),
            ...pictures.map((p) => ({
              label: p.split("/").slice(-2).join("/"),
              value: p,
            })),
          ]}
        />
      )}
      {hasPose && (
        <div className="flex wrap">
          <Dropdown
            label={t("皮肤槽", "Skin slot")}
            value={slot}
            onChange={variant}
            options={variants.map((v) => ({
              value: v,
              label: t("皮肤 ", "Skin ") + v.toUpperCase(),
            }))}
          />
          {["idle", "combat"].map((a) => (
            <button
              key={a}
              aria-pressed={action === a}
              onClick={() => stance(a)}
            >
              {a === "idle" ? t("待机", "Idle") : t("战斗站姿", "Combat")}
            </button>
          ))}
        </div>
      )}
      {g.ids.length > 2 && (
        <div className="flex">
          <button disabled={!page} onClick={() => show(page - 2)}>
            ‹
          </button>
          <small>
            {page + 1}–{page + compared.length} / {g.ids.length}
          </small>
          <button
            disabled={page + 2 >= g.ids.length}
            onClick={() => show(page + 2)}
          >
            ›
          </button>
        </div>
      )}
      <div className="impactCompare">
        {compared.map((id) => {
          const n = Number(capacity?.c.values[capacity.f.ids.indexOf(id)]);
          const cols = Number(columns?.c.values[columns.f.ids.indexOf(id)]);
          return (
            <div
              key={id}
              className={
                "impactSource " + (id === selected && simulate ? "chosen" : "")
              }
            >
              <button
                disabled={!simulate}
                aria-pressed={id === selected && simulate}
                onClick={() => set(id)}
              >
                <span>
                  <small>
                    #{ids.indexOf(id) + 1} ·{" "}
                    {simulate
                      ? id === selected
                        ? pending
                          ? t("模拟优先", "Simulated first")
                          : t("当前优先", "Current priority")
                        : t("模拟优先使用", "Preview first")
                      : tr(mods.get(id)?.steam ? "工坊" : "本地")}
                  </small>
                  <b>{name(id)}</b>
                </span>
                {Number.isInteger(n) && n > 0 && (
                  <div className="impactSlots">
                    <strong>
                      {n} {t("格", n === 1 ? "slot" : "slots")}
                    </strong>
                    {!!cols && (
                      <small>
                        {" "}
                        · {cols} {t("列", cols === 1 ? "column" : "columns")}
                      </small>
                    )}
                    {n <= 40 && (
                      <div>
                        {Array.from({ length: n }, (_, i) => (
                          <i key={i} />
                        ))}
                      </div>
                    )}
                  </div>
                )}
                {!same && (hasPose || path) && (
                  <ImpactPreview
                    key={id + slot + action + path}
                    order={hasPose ? prefer(ids, g.ids, id) : [id]}
                    poseKey={hasPose ? [g.hero!, slot, action] : undefined}
                    path={hasPose ? undefined : path}
                    name={name}
                  />
                )}
              </button>
              <button className="flat" onClick={() => visit(id)}>
                {t("模组详情", "Mod details")} ↗
              </button>
            </div>
          );
        })}
      </div>
      {simulate && (
        <div className="impactOutcome" ref={outcome} aria-live="polite">
          <strong>
            {pending
              ? t("模拟优先", "Simulated priority")
              : t("预计生效", "Expected source")}{" "}
            · {name(selected)}
          </strong>
          {blocked.length > 0 && (
            <p>
              {t("全部已索引文件都被覆盖", "All indexed files overridden")} ·{" "}
              {blocked.map(name).join(" / ")}
            </p>
          )}
          {retained.length > 0 && (
            <p>
              {t(
                "仍由其他模组提供的技能或装备图标",
                "Skill or equipment icons still supplied by other mods",
              )}{" "}
              · {retained.length} —{" "}
              {uniq(retained.map(([, id]) => name(id))).join(" / ")}
            </p>
          )}
          {capacity &&
            columns &&
            capacity.c.values[capacity.f.ids.indexOf(selected)] !==
              columns.c.values[columns.f.ids.indexOf(selected)] && (
              <p className="yellow">
                {t(
                  "槽位上限与显示列数不同，建议核对面板布局。",
                  "Slot count and column count differ. Check the panel layout.",
                )}
              </p>
            )}
          {pending && (
            <>
              <p>
                {t(
                  "将调整整个模组在方案中的位置，预计改变以下数量的同路径文件来源",
                  "Moves the entire mod in this profile. Estimated changed file sources",
                )}{" "}
                · {changes}
              </p>
              <div className="flex wrap">
                <button className="primary" onClick={() => apply(order)}>
                  {t("应用到方案", "Apply to profile")}
                </button>
                <button
                  onClick={() => apply(order, { id: selected, others: other })}
                >
                  {t("应用并记住", "Apply & remember")}
                </button>
                <button onClick={() => set(g.ids[0])}>
                  {t("取消模拟", "Cancel preview")}
                </button>
              </div>
            </>
          )}
        </div>
      )}
      {total > 0 && (
        <>
          <h3>
            {t("功能差异", "Changes")} <small>{total}</small>
          </h3>
          <div className="impactValues">
            {deltas.slice(0, limit).map(({ c, f }, i) => (
              <div key={i}>
                <b
                  title={[c.kind, c.id, c.level, c.field]
                    .filter(Boolean)
                    .join(" · ")}
                >
                  {describe(
                    c,
                    report.names,
                    g.hero || f.paths[0].split("/")[1],
                  )}
                </b>
                {c.values.map((value, j) => (
                  <div
                    key={j}
                    className={
                      simulate && f.ids[j] === selected ? "winning" : ""
                    }
                  >
                    <small title={name(f.ids[j])}>
                      #{ids.indexOf(f.ids[j]) + 1} {name(f.ids[j])}
                    </small>
                    <span>{value ?? t("未指定", "Not set")}</span>
                  </div>
                ))}
              </div>
            ))}
          </div>
          {deltas.length > limit && (
            <button onClick={() => more(limit + 30)}>{tr("查看更多")}</button>
          )}
          {total > deltas.length && (
            <p>
              {t(
                "仅展示部分差异，完整内容请核对源文件。",
                "Partial differences shown. Check source files for details.",
              )}
            </p>
          )}
        </>
      )}
      {!total && !same && !hasPose && !path && (
        <p>
          {t(
            "文件内容不同，未提取到可比较的字段。",
            "Files differ. No comparable fields were extracted.",
          )}
        </p>
      )}
      <details>
        <summary>{t("源文件与优先级", "Files & priority")}</summary>
        {g.files.map((f, i) => (
          <div key={i}>
            {uniq(f.paths).map((p) => (
              <p key={p}>
                {p} ·{" "}
                {f.ids
                  .flatMap((id, j) =>
                    f.paths[j] === p ? ["#" + (ids.indexOf(id) + 1)] : [],
                  )
                  .join(" / ")}
              </p>
            ))}
          </div>
        ))}
      </details>
    </>
  );
}
