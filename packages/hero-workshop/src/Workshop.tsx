import React, { useEffect, useState } from "react";
import {
  Check,
  FolderOpen,
  Layers,
  RefreshCw,
  Scissors,
  PackageOpen,
  Eye,
  LoaderCircle,
} from "lucide-react";
import { parse } from "./spine";
import { Stage, type Sheet } from "./Stage";
import { thumb } from "./renderer";
import "./workshop.css";

type Hero = {
  id: string;
  source: string;
  kind: string;
  hero: string;
  title: string;
  skin: string;
  actions: { name: string }[];
};
type Entry = { item: Hero; ready: string[]; output: boolean };
type Preview = {
  image: string;
  skel?: string;
  atlas: Sheet["atlas"];
  pma: boolean;
};
type Result = {
  count: number;
  skipped?: number;
  errors?: string[];
  ready: string[];
  path: string;
};
type Props = {
  tr?: (s: string) => string;
  diagnostic?: (s: string) => string;
  request: <T>(args: Record<string, unknown>) => Promise<T>;
  Dropdown: React.ComponentType<{
    label: string;
    value: string;
    options: { value: string; label: React.ReactNode }[];
    onChange: (value: string) => void;
    disabled?: boolean;
  }>;
};
const labels: Record<string, string> = {
  leper: "麻风剑客",
  abomination: "憎恶",
  antiquarian: "古董商人",
  arbalest: "弩手",
  bounty_hunter: "赏金猎人",
  crusader: "十字军",
  grave_robber: "盗墓贼",
  hellion: "恶女",
  highwayman: "强盗",
  houndmaster: "驯犬大师",
  jester: "小丑",
  man_at_arms: "老兵",
  occultist: "神秘学者",
  plague_doctor: "瘟疫医生",
  vestal: "修女",
  musketeer: "火枪手",
  shieldbreaker: "破盾者",
  flagellant: "苦修者",
};
const names: Record<string, string> = {
  idle: "待机",
  walk: "行走",
  combat: "战斗站姿",
  defend: "受击",
  camp: "扎营",
  investigate: "调查",
  heroic: "美德",
  afflicted: "折磨",
  attack_chop: "劈砍",
  attack_hew: "横扫",
  attack_buff: "强化",
  attack_intimidate: "威吓",
  attack_sword: "挥剑",
  attack_charge: "突进",
  attack_scroll: "卷轴",
  attack_stun: "重击",
  attack_heal: "治疗",
  attack_banner: "战旗",
};
const group = (h: Hero) => h.source;

async function preview(
  request: Props["request"],
  id: string,
  action: string,
  edited: boolean,
): Promise<Sheet> {
  const data = await request<Preview>({ op: "preview", id, action, edited });
  const image = new Image();
  image.src = "data:image/png;base64," + data.image;
  await image.decode();
  const { atlas, pma } = data;
  try {
    if (!data.skel) throw Error("找不到骨骼文件");
    const rig = parse(Uint8Array.from(atob(data.skel), (s) => s.charCodeAt(0)));
    return { image, atlas, pma, rig };
  } catch (e) {
    return { image, atlas, pma, warning: String(e) };
  }
}

export function Workshop({
  request,
  Dropdown,
  tr = (s) => s,
  diagnostic = (s) => s,
}: Props) {
  const label = (h: Hero) => (labels[h.hero] ? tr(labels[h.hero]) : h.hero);
  const kindName = (h: Hero) =>
    label(h) + " · " + (h.kind === "原版" ? h.hero : h.title);
  const [entries, set] = useState<Entry[]>([]),
    [id, select] = useState(""),
    [action, pick] = useState("idle");
  const [busy, wait] = useState(tr("读取人物目录")),
    [error, fail] = useState(""),
    [message, say] = useState("");
  const [edited, edit] = useState(false),
    [revision, reload] = useState(0),
    [sheet, load] = useState<Sheet>(),
    [problem, report] = useState("");
  const [focus, highlight] = useState("");
  const entry = entries.find((e) => e.item.id === id);
  const h = entry?.item,
    ready = entry?.ready.includes(action) ?? false;
  function choose(e: Entry, next = e.item.actions[0].name) {
    select(e.item.id);
    pick(next);
    edit(e.ready.includes(next));
    say("");
    fail("");
    highlight("");
  }
  useEffect(() => {
    let live = true;
    request<Entry[]>({ op: "list" })
      .then((data) => {
        if (!live) return;
        set(data);
        const last = sessionStorage.getItem("hero-workshop");
        const e =
          data.find((x) => x.item.id === last) ??
          data.find((x) => x.item.kind === "原版" && x.item.hero === "leper") ??
          data[0];
        if (e) choose(e);
      })
      .catch((e) => live && fail(String(e)))
      .finally(() => live && wait(""));
    return () => {
      live = false;
    };
  }, [request]);
  useEffect(() => {
    if (!id) return;
    sessionStorage.setItem("hero-workshop", id);
    let live = true;
    load(undefined);
    report("");
    highlight("");
    preview(request, id, action, edited)
      .then((x) => live && load(x))
      .catch((e) => live && report(String(e)));
    return () => {
      live = false;
    };
  }, [id, action, edited, revision, request]);
  // Returning from an external paint editor refreshes the in-memory composite only.
  useEffect(() => {
    if (!edited || busy) return;
    const refresh = () => reload((n) => n + 1);
    window.addEventListener("focus", refresh);
    return () => window.removeEventListener("focus", refresh);
  }, [edited, busy]);
  if (!entry || !h)
    return (
      <div className="hw-empty">
        {diagnostic(error) ||
          busy ||
          tr("未发现可用人物，请检查游戏目录后重新扫描。")}
      </div>
    );
  const sources = [...new Set(entries.map((e) => e.item.kind))];
  const sameKind = entries.filter((e) => e.item.kind === h.kind);
  const groups = sameKind.filter(
    (e, i) => sameKind.findIndex((a) => group(a.item) === group(e.item)) === i,
  );
  const skins = sameKind.filter((e) => group(e.item) === group(h));
  const complete = entry.ready.length === h.actions.length;
  async function run(
    op: "split" | "pack" | "open",
    all = false,
    output = false,
  ) {
    if (busy) return;
    wait(
      op === "split"
        ? tr("正在拆分")
        : op === "pack"
          ? tr("正在拼装")
          : tr("正在打开"),
    );
    fail("");
    try {
      const result = await request<Result>({
        op,
        id,
        action: all ? null : action,
        output,
      });
      if (op === "open") return;
      set((data) =>
        data.map((e) =>
          e.item.id === id
            ? { ...e, ready: result.ready, output: e.output || op === "pack" }
            : e,
        ),
      );
      if (result.ready.includes(action)) {
        edit(true);
        reload((n) => n + 1);
      }
      say(
        op === "split"
          ? tr("已拆分 ") +
              result.count +
              tr(" 个动作") +
              (result.skipped
                ? tr("，保留 ") + result.skipped + tr(" 个已有目录")
                : "") +
              tr("。打开部件目录替换同名 PNG。")
          : tr("已拼装 ") + result.count + tr(" 个动作 · ") + result.path,
      );
      if (result.errors?.length) fail(result.errors.join("\n"));
    } catch (e) {
      fail(String(e));
      say("");
    } finally {
      wait("");
    }
  }
  return (
    <div className="hw">
      <div className="hw-pickers">
        <label>
          {tr("来源")}
          <Dropdown
            label={tr("人物来源")}
            value={h.kind}
            options={sources.map((value) => ({ value, label: tr(value) }))}
            disabled={!!busy}
            onChange={(v) => choose(entries.find((e) => e.item.kind === v)!)}
          />
        </label>
        <label>
          {tr("人物")}
          <Dropdown
            label={tr("选择人物")}
            value={group(h)}
            options={groups.map(({ item }) => ({
              value: group(item),
              label: kindName(item),
            }))}
            disabled={!!busy}
            onChange={(v) => choose(groups.find((e) => group(e.item) === v)!)}
          />
        </label>
        <label>
          {tr("皮肤")}
          <Dropdown
            label={tr("选择皮肤")}
            value={id}
            options={skins.map(({ item }) => ({
              value: item.id,
              label: item.skin.startsWith(h.hero + "_")
                ? item.skin.slice(h.hero.length + 1)
                : item.skin,
            }))}
            disabled={!!busy}
            onChange={(v) => {
              const e = skins.find((x) => x.item.id === v)!;
              choose(e, e.item.actions.find((a) => a.name === action)?.name);
            }}
          />
        </label>
        <button
          disabled={!!busy || complete}
          onClick={() => run("split", true)}
        >
          <Scissors />
          {tr("拆分全部")}
        </button>
        <button
          className="primary"
          title={
            complete ? tr("按游戏目录导出整套贴图") : tr("请先拆分全部动作")
          }
          disabled={!!busy || !complete}
          onClick={() => run("pack", true)}
        >
          <Layers />
          {tr("拼装全部")}
        </button>
      </div>
      <div className="hw-desk">
        <div className="hw-side">
          <div className="hw-heading">
            {tr("动作")}
            <small>{h.actions.length}</small>
            <span className="hw-grow" />
            <small>
              {entry.ready.length} {tr("已拆")}
            </small>
          </div>
          <div className="hw-list" key={group(h)}>
            {h.actions.map(({ name }) => (
              <button
                disabled={!!busy}
                title={name}
                key={name}
                aria-pressed={action === name}
                onClick={() => choose(entry, name)}
              >
                <span>
                  <b>
                    {tr(names[name] || "") ||
                      (name.startsWith("attack") ? tr("攻击") : tr("动作"))}
                  </b>
                  <small>{name}</small>
                </span>
                {entry.ready.includes(name) && (
                  <Check aria-label={tr("已拆分")} />
                )}
              </button>
            ))}
          </div>
        </div>
        <div className="hw-center">
          <div className="hw-heading">
            <b>{label(h)}</b>
            <small>{action}</small>
            <span className="hw-grow" />
            {ready && (
              <>
                <button
                  aria-pressed={edited}
                  title={tr("切换原图与工作目录部件")}
                  onClick={() => edit(!edited)}
                >
                  <Eye />
                  {edited ? tr("工作图") : tr("原图")}
                </button>
                <button
                  disabled={!!busy}
                  title={tr("重新读取已修改的部件")}
                  onClick={() => {
                    edit(true);
                    reload((n) => n + 1);
                  }}
                >
                  <RefreshCw />
                  {tr("刷新")}
                </button>
              </>
            )}
          </div>
          {sheet ? (
            <Stage
              sheet={sheet}
              focus={focus}
              tr={tr}
              diagnostic={diagnostic}
            />
          ) : (
            <div className="hw-empty">
              {diagnostic(problem) || (
                <>
                  <LoaderCircle className="spin" />
                  {tr("载入贴图")}
                </>
              )}
            </div>
          )}
        </div>
        <div className="hw-side">
          <div className="hw-heading">
            {tr("部件")}
            <small>{sheet?.atlas.regions.length ?? "—"}</small>
            <span className="hw-grow" />
            {focus && (
              <button onClick={() => highlight("")}>{tr("显示全部")}</button>
            )}
          </div>
          <div className="hw-list" key={action}>
            {sheet?.atlas.regions.map((r) => (
              <button
                key={r.file}
                title={r.file}
                aria-pressed={focus === r.file}
                onClick={() => highlight(focus === r.file ? "" : r.file)}
              >
                <canvas
                  width="88"
                  height="88"
                  ref={(c) => {
                    if (c) thumb(c, sheet.image, r);
                  }}
                />
                <span>
                  <b>{r.name}</b>
                  <small>
                    {r.ow} × {r.oh}
                  </small>
                </span>
              </button>
            ))}
          </div>
          <div className="hw-buttons">
            {!ready ? (
              <button
                className="primary"
                disabled={!!busy}
                onClick={() => run("split")}
              >
                <Scissors />
                {tr("拆分当前动作")}
              </button>
            ) : (
              <>
                <button disabled={!!busy} onClick={() => run("open")}>
                  <FolderOpen />
                  {tr("打开部件目录")}
                </button>
                <button
                  className="primary"
                  disabled={!!busy}
                  onClick={() => run("pack")}
                >
                  <PackageOpen />
                  {tr("拼装当前动作")}
                </button>
              </>
            )}
          </div>
        </div>
      </div>
      <div className="hw-bottom">
        <div role="status" data-error={!!error}>
          {busy ||
            error ||
            message ||
            (ready
              ? tr("保持 PNG 名称和尺寸不变，返回窗口自动刷新工作图。")
              : tr("拆分后可在外部绘图软件中替换部件。原文件保持不变。"))}
        </div>
        {entry.ready.length > 0 && (
          <button disabled={!!busy} onClick={() => run("open", true)}>
            <FolderOpen />
            {tr("全部部件")}
          </button>
        )}
        <button
          disabled={!!busy || !entry.output}
          onClick={() => run("open", true, true)}
        >
          <FolderOpen />
          {tr("输出目录")}
        </button>
      </div>
    </div>
  );
}
