import { tr, diagnostic, language, subscribeLanguage } from "./i18n";
import { ImpactPanel, useImpacts } from "./ImpactPanel";
import { LanguagePicker } from "./LanguagePicker";
import { Dropdown } from "./Dropdown";
import type { SavePatch } from "./SaveEditor";
import { ModMenu, type MenuTarget } from "./ModMenu";
import React, { useState, useEffect, useRef, useMemo } from "react";
import { createRoot } from "react-dom/client";
import {
  Layers3,
  Gamepad2,
  Github,
  Cpu,
  FolderOpen,
  ShieldAlert,
  Settings,
  Search,
  Heart,
  RefreshCw,
  ArrowDownToLine,
  ArrowUpToLine,
  ChevronsUp,
  ChevronsDown,
  GripVertical,
  Check,
  ChevronRight,
  Plus,
  X,
  ArrowUp,
  ArrowDown,
  Save,
  Upload,
  Download,
  Copy,
  Trash2,
  Pencil,
  LayoutGrid,
  List,
  Castle,
  Undo2,
  Redo2,
  FolderPlus,
  Library,
  BookOpen,
  FlaskConical,
  Skull,
  Crown,
  Package,
  CheckCircle2,
  AlertTriangle,
} from "lucide-react";
import {
  Profile,
  Mod,
  Scan,
  Slot,
  Settings as Config,
  move,
  menuTargets,
  assignGroup,
  setFavorites,
  uniq,
  toggle,
  steamHint,
  slotId,
  slotName,
  compareMods,
  changeEnabled,
  libraryOrder,
  moveDisabledToEnd,
  defaultSlot,
  forgetCampaign,
  renameLocalId,
  campaignName,
  readProfile,
  fromSave,
  reconcileEnabled,
  exportProfile,
  conflicts,
  blank,
  initial,
} from "./model";
import { invoke } from "./bridge";
import { useReorder } from "./useReorder";
import {
  Brand,
  Favorite,
  Picture,
  Empty,
  Details,
  Dialog,
  refreshMedia,
} from "./ui";
import { Environment, Detection } from "./Environment";
import { Launcher, Source } from "./Launcher";
import { openingSummary, newRules, type Rules } from "./rules";
import {
  Checks,
  summary as reportSummary,
  type Issue,
  type Report,
} from "./LaunchChecks";
import "./styles.css";
import "./launcher.css";
import "./language.css";
import "./studio.css";
import "./transfer.css";
import { SmartSort, SortingSettings } from "./SmartSort";
import { Transfer, WorkshopLinks, type TransferMode } from "./Transfer";
import { withRule } from "./sorting";
import { t } from "./impact";
import { ArrowUpDown, PackageOpen } from "lucide-react";
import { ProfileInfo, linked } from "./ProfileInfo";
import {
  CodexSearch,
  DestinationContext,
  type Destination,
} from "./CodexSearch";
import { useLeaveGuard } from "./LeaveGuard";
import { Diagnostics, useJournal, type Entry } from "./Diagnostics";
import { libraryState, writeLocal } from "./workflow";
import { Activity } from "lucide-react";

const TrinketCodex = React.lazy(() =>
  import("./TrinketCodex").then((m) => ({ default: m.TrinketCodex })),
);
const MonsterCodex = React.lazy(() =>
  import("./MonsterCodex").then((m) => ({ default: m.MonsterCodex })),
);
const Engine = React.lazy(() =>
  import("./Engine").then((m) => ({ default: m.Engine })),
);
const AlchemyCodex = React.lazy(() => import("./AlchemyCodex"));

function Root() {
  React.useSyncExternalStore(subscribeLanguage, language);
  const [data, D] = useState<Scan>(),
    [error, E] = useState("");
  const scan = () => {
    E("");
    invoke<Scan>("scan")
      .then(D)
      .catch((e) => E(String(e)));
  };
  useEffect(scan, []);
  if (!data) return <Detection error={error} retry={scan} />;
  return <App data={data} />;
}
type Modal = {
  type: string;
  title: string;
  value?: string;
  slot?: Slot;
  key?: number;
  id?: string;
  ids?: string[];
  entry?: Entry;
  issueCount?: number;
  rules?: Rules;
  removed?: number;
  library?: boolean;
  workshop?: boolean;
  issues?: Issue[];
  unchanged?: boolean;
};
import { snapshot, changedMods, loadAlert } from "./health";
function App({ data }: { data: Scan }) {
  const [d, D] = useState(data),
    [s, S] = useState(() => initial(data)),
    [page, P] = useState("战役大厅");
  const home = page === "战役大厅";
  const enemies = page === "怪物图鉴" || page === "Boss 图鉴";
  const alchemy = page === "炼金词条";
  const codex = alchemy || page === "饰品图鉴" || enemies;
  const standalone = codex || ["引擎扩展", "启动诊断", "设置"].includes(page);
  const { guard, dialog } = useLeaveGuard();
  const journal = useJournal(d.account);
  const [atlas, showAtlas] = useState(false);
  const [jump, jumpTo] = useState<Destination>();
  const [jumpIndex, nextJump] = useState(0);
  const [recordTime, selectRecord] = useState<number>();
  const [link, setLink] = useState(false);
  const [checking, checkStart] = useState(false);
  const [showGroups, displayGroups] = useState(false);
  const libKey = "library." + d.account;
  const [remembered] = useState(() => libraryState(libKey));
  const restoreScroll = useRef(remembered.top);
  const locate = useRef("");
  const [scanError, setScanError] = useState("");
  const [q, Q] = useState(remembered.q),
    [tab, T] = useState(remembered.tab),
    [cat, C] = useState(remembered.cat),
    [src, R] = useState(remembered.src),
    [grid, G] = useState(remembered.grid),
    [alpha, A] = useState(remembered.alpha);
  const [sel, Sel] = useState<string[]>([]),
    [focus, F] = useState(
      remembered.focus ||
        s.profiles.find((v) => v.name === s.active)?.ids[0] ||
        "",
    ),
    [group, GroupFilter] = useState(
      s.profiles
        .find((v) => v.name === s.active)
        ?.groups.some((g) => g.name === remembered.group)
        ? remembered.group
        : "",
    );
  const [modal, M] = useState<Modal>(),
    [msg, Msg] = useState(""),
    [busy, Busy] = useState(false),
    [status, Status] = useState("已就绪"),
    [limit, L] = useState(remembered.limit);
  const [menu, setMenu] = useState<MenuTarget>();
  const closeMenu = React.useCallback(() => setMenu(undefined), []);
  const [transfer, setTransfer] = useState<TransferMode>();
  const [smart, sort] = useState<{ focus?: string }>();
  const [inspectId, inspect] = useState<string[]>([]);
  useEffect(() => {
    const drop = () => {
      if (
        !busy &&
        !modal &&
        !smart &&
        !transfer &&
        !document.querySelector("dialog[open]")
      )
        guard.go(() => setTransfer("drop"));
    };
    window.addEventListener("studio-drop", drop);
    return () => window.removeEventListener("studio-drop", drop);
  }, [busy, modal, smart, transfer, guard]);
  const notice = useRef(0),
    anchor = useRef(""),
    scroll = useRef<HTMLDivElement>(null);
  const back = useRef<Profile[]>([]),
    future = useRef<Profile[]>([]),
    saveQueue = useRef(Promise.resolve()),
    rev = useRef(0);
  const notify = (v: string) => {
    Msg(v);
    clearTimeout(notice.current);
    notice.current = window.setTimeout(() => Msg(""), 4200);
  };
  const fail = (e: unknown) => notify(String(e));
  const map = useMemo(() => new Map(d.items.map((x) => [x.id, x])), [d]);
  const current = s.profiles.find((x) => x.name === s.active)!;
  const { ids, groups } = current;
  const affected = linked(d, s, current.name);
  const missing = [...current.missing, ...ids.filter((id) => !map.has(id))];
  const sid = (x: Slot) => slotId(x, d.account);
  const slot = d.slots.find((x) => sid(x) === s.slot);
  const baseline =
    !slot?.empty && slot
      ? journal.history.find(
          (x) =>
            x.index === slot.index &&
            x.estate === slot.estate &&
            x.revisions &&
            x.report &&
            !x.error &&
            !x.blocked &&
            x.report.finished &&
            (!x.report.failed ||
              (x.report.actual?.matched && x.report.persisted?.matched)) &&
            !x.report.incomplete &&
            x.report.actual?.matched !== false &&
            (!x.report.profile || x.report.profile.applied === x.ids.length),
        )?.revisions
      : undefined;
  // Resolve one-time choices against the latest scan, including after a rescan.
  const [onceName, setOnce] = useState<string>();
  const once = useMemo(() => {
    if (onceName === undefined || !slot || slot.empty) return undefined;
    return onceName === ""
      ? fromSave(d.items, slot)
      : s.profiles.find((p) => p.name === onceName);
  }, [onceName, slot, d.items, s.profiles]);
  const [drafts, setDrafts] = useState<
    Record<string, Rules | null | undefined>
  >({});
  const draft = slot?.empty
    ? drafts[s.slot] === null
      ? undefined
      : (drafts[s.slot] ?? newRules(d.installedDlc))
    : undefined;
  const issues = useMemo(
    () => conflicts(d, current, s.dependencies),
    [d, current, s.dependencies, language()],
  );
  const impact = useImpacts(ids, map, issues);
  const update = (patch: Partial<Config>) => {
    const next = { ...s, ...patch };
    S(next);
    Status("保存中…");
    const n = ++rev.current;
    saveQueue.current = saveQueue.current
      .then(() => invoke("save_data", { data: next }))
      .then(() => {
        if (rev.current === n) Status("已保存");
      })
      .catch((e) => {
        Status("保存失败");
        fail(e);
      });
  };
  const commitProfile = (next: Profile, history = true) => {
    next = reconcileEnabled(next, d.items);
    if (history) {
      back.current = [...back.current.slice(-49), current];
      future.current = [];
    }
    update({
      profiles: s.profiles.map((p) =>
        p === current ? { ...next, updated: Date.now() } : p,
      ),
      active: next.name,
    });
  };
  const edit = (changes: Partial<Profile>) => {
    const next = { ...current, ...changes };
    if (next.cover && !next.ids.includes(next.cover)) delete next.cover;
    if (changes.ids && !changes.libraryOrder)
      next.libraryOrder = libraryOrder(next, d.items);
    commitProfile(next);
  };
  const commitTransfer = (profile: Profile, copy: boolean) => {
    setTransfer(undefined);
    sort(undefined);
    setOnce(undefined);
    if (copy) {
      add(profile);
      return;
    }
    reset(false);
    commitProfile(profile);
    notify(t("方案已更新，可撤销", "Profile updated · undo available"));
  };
  const undo = (redo = false) => {
    const from = redo ? future : back,
      to = redo ? back : future;
    const v = from.current.pop();
    if (v) {
      to.current.push(current);
      commitProfile(v, false);
    }
  };
  const reset = (clearHistory = true) => {
    if (clearHistory) {
      back.current = [];
      future.current = [];
    }
    Sel([]);
    GroupFilter("");
    T("全部");
    C("全部分类");
    R("所有来源");
    Q("");
    A(false);
  };
  const selectProfile = (name: string) => {
    if (name === s.active) return;
    reset();
    F(s.profiles.find((p) => p.name === name)?.ids[0] || "");
    update({ active: name });
  };
  const editProfile = (name: string) => {
    selectProfile(name);
    P("模组库");
  };
  const add = (p: Profile, link = false) => {
    p = { ...reconcileEnabled(p, d.items), updated: Date.now() };
    const base = p.name;
    let i = 2;
    while (s.profiles.some((x) => x.name === p.name))
      p = { ...p, name: base + " " + i++ };
    reset();
    update({
      profiles: [...s.profiles, p],
      active: p.name,
      ...(link ? { bindings: { ...s.bindings, [s.slot]: p.name } } : {}),
    });
    if (page !== "预设方案") P("模组库");
    F(p.ids[0] || "");
    notify(
      tr("已创建方案「") +
        p.name +
        tr("」") +
        (p.missing.length || p.ids.some((id) => !map.has(id))
          ? tr("，有未匹配项")
          : ""),
    );
  };
  const importFile = (raw: any) => {
    try {
      add(readProfile(raw, d.items));
    } catch (e) {
      fail(e);
    }
  };
  const changeSlot = (id: string) => {
    setOnce(undefined);
    const target = d.slots.find((x) => sid(x) === id);
    const link = !target?.empty && s.bindings[id];
    const bound = link && s.profiles.some((x) => x.name === link);
    if (bound && link !== s.active) reset();
    update({ slot: id, active: bound ? link : s.active });
  };
  const bind = (name: string) => {
    setOnce(undefined);
    if (name && s.active !== name) reset();
    update({
      active: name || s.active,
      ...(slot?.empty ? {} : { bindings: { ...s.bindings, [s.slot]: name } }),
    });
  };
  const changePage = (name: string) => {
    if (page === name) return;
    if (name === "启动诊断") dismiss(true);
    guard.go(() => {
      jumpTo(undefined);
      P(name);
      Sel([]);
      selectRecord(undefined);
      displayGroups(false);
    });
  };
  const diagnose = (time?: number) =>
    guard.go(() => {
      M(undefined);
      selectRecord(time);
      dismiss(true);
      P("启动诊断");
    });
  const visit = (id: string) =>
    guard.go(() => {
      M(undefined);
      reset(false);
      F(id);
      locate.current = id;
      P("模组库");
    });
  const exportData = async (v1 = false) => {
    try {
      const p = exportProfile(current, d.items);
      if (v1 && missing.length)
        throw Error(tr("含未匹配项，无法生成完整启动文件"));
      const path = await invoke<string>("export_json", {
        data: v1 ? { version: 1, mods: ids.map((x) => map.get(x)?.launch) } : p,
      });
      M({ type: "export", title: tr("已导出到本机"), value: path });
    } catch (e) {
      fail(e);
    }
  };
  const reload = async () => {
    Busy(true);
    try {
      await saveQueue.current;
      refreshMedia();
      const fresh = await invoke<Scan>("scan");
      D(fresh);
      setScanError("");
      if (defaultSlot(fresh, s.slot) !== s.slot) setOnce(undefined);
      S((prev) => ({
        ...prev,
        slot: defaultSlot(fresh, prev.slot),
        profiles: prev.profiles.map((p) => reconcileEnabled(p, fresh.items)),
      }));
      Sel([]);
      notify(tr("扫描完成 · ") + fresh.items.length + tr(" 个可用模组"));
    } catch (e) {
      setScanError(String(e));
    } finally {
      Busy(false);
    }
  };
  const active = useMemo(() => new Set(ids), [ids]);
  const cats = uniq(d.items.flatMap((x) => x.cats));
  const order = useMemo(
    () => libraryOrder(current, d.items),
    [current, d.items],
  );
  const enabledFirst = useMemo(
    () => moveDisabledToEnd(order, active),
    [order, active],
  );
  const ordered = useMemo(
    () => order.flatMap((id) => (map.has(id) ? [map.get(id)!] : [])),
    [order, map],
  );
  const filter = ordered.filter(
    (m) =>
      (!group || groups.find((g) => g.name === group)?.ids.includes(m.id)) &&
      (src === "所有来源" || (m.steam ? "工坊" : "本地") === src) &&
      (cat === "全部分类" || m.cats.includes(cat)) &&
      [
        m.title,
        m.folder,
        m.published,
        ...m.tags,
        ...m.cats,
        ...m.cats.map(tr),
        ...m.heroes,
      ]
        .join(" ")
        .toLowerCase()
        .includes(q.trim().toLowerCase()),
  );
  const tabs: Record<string, Mod[]> = {
    全部: filter,
    已启用: filter.filter((x) => active.has(x.id)),
    未启用: filter.filter((x) => !active.has(x.id)),
    收藏: filter.filter((x) => s.fav.includes(x.id)),
  };
  const rows = tabs[tab];
  if (alpha) rows.sort((a, b) => a.title.localeCompare(b.title, language()));
  const shown = rows.map((x) => x.id);
  const commitOrder = (next: string[]) =>
    edit({ libraryOrder: next, ids: next.filter((id) => active.has(id)) });
  const { preview, begin, suppressClick } = useReorder(
    order,
    active,
    shown,
    commitOrder,
  );
  const lifted = preview && map.get(preview.anchor);
  const favorite = (id: string) => update({ fav: toggle(s.fav, id) });
  const selectAll = shown.length > 0 && shown.every((id) => sel.includes(id));
  const m = rows.find((x) => x.id === focus) || rows[0];
  const filterKey = JSON.stringify([q, tab, cat, src, group, alpha, grid]);
  const prevFilter = useRef(filterKey);
  const view = useRef(remembered);
  const saveView = () => writeLocal(libKey, view.current);
  React.useLayoutEffect(() => {
    closeMenu();
    Sel([]);
    if (prevFilter.current !== filterKey) {
      restoreScroll.current = 0;
      L(70);
      prevFilter.current = filterKey;
    }
    if (page !== "模组库") return;
    const el = scroll.current;
    const target = locate.current;
    if (target) L(Math.max(70, shown.indexOf(target) + 30));
    else L(restoreScroll.current ? view.current.limit : 70);
    if (el) el.scrollTop = restoreScroll.current;
    return () => {
      if (el) {
        restoreScroll.current = view.current.top;
        saveView();
      }
    };
  }, [filterKey, page, s.active]);
  React.useLayoutEffect(() => {
    if (page !== "模组库") return;
    if (locate.current && scroll.current) {
      const node = scroll.current.querySelector<HTMLElement>(".item.focused");
      if (node) {
        node.scrollIntoView({ block: "center" });
        locate.current = "";
      }
    }
    view.current = {
      q,
      tab,
      cat,
      src,
      group,
      grid,
      alpha,
      focus,
      top: scroll.current?.scrollTop ?? 0,
      limit,
    };
    saveView();
  }, [page, filterKey, limit, focus]);
  useEffect(() => {
    if (page !== "模组库") return;
    window.addEventListener("pagehide", saveView);
    return () => window.removeEventListener("pagehide", saveView);
  }, [page, libKey]);
  const enable = (keys: string[], yes: boolean) =>
    edit(changeEnabled(order, ids, keys, yes));
  const batch = (keys: string[], yes: boolean) => {
    const changed = keys.filter((id) => active.has(id) !== yes);
    if (!changed.length) return;
    enable(changed, yes);
    Sel([]);
    notify(
      (yes ? tr("已启用") : tr("已禁用")) +
        " " +
        changed.length +
        tr(" 项，仅修改当前方案"),
    );
  };
  const addToGroup = (keys: string[], name?: string) => {
    if (name === undefined) {
      M({ type: "group", title: tr("新建分组"), ids: keys });
      return;
    }
    edit({ groups: assignGroup(groups, name, keys) });
    Sel([]);
    GroupFilter("");
    notify(tr("已加入分组「") + name + tr("」"));
  };
  const range = (id: string, shift: boolean) => {
    if (shift && shown.includes(anchor.current)) {
      const a = shown.indexOf(anchor.current),
        b = shown.indexOf(id);
      Sel(uniq([...sel, ...shown.slice(Math.min(a, b), Math.max(a, b) + 1)]));
    } else Sel(toggle(sel, id));
    anchor.current = id;
  };
  const reposition = (pick: string[], to: number, library = false) => {
    if (!pick.length) return;
    if (library) commitOrder(move(order, pick, to));
    else edit({ ids: move(ids, pick, to) });
    A(false);
  };
  const requestMove = (keys: string[], library = false) =>
    M({
      type: "move",
      library,
      title: library ? tr("移动到指定位置") : tr("移动到指定优先级"),
      ids: keys,
      value: String(
        (library ? order : ids).findIndex((id) => keys.includes(id)) + 1,
      ),
    });
  const moveSelection = (keys: string[], to?: number) =>
    to === undefined ? requestMove(keys, true) : reposition(keys, to, true);
  const revealMods = async (keys: string[], workshop: boolean) => {
    let failed = 0;
    for (const id of keys) {
      try {
        await invoke("reveal", { id, workshop });
      } catch (error) {
        if (keys.length === 1) return fail(error);
        failed++;
      }
    }
    if (failed)
      notify(tr("有 ") + failed + tr(" 项无法打开，请重新扫描后重试"));
  };
  const requestReveal = (keys: string[], workshop: boolean) => {
    if (keys.length === 1) return revealMods(keys, workshop);
    M({
      type: "reveal",
      title: workshop ? tr("打开创意工坊页面") : tr("打开模组目录"),
      ids: keys,
      workshop,
    });
  };
  const moveGroup = (i: number, by: number) => {
    const from = groups[i],
      other = groups[i + by];
    if (!other) return;
    const next = groups.slice();
    next.splice(i, 1);
    next.splice(i + by, 0, from);
    const union = uniq(
      next.flatMap((g) => ids.filter((id) => g.ids.includes(id))),
    );
    let cursor = 0;
    edit({
      groups: next,
      ids: ids.map((id) => (union.includes(id) ? union[cursor++] : id)),
    });
  };
  const [startMsg, StartMsg] = useState("");
  const [report, setReport] = useState<Report>();
  const [pid, watch] = useState<number>();
  const [dismissed, dismiss] = useState(false);
  useEffect(() => {
    if (!home) setOnce(undefined);
  }, [home]);
  useEffect(() => {
    if (!pid) return;
    let live = true,
      timeout = 0;
    const poll = async () => {
      try {
        const next = await invoke<Report>("launch_result", { pid });
        if (!live) return;
        setReport(next);
        journal.receive(next);
        StartMsg(
          next.incomplete || next.failed
            ? reportSummary(next)
            : loadAlert(next) || reportSummary(next),
        );
        if (next.finished) {
          watch(undefined);
          if (next.slot && !guard.changed.current) {
            const saved = next.slot;
            D((data) =>
              data.account === next.account
                ? {
                    ...data,
                    slots: data.slots.map((x) =>
                      x.steam &&
                      x.index === saved.index &&
                      x.token === next.previousToken
                        ? saved
                        : x,
                    ),
                  }
                : data,
            );
          }
          if (
            next.failed ||
            next.incomplete ||
            !!loadAlert(next) ||
            next.persisted?.matched === false
          )
            dismiss(false);
          return;
        }
        timeout = window.setTimeout(poll, 2500);
      } catch {
        if (live) {
          if (journal.active.current)
            journal.record({
              ...journal.active.current,
              error: tr("无法读取本次启动记录"),
            });
          StartMsg(tr("无法读取本次启动记录"));
          watch(undefined);
        }
      }
    };
    timeout = window.setTimeout(poll, 1500);
    return () => {
      live = false;
      window.clearTimeout(timeout);
    };
  }, [pid]);
  const run = async (
    op: string,
    sl: Slot,
    key?: number,
    launchIds = ids,
    changes?: Rules,
    edits?: SavePatch,
  ) => {
    Busy(true);
    M(undefined);
    try {
      await saveQueue.current;
      const res = await invoke("operate", {
        req: {
          account: d.account,
          steam: sl.steam,
          index: sl.index,
          action: op,
          edits,
          key,
          token: sl.token,
          ids: op === "launch" ? launchIds : [],
          rules: changes,
        },
      });
      if (op !== "launch") {
        D({ ...d, slots: res });
        if (op === "remove_campaign" || op === "restore") {
          setOnce(undefined);
          setLink(false);
          setDrafts((prev) => ({ ...prev, [sid(sl)]: undefined }));
          if (op === "remove_campaign") {
            update(forgetCampaign(s, sid(sl)));
            notify(tr("战役已删除，可在当前槽位的「备份恢复」中恢复"));
            return;
          }
        }
        notify(
          op === "edit_save"
            ? tr("已备份并保存，可在「备份恢复」恢复原档")
            : op === "options"
              ? tr("已备份原档，战役设置已保存")
              : op === "backup"
                ? tr("完整槽位备份已校验")
                : tr("已恢复并备份恢复前的存档"),
        );
        return;
      }
      setDrafts((prev) => ({ ...prev, [sid(sl)]: undefined }));
      if (modal?.entry) {
        journal.active.current = modal.entry;
        journal.record(modal.entry);
      }
      if (link && once && !sl.empty)
        bind(s.profiles.includes(once) ? once.name : "");
      setOnce(undefined);
      setLink(false);
      setReport(undefined);
      dismiss(false);
      StartMsg(tr("游戏已启动，正在核对加载日志…"));
      watch(res.pid);
    } catch (e) {
      if (op === "options" || op === "edit_save") throw e;
      if (op === "launch") {
        if (modal?.entry) journal.record({ ...modal.entry, error: String(e) });
        M({ type: "launchError", title: tr("无法启动战役"), value: String(e) });
        return;
      }
      fail(e);
    } finally {
      Busy(false);
    }
  };
  const duplicateGroup =
    modal?.type === "group" &&
    groups.some((g) => g.name === modal.value?.trim());
  const moveLimit = modal?.library
    ? order.length - modal.ids!.length + 1
    : ids.length;
  const validPosition =
    Number.isInteger(Number(modal?.value)) &&
    Number(modal?.value) >= 1 &&
    Number(modal?.value) <= moveLimit;
  const submit = () => {
    if (!modal) return;
    const { type } = modal;
    const name = modal.value?.trim() || "";
    if (
      type === "new" ||
      type === "copy" ||
      type === "rename" ||
      type === "group"
    ) {
      if (!name) return notify(tr("名称不能为空"));
      if (type === "group") {
        if (duplicateGroup) return;
        addToGroup(modal.ids!, name);
      } else {
        if (s.profiles.some((x) => x.name === name))
          return notify(tr("方案名已存在"));
        if (type === "rename") {
          reset();
          update({
            active: name,
            profiles: s.profiles.map((p) =>
              p === current ? { ...p, name, updated: Date.now() } : p,
            ),
            bindings: Object.fromEntries(
              Object.entries(s.bindings).map(([k, v]) => [
                k,
                v === current.name ? name : v,
              ]),
            ),
          });
        } else add(type === "new" ? blank(name) : { ...current, name });
      }
    } else if (type === "move") {
      if (!validPosition) return;
      reposition(modal.ids!, +name, modal.library);
    } else if (type === "reveal") {
      void revealMods(modal.ids!, !!modal.workshop);
    } else if (type === "delete") {
      reset();
      const left = s.profiles.filter((p) => p !== current);
      update({
        active: left[0].name,
        profiles: left,
        bindings: Object.fromEntries(
          Object.entries(s.bindings).filter(([, v]) => v !== current.name),
        ),
      });
    } else if (type === "clear") {
      edit({ missing: [], ids: ids.filter((id) => map.has(id)) });
    } else if (type === "alias") {
      update({ aliases: { ...s.aliases, [s.slot]: name } });
    } else if (type === "repairFolder" && modal.id && modal.value) {
      const id = modal.id,
        target = modal.value;
      M(undefined);
      Busy(true);
      saveQueue.current
        .then(async () => {
          const next = renameLocalId(s, id, "l:" + target);
          await invoke("repair_folder", { id, target, data: next });
          S(next);
          reset();
          F("l:" + target);
          await reload();
        })
        .catch(fail)
        .finally(() => Busy(false));
      return;
    } else if (type === "promote") {
      M(undefined);
      Busy(true);
      invoke("promote_nested", { id: modal.id })
        .then(reload)
        .catch(fail)
        .finally(() => Busy(false));
      return;
    } else if (
      type === "launch" ||
      type === "restore" ||
      type === "remove_campaign"
    ) {
      if (type === "launch" && (!home || busy)) return;
      run(type, modal.slot!, modal.key, modal.ids, modal.rules);
      return;
    }
    M(undefined);
  };
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if (
        modal ||
        smart ||
        transfer ||
        document.querySelector("dialog[open]") ||
        preview ||
        page !== "模组库" ||
        /INPUT|SELECT|TEXTAREA/.test((e.target as HTMLElement).tagName)
      )
        return;
      if (e.ctrlKey && e.key === "a") {
        e.preventDefault();
        Sel(shown);
      }
      if (e.ctrlKey && e.key === "z") {
        e.preventDefault();
        undo(e.shiftKey);
      }
      if (e.ctrlKey && e.key === "y") {
        e.preventDefault();
        undo(true);
      }
      if (e.key === "Escape") Sel([]);
      if (
        e.altKey &&
        m &&
        active.has(m.id) &&
        ["ArrowUp", "ArrowDown"].includes(e.key)
      ) {
        e.preventDefault();
        reposition([m.id], ids.indexOf(m.id) + (e.key === "ArrowUp" ? 0 : 2));
      }
    };
    window.addEventListener("keydown", handler);
    return () => window.removeEventListener("keydown", handler);
  });
  const askStart = async (plan: Profile) => {
    if (!home || busy || slot?.recovery) return;
    if (!slot || slot.error) return notify(tr("请先选择有效的战役槽位"));
    const diff = compareMods(slot, plan, map);
    const warnings = conflicts(d, plan, s.dependencies);
    const entry: Entry = {
      time: Date.now(),
      account: d.account,
      index: slot.index,
      ids: plan.ids,
      revisions: snapshot(plan.ids, map),
      plan: plan.name,
      estate: draft?.estate || slot.estate || tr("新建战役"),
      dlc: (draft ?? slot.rules)?.dlc,
      issues: [],
    };
    Busy(true);
    checkStart(true);
    try {
      const rules = draft
        ? { ...draft, estate: draft.estate.trim() }
        : undefined;
      const issues = await invoke<Issue[]>("operate", {
        req: {
          action: "preflight",
          account: d.account,
          steam: slot.steam,
          index: slot.index,
          token: slot.token,
          ids: plan.ids,
          rules,
        },
      }).catch((error): Issue[] => [
        { kind: "launch", detail: String(error), block: true },
      ]);
      for (const detail of changedMods(plan, map, baseline))
        issues.push({ kind: "updated", detail, block: false });
      for (const missing of [
        ...plan.missing,
        ...plan.ids.filter((id) => !map.has(id)),
      ])
        issues.push({ kind: "missing", detail: missing, block: true });
      for (const w of warnings.filter((w) => w.type === "前置"))
        issues.push({
          kind: "required",
          detail: w.label,
          owner: w.need && map.has(w.need) ? w.need : w.ids[0],
          block: false,
        });
      // The native check already resolves inferred providers in load order,
      // including DLC and files the library scanner could not read.
      entry.issues = issues;
      const nativeOpening = issues.some((i) => i.kind === "template_fallback");
      if (nativeOpening) {
        entry.dlc = undefined;
        entry.estate = tr("新建战役");
      }
      M({
        type: "launch",
        entry,
        issues,
        rules: nativeOpening ? undefined : rules,
        unchanged: diff.unchanged,
        title: issues.length
          ? tr("启动前检查提示")
          : slot.empty
            ? tr("新建战役并启用预设")
            : diff.unchanged
              ? tr("确认继续战役")
              : tr("应用预设并启动"),
        slot,
        ids: plan.ids,
        value: plan.name,
        issueCount:
          plan.ids.length === ids.length &&
          plan.ids.every((id, i) => id === ids[i]) &&
          impact.count !== null
            ? impact.count
            : undefined,
        removed: diff.removed,
      });
    } catch (e) {
      journal.record({ ...entry, error: String(e) });
      M({ type: "launchError", title: tr("无法启动战役"), value: String(e) });
    } finally {
      Busy(false);
      checkStart(false);
    }
  };
  const toggleAll = () => Sel(selectAll ? [] : shown);
  const check = (
    yes: boolean,
    label: string,
    on: (e: React.MouseEvent) => void,
  ) => (
    <button
      role="checkbox"
      aria-checked={yes}
      aria-label={label}
      className={"box " + (yes ? "on" : "")}
      onClick={(e) => {
        e.stopPropagation();
        on(e);
      }}
    >
      {yes && <Check />}
    </button>
  );
  if (scanError) return <Detection error={scanError} retry={reload} />;
  const nav = [
    ["战役大厅", Castle, d.slots.filter((x) => x.estate).length],
    ["模组库", Library, d.items.length],
    ["预设方案", Layers3, s.profiles.length],
    ["冲突检查", ShieldAlert, impact.count],
    ["饰品图鉴", BookOpen, null],
    ["炼金词条", FlaskConical, null],
    ["怪物图鉴", Skull, null],
    ["Boss 图鉴", Crown, null],
    ["引擎扩展", Cpu, null],
    ["启动诊断", Activity, null],
  ] as const;
  const option = (id: string) => map.get(id)?.title || id;
  return (
    <div className={"app " + s.density + " " + s.accent}>
      <nav>
        <header>
          <Brand />
          <div>
            Darkest<small>MOD STUDIO</small>
          </div>
        </header>
        {nav.map(([name, Icon, num], i) => (
          <React.Fragment key={name}>
            {i % 4 === 0 && (
              <div className="navTitle">
                {tr(["游戏管理", "游戏图鉴", "工具"][i / 4])}
              </div>
            )}
            <button
              className={page === name ? "navOn" : ""}
              disabled={busy}
              onClick={() => changePage(name)}
            >
              <Icon />
              {tr(name)}
              {num !== null && <small>{num}</small>}
            </button>
          </React.Fragment>
        ))}
        <div className="navSpace" />
        <button
          disabled={busy}
          className={page === "设置" ? "navOn" : ""}
          onClick={() => changePage("设置")}
        >
          <Settings />
          {tr("设置")} {d.notes.length > 0 && <i className="dot" />}
        </button>
        <div className="gameBadge">
          <Gamepad2 />
          <div>
            {tr("暗黑地牢")} <span>Ⅰ</span>
            <small className={steamHint(d).tip ? "attention" : ""}>
              {steamHint(d).label}
            </small>
          </div>
        </div>
      </nav>
      <DestinationContext.Provider value={jump}>
        <div className={home || standalone ? "wrapper home" : "wrapper"}>
          <div className="top flex">
            <h1>{tr(page)}</h1>
            {!home && !standalone && (
              <>
                <div className="divider" />
                <div className="profilePicker">
                  <Layers3 />
                  <Dropdown
                    label={tr("当前编辑方案")}
                    value={s.active}
                    onChange={selectProfile}
                    options={s.profiles.map((p) => ({
                      label: p.name,
                      value: p.name,
                    }))}
                  />
                </div>
                <button
                  className="icon"
                  title={tr("新建方案")}
                  onClick={() => M({ type: "new", title: tr("新建空白方案") })}
                >
                  <Plus />
                </button>
              </>
            )}
            {page === "模组库" && (
              <button
                className="groupButton"
                title={tr("方案分组")}
                aria-expanded={showGroups}
                onClick={() => displayGroups(!showGroups)}
              >
                <FolderOpen />
                <span>{tr("方案分组")}</span>
                {groups.length}
              </button>
            )}
            {page === "模组库" && (
              <div className="flex packActions">
                <button
                  disabled={busy}
                  onClick={() => setTransfer("import")}
                  title={t(
                    "安装模组、导入排序或整合包",
                    "Install mods or import order / pack",
                  )}
                >
                  <PackageOpen />
                  <span>{t("安装与导入", "Import")}</span>
                </button>
                <button
                  disabled={busy}
                  onClick={() => setTransfer("export")}
                  title={t("导出排序或整合包", "Export order or pack")}
                >
                  <Download />
                  <span>{t("导出", "Export")}</span>
                </button>
              </div>
            )}
            <span className="push saved">
              {!standalone && <CheckCircle2 size={14} />}
              {standalone
                ? enemies || alchemy
                  ? tr("只读图鉴")
                  : ""
                : tr(status)}
            </span>
            {page === "设置" && (
              <>
                <button
                  title="github.com/harlan-pz/darkest-mod-studio"
                  onClick={() =>
                    invoke("reveal", { id: "@github", workshop: false }).catch(
                      fail,
                    )
                  }
                >
                  <Github />
                  GitHub
                </button>
                <button
                  title={t(
                    "在 GitHub 打开中文图文手册",
                    "Open the English guide on GitHub",
                  )}
                  onClick={() =>
                    invoke("reveal", {
                      id: language() === "en" ? "@guide-en" : "@guide-zh",
                      workshop: false,
                    }).catch(fail)
                  }
                >
                  <BookOpen />
                  {t("使用说明", "User guide")}
                </button>
              </>
            )}
            {(home || codex) && (
              <button disabled={busy} onClick={() => showAtlas(true)}>
                <Search />
                {tr("搜索图鉴")}
              </button>
            )}
            {home && report && (
              <button onClick={() => diagnose()}>{tr("启动诊断")}</button>
            )}
            <button disabled={busy} onClick={() => guard.go(reload)}>
              <RefreshCw className={busy ? "spin" : ""} />
              {tr("重新扫描")}
            </button>
            <LanguagePicker />
          </div>
          {page === "启动诊断" && (
            <Diagnostics
              history={journal.history}
              retry={busy ? undefined : reload}
              persisted={journal.persisted}
              focus={recordTime}
              visit={visit}
              items={d.items}
            />
          )}
          {page === "引擎扩展" && (
            <React.Suspense fallback={<div className="page">DME …</div>}>
              <Engine busy={busy} setBusy={Busy} />
            </React.Suspense>
          )}
          {codex && (
            <React.Suspense
              fallback={
                <div className="alc-empty">
                  {t("正在载入图鉴…", "Opening compendium…")}
                </div>
              }
            >
              {page === "饰品图鉴" && <TrinketCodex key={jumpIndex} data={d} />}
              {alchemy && <AlchemyCodex key={jumpIndex} />}
              {enemies && (
                <MonsterCodex
                  key={jumpIndex}
                  data={d}
                  boss={page === "Boss 图鉴"}
                />
              )}
            </React.Suspense>
          )}
          {page === "模组库" && (
            <div className="library">
              <div className="main">
                {!!affected.length && (
                  <small className="linkedNote" title={affected.join(" / ")}>
                    {tr("关联战役")} · {affected.join(" / ")}
                  </small>
                )}
                {showGroups && (
                  <div className="groupShelf">
                    <div className="navTitle flex">
                      {tr("方案分组")}
                      <button
                        className="icon push"
                        title={tr("为已选择项分组")}
                        onClick={() =>
                          sel.length
                            ? M({
                                type: "group",
                                title: tr("新建分组"),
                                ids: sel,
                              })
                            : notify(tr("请先在列表中勾选模组"))
                        }
                      >
                        <Plus />
                      </button>
                      <button
                        className="icon"
                        onClick={() => displayGroups(false)}
                      >
                        <X />
                      </button>
                    </div>
                    <div className="groups">
                      {groups.map((g, i) => (
                        <div className="group" key={g.name}>
                          <button
                            className={group === g.name ? "navOn" : ""}
                            onClick={() => {
                              reset(false);
                              GroupFilter(group === g.name ? "" : g.name);
                              displayGroups(false);
                            }}
                          >
                            <FolderOpen />
                            <span>{g.name}</span>
                            <small>{g.ids.length}</small>
                          </button>
                          <div className="groupTools">
                            <button
                              title={tr("启用整组")}
                              onClick={() => enable(g.ids, true)}
                            >
                              <Check />
                            </button>
                            <button
                              title={tr("禁用整组")}
                              onClick={() => enable(g.ids, false)}
                            >
                              <X />
                            </button>
                            <button
                              title={tr("按组上移")}
                              disabled={!i}
                              onClick={() => moveGroup(i, -1)}
                            >
                              <ArrowUp />
                            </button>
                            <button
                              title={tr("按组下移")}
                              disabled={i === groups.length - 1}
                              onClick={() => moveGroup(i, 1)}
                            >
                              <ArrowDown />
                            </button>
                            <button
                              title={tr("解散分组")}
                              onClick={() => {
                                GroupFilter("");
                                edit({ groups: groups.filter((v) => v !== g) });
                              }}
                            >
                              <Trash2 />
                            </button>
                          </div>
                        </div>
                      ))}
                      {!groups.length && (
                        <div className="groupHint">
                          {tr("勾选模组后创建分组，")}
                          <br />
                          {tr("可整组启用和排序。")}
                        </div>
                      )}
                    </div>
                  </div>
                )}
                <div className="filters flex">
                  <label className="search">
                    <Search />
                    <input
                      value={q}
                      placeholder={tr("搜索模组、标签、角色或 ID")}
                      onChange={(e) => Q(e.target.value)}
                    />
                    {q && (
                      <button className="icon" onClick={() => Q("")}>
                        <X />
                      </button>
                    )}
                  </label>
                  <Dropdown
                    label={tr("分类")}
                    value={cat}
                    onChange={C}
                    options={["全部分类", ...cats].map((value) => ({
                      value,
                      label: tr(value),
                    }))}
                  />
                  <Dropdown
                    label={tr("来源")}
                    value={src}
                    onChange={R}
                    options={["所有来源", "工坊", "本地"].map((value) => ({
                      value,
                      label: tr(value),
                    }))}
                  />
                  <div className="seg">
                    <button
                      className={!grid ? "on" : ""}
                      title={tr("列表")}
                      onClick={() => G(false)}
                    >
                      <List />
                    </button>
                    <button
                      className={grid ? "on" : ""}
                      title={tr("卡片")}
                      onClick={() => G(true)}
                    >
                      <LayoutGrid />
                    </button>
                  </div>
                </div>
                <div className="flex controls">
                  <div className="tabs">
                    {Object.entries(tabs).map(([t, r]) => (
                      <button
                        key={t}
                        className={tab === t ? "chosen" : ""}
                        onClick={() => T(t)}
                      >
                        {tr(t)}
                        <small>{r.length}</small>
                      </button>
                    ))}
                  </div>
                  <div className="push flex">
                    <button
                      className="smartButton"
                      onClick={() => sort({})}
                      title={t("智能排序", "Smart sort")}
                    >
                      <ArrowUpDown />
                      <span>{t("智能排序", "Smart sort")}</span>
                    </button>
                    {tab === "全部" && (
                      <button
                        className="disabledLast"
                        title={tr(
                          "整理当前方案的全部模组，保留各组顺序和加载优先级",
                        )}
                        disabled={enabledFirst === order}
                        onClick={() => {
                          A(false);
                          edit({ libraryOrder: enabledFirst });
                          notify(
                            tr(
                              "当前方案的未启用模组已移至底部，可按 Ctrl+Z 撤销",
                            ),
                          );
                        }}
                      >
                        <ArrowDownToLine />
                        {tr("未启用置低")}
                      </button>
                    )}
                    <button
                      className="icon"
                      title={tr("撤销 Ctrl+Z")}
                      disabled={!back.current.length}
                      onClick={() => undo()}
                    >
                      <Undo2 />
                    </button>
                    <button
                      className="icon"
                      title={tr("重做 Ctrl+Y")}
                      disabled={!future.current.length}
                      onClick={() => undo(true)}
                    >
                      <Redo2 />
                    </button>
                  </div>
                </div>
                {group && (
                  <button onClick={() => GroupFilter("")}>
                    <X />
                    {group}
                  </button>
                )}
                {sel.length > 0 ? (
                  <div className="batch flex">
                    {check(selectAll, tr("全选"), toggleAll)}
                    <b>
                      {tr("已选")} {sel.length}
                    </b>
                    <button
                      disabled={sel.every((id) => active.has(id))}
                      onClick={() => batch(sel, true)}
                    >
                      {tr("启用")}
                    </button>
                    <button
                      disabled={sel.every((id) => !active.has(id))}
                      onClick={() => batch(sel, false)}
                    >
                      {tr("禁用")}
                    </button>
                    <button
                      title={tr("置顶")}
                      onClick={() => moveSelection(sel, 1)}
                    >
                      <ChevronsUp />
                    </button>
                    <button
                      title={tr("置底")}
                      onClick={() => moveSelection(sel, order.length)}
                    >
                      <ChevronsDown />
                    </button>
                    <button onClick={() => moveSelection(sel)}>
                      {tr("移动到")}
                    </button>
                    <button
                      title={tr("编组")}
                      onClick={() =>
                        M({
                          type: "group",
                          title: tr("为选中项创建分组"),
                          ids: sel,
                        })
                      }
                    >
                      <FolderPlus />
                    </button>
                    <button
                      className="icon push"
                      title={tr("取消选择")}
                      onClick={() => Sel([])}
                    >
                      <X />
                    </button>
                  </div>
                ) : grid ? (
                  <div className="flex batch">
                    {check(false, tr("全选筛选结果"), toggleAll)}
                    <button onClick={toggleAll}>
                      {tr("全选")} {shown.length} {tr("项")}
                    </button>
                    <button className="push" onClick={() => A(!alpha)}>
                      {alpha ? tr("按名称 A–Z 排列") : tr("按优先级排列")} ↕
                    </button>
                  </div>
                ) : (
                  <div className="row tableHead">
                    <span />
                    {check(false, tr("全选筛选结果"), toggleAll)}
                    <button onClick={() => A(false)}>{tr("优先级")}</button>
                    <button onClick={() => A(!alpha)}>
                      {tr("模组名称")} {alpha ? " A–Z" : "↕"}
                    </button>
                    <span>{tr("来源")}</span>
                    <span className="starLabel">{tr("收藏")}</span>
                    <span>{tr("启用")}</span>
                  </div>
                )}
                <div
                  className={
                    "scroller " +
                    (grid ? "cards" : "") +
                    (preview ? " reordering" : "")
                  }
                  ref={scroll}
                  onClickCapture={suppressClick}
                  onScroll={(e) => {
                    const el = e.currentTarget;
                    view.current.top = el.scrollTop;
                    restoreScroll.current = el.scrollTop;
                    if (el.scrollTop + el.clientHeight > el.scrollHeight - 400)
                      L((n) => n + 60);
                  }}
                >
                  {rows.slice(0, limit).map((x, index) => {
                    const id = x.id,
                      enabled = active.has(id),
                      n = preview?.ranks.get(id) ?? ids.indexOf(id) + 1,
                      offset = (preview?.offsets.get(id) ?? index) - index;
                    return (
                      <div
                        key={id}
                        tabIndex={-1}
                        onContextMenu={(event) => {
                          if (preview) return;
                          const mods = menuTargets(rows, sel, x);
                          if (!sel.includes(id)) Sel([]);
                          F(id);
                          const trigger = event.currentTarget;
                          const rect = trigger.getBoundingClientRect();
                          setMenu({
                            mods,
                            trigger,
                            x: event.clientX || rect.left + 16,
                            y: event.clientY || rect.top + 16,
                          });
                        }}
                        style={
                          offset
                            ? { transform: "translateY(" + offset * 100 + "%)" }
                            : undefined
                        }
                        className={
                          "row item " +
                          (!grid && !alpha ? "sortable " : "") +
                          (id === m?.id ? "focused " : "") +
                          (sel.includes(id) ? "selected " : "") +
                          (preview?.picked.has(id) ? "dragging" : "")
                        }
                        onPointerDown={
                          !grid && !alpha
                            ? (e) => begin(e, id, sel.includes(id) ? sel : [id])
                            : undefined
                        }
                        onClick={(e) => {
                          F(id);
                          if (e.ctrlKey || e.shiftKey) range(id, e.shiftKey);
                        }}
                      >
                        <span
                          className="grip"
                          title={
                            alpha
                              ? tr("点表头「优先级」后拖动排序")
                              : tr("拖动整行排序，Esc 取消")
                          }
                        >
                          <GripVertical />
                        </span>
                        {check(sel.includes(id), tr("选择 ") + x.title, (e) =>
                          range(id, e.shiftKey),
                        )}
                        <button
                          disabled={!enabled}
                          className="rank"
                          title={tr("调整优先级")}
                          onClick={(e) => {
                            e.stopPropagation();
                            requestMove([id]);
                          }}
                        >
                          {n ? String(n).padStart(2, "0") : "—"}
                        </button>
                        <div className="name">
                          <div className="thumb">
                            <Picture m={x} />
                          </div>
                          <div>
                            <strong title={x.title}>{x.title}</strong>
                            <small>
                              {x.cats.slice(0, 2).map(tr).join(" · ")}　v
                              {x.version}
                            </small>
                          </div>
                        </div>
                        <span className={"source " + (x.steam ? "steam" : "")}>
                          {x.steam ? tr("工坊") : tr("本地")}
                        </span>
                        <Favorite
                          title={x.title}
                          fav={s.fav.includes(id)}
                          star={() => favorite(id)}
                        />
                        <button
                          role="switch"
                          aria-checked={enabled}
                          aria-label={
                            (enabled ? tr("禁用 ") : tr("启用 ")) + x.title
                          }
                          className={"switch " + (enabled ? "checked" : "")}
                          onClick={(e) => {
                            e.stopPropagation();
                            enable([id], !enabled);
                          }}
                        >
                          <i />
                        </button>
                      </div>
                    );
                  })}
                  {preview && lifted && (
                    <div
                      className={
                        "lifted flex" + (preview.inside ? "" : " outside")
                      }
                      aria-hidden="true"
                    >
                      <GripVertical />
                      <div className="thumb">
                        <Picture m={lifted} />
                      </div>
                      <strong>{lifted.title}</strong>
                      {preview.picked.size > 1 && (
                        <span>
                          {tr("共")} {preview.picked.size} {tr("项")}
                        </span>
                      )}
                      <b>
                        {preview.inside
                          ? preview.ranks.has(lifted.id)
                            ? tr("优先级 ") +
                              String(preview.ranks.get(lifted.id)).padStart(
                                2,
                                "0",
                              )
                            : tr("未启用 · 第 ") + preview.position + tr(" 行")
                          : tr("松开取消")}
                      </b>
                    </div>
                  )}
                  {!rows.length && (
                    <Empty>
                      {tr("没有符合条件的模组")}
                      <button onClick={() => reset(false)}>
                        {tr("清空筛选")}
                      </button>
                    </Empty>
                  )}
                </div>
              </div>
              {m ? (
                <Details
                  key={m.id}
                  m={m}
                  fav={s.fav.includes(m.id)}
                  star={() => favorite(m.id)}
                  needs={s.dependencies[m.id] || []}
                  items={d.items}
                  setNeeds={(a) =>
                    update({ dependencies: { ...s.dependencies, [m.id]: a } })
                  }
                  toast={notify}
                />
              ) : (
                <aside className="details">
                  <Empty>{tr("请选择一个模组")}</Empty>
                </aside>
              )}
            </div>
          )}

          {page === "预设方案" && (
            <section className="page">
              <div className="flex">
                <h2>{tr("我的方案")}</h2>
                {slot && !slot.empty && !slot.recovery && !slot.error && (
                  <button
                    className="push"
                    title={slotName(slot, s, d.account)}
                    onClick={() => add(fromSave(d.items, slot))}
                  >
                    <Copy />
                    {tr("从当前存档创建")}
                  </button>
                )}
                <button
                  className={slot && !slot.empty ? "" : "push"}
                  onClick={() => setTransfer("import")}
                >
                  <Upload />
                  {t("导入排序或整合包", "Import order / pack")}
                </button>
                <button
                  className="primary"
                  onClick={() => M({ type: "new", title: tr("新建空白方案") })}
                >
                  <Plus />
                  {tr("新建方案")}
                </button>
              </div>
              <p>
                {tr(
                  "点击卡片选中方案，点击「编辑模组」进入模组库。选择方案不会改写存档。",
                )}
              </p>
              {s.profiles.map((p) => (
                <div
                  className={
                    "panel profileCard " + (p === current ? "activePanel" : "")
                  }
                  onClick={(e) => {
                    if (
                      !(e.target as Element).closest("button,dialog,textarea")
                    )
                      selectProfile(p.name);
                  }}
                  key={p.name}
                >
                  <div className="flex">
                    <Layers3 />
                    <h3>
                      <button
                        className="profileName"
                        aria-pressed={p === current}
                        onClick={() => selectProfile(p.name)}
                      >
                        {p.name}
                      </button>
                    </h3>
                    <span className="muted">
                      {p.ids.length}{" "}
                      {language() === "en" && p.ids.length === 1
                        ? "mod ·"
                        : tr("项 ·")}{" "}
                      {p.groups.length}{" "}
                      {language() === "en" && p.groups.length === 1
                        ? "group"
                        : tr("组")}
                    </span>
                    {p === current && (
                      <>
                        <span className="push currentProfile">
                          <Check />
                          {tr("已选中")}
                        </span>
                        <button onClick={() => editProfile(p.name)}>
                          {tr("编辑模组")}
                          <ChevronRight />
                        </button>
                      </>
                    )}
                  </div>
                  <div className="stack">
                    {p.ids.slice(0, 10).map(
                      (id) =>
                        map.has(id) && (
                          <div className="thumb" key={id}>
                            <Picture m={map.get(id)!} />
                          </div>
                        ),
                    )}
                    {p.ids.length > 10 && <small>+ {p.ids.length - 10}</small>}
                  </div>
                  <ProfileInfo
                    profile={p}
                    data={d}
                    settings={s}
                    items={map}
                    save={p === current ? edit : undefined}
                  />
                  {p === current && (
                    <>
                      <div className="flex wrap">
                        <button
                          onClick={() =>
                            M({
                              type: "rename",
                              title: tr("重命名方案"),
                              value: p.name,
                            })
                          }
                        >
                          <Pencil />
                          {tr("重命名")}
                        </button>
                        <button
                          onClick={() =>
                            M({
                              type: "copy",
                              title: tr("复制当前方案"),
                              value: p.name + tr(" 副本"),
                            })
                          }
                        >
                          <Copy />
                          {tr("复制")}
                        </button>
                        <button
                          className="profileExport"
                          onClick={() => setTransfer("export")}
                        >
                          <Package />
                          {t("导出排序或整合包", "Export order / pack")}
                        </button>
                        <button onClick={() => exportData()}>
                          <Download />
                          {tr("导出方案")}
                        </button>
                        <button onClick={() => exportData(true)}>
                          {tr("导出启动配置")}
                        </button>
                        <button
                          disabled={s.profiles.length < 2}
                          className="icon push"
                          title={tr("删除当前方案")}
                          onClick={() =>
                            M({ type: "delete", title: tr("删除当前方案？") })
                          }
                        >
                          <Trash2 />
                        </button>
                      </div>
                      <WorkshopLinks
                        profile={p}
                        d={d}
                        notify={notify}
                        retry={busy ? undefined : reload}
                      />
                      {missing.length > 0 && (
                        <div className="warning">
                          {ids.length
                            ? tr("以下内容未匹配，启动已暂停。")
                            : t(
                                "未启用模组，新战役将忽略未匹配项。",
                                "No mods enabled. New campaigns will ignore unmatched entries.",
                              )}{" "}
                          <button
                            onClick={() =>
                              M({
                                type: "clear",
                                title: tr("移除未匹配的条目？"),
                              })
                            }
                          >
                            {tr("从方案移除")}
                          </button>
                        </div>
                      )}
                    </>
                  )}
                </div>
              ))}
              <h2>{tr("官方管理器方案")}</h2>
              {!d.official.length && (
                <p>
                  {tr("没有找到已保存的官方方案，可导入已有的 JSON 文件。")}
                </p>
              )}
              {d.official.map((v, i) => (
                <div key={i} className="panel flex">
                  {v.name} · {v.mods.length} {tr("项")}
                  <button className="push" onClick={() => importFile(v)}>
                    {tr("导入副本")}
                  </button>
                </div>
              ))}
            </section>
          )}
          {home && (
            <Launcher
              baseline={baseline}
              retry={() => guard.go(reload)}
              guard={guard}
              last={journal.history.find(
                (x) => x.index === slot?.index && x.estate === slot?.estate,
              )}
              diagnose={diagnose}
              visit={visit}
              checking={checking}
              link={link}
              setLink={setLink}
              choosePlan={(p) => {
                setOnce(s.profiles.includes(p) ? p.name : "");
                setLink(false);
              }}
              saveEdits={(x, edits) =>
                run("edit_save", x, undefined, [], undefined, edits)
              }
              draft={draft}
              once={slot?.empty ? undefined : once}
              saveRules={async (rules) => {
                if (!slot) return;
                if (slot.empty) {
                  setDrafts((prev) => ({ ...prev, [s.slot]: rules ?? null }));
                  if (!rules) notify(tr("已恢复游戏默认开局"));
                } else if (rules)
                  await run("options", slot, undefined, [], rules);
              }}
              data={d}
              map={map}
              settings={s}
              slot={slot}
              busy={busy}
              select={(id) => {
                if (id !== s.slot) guard.go(() => changeSlot(id));
              }}
              bind={bind}
              edit={(name) => guard.go(() => editProfile(name))}
              extract={(p, bind) => guard.go(() => add(p, bind))}
              start={askStart}
              alias={(name) =>
                M({ type: "alias", title: tr("设置存档别名"), value: name })
              }
              backup={(x) => run("backup", x)}
              remove={(x) =>
                M({
                  type: "remove_campaign",
                  title: x.recovery
                    ? tr("备份并清空异常槽位？")
                    : tr("删除这个战役？"),
                  slot: x,
                })
              }
              restore={(x, key) =>
                M({
                  type: "restore",
                  title: tr("恢复到选定备份？"),
                  slot: x,
                  key,
                })
              }
            />
          )}
          {page === "冲突检查" && (
            <ImpactPanel
              key={inspectId.join("|")}
              focus={inspectId}
              smart={() => sort({})}
              data={impact}
              ids={ids}
              name={option}
              mods={map}
              visit={visit}
              enable={(id) => enable([id], true)}
              apply={(ids, remember) => {
                const before = remember?.others.reduce(
                  (list, id) => withRule(list, [remember.id, id]),
                  current.before ?? [],
                );
                edit({ ids, ...(before ? { before } : {}) });
                notify(tr("已调整优先级，可撤销"));
              }}
              undo={undo}
              back={!!back.current.length}
              future={!!future.current.length}
            />
          )}
          {page === "设置" && (
            <section className="page">
              <h2>{tr("界面偏好")}</h2>
              <div className="panel preferences flex">
                {tr("列表密度")}
                <Dropdown
                  label={tr("列表密度")}
                  value={s.density}
                  onChange={(density) => update({ density })}
                  options={[
                    { value: "normal", label: tr("标准") },
                    { value: "compact", label: tr("紧凑") },
                  ]}
                />
                {tr("强调色")}{" "}
                <Dropdown
                  label={tr("强调色")}
                  value={s.accent}
                  onChange={(accent) => update({ accent })}
                  options={[
                    { value: "gold", label: tr("琥珀金") },
                    { value: "ice", label: tr("冰蓝") },
                  ]}
                />
              </div>
              <SortingSettings
                s={s}
                update={update}
                name={option}
                notify={notify}
              />
              <h2>{tr("自动备份")}</h2>
              <div className="panel">
                <div className="flex">
                  {tr("每个战役保留")}
                  <Dropdown
                    label={tr("每个战役保留")}
                    value={String(s.autoBackups ?? 0)}
                    options={[0, 5, 10, 20, 50].map((n) => ({
                      value: String(n),
                      label: n ? String(n) : tr("不限"),
                    }))}
                    onChange={(v) => update({ autoBackups: Number(v) })}
                  />
                </div>
                <p>
                  {tr(
                    "生成新自动备份后清理超额副本。手动、保护和旧版备份不受影响。",
                  )}
                </p>
              </div>
              <h2>{tr("游戏环境")}</h2>
              <Environment data={d} retry={reload} busy={busy} />
              <div className="panel">
                <h4>{tr("管理器数据 · 方案、备份和导出")}</h4>
                {d.upgradeBackup && (
                  <p>
                    {t("升级前配置已备份", "Pre-upgrade settings backup")} ·{" "}
                    {d.upgradeBackup}
                  </p>
                )}
                <div className="flex">
                  <p>{d.home}</p>
                  <button
                    className="push"
                    onClick={() =>
                      invoke("reveal", { id: "@home", workshop: false }).catch(
                        fail,
                      )
                    }
                  >
                    <FolderOpen />
                    {tr("打开")}
                  </button>
                </div>
              </div>
              <h2>{tr("扫描记录")}</h2>
              <div className="panel">
                {d.items.filter((x) => x.steam).length} {tr("个工坊模组 ·")}{" "}
                {d.items.filter((x) => !x.steam).length} {tr("个本地模组")}
                {d.notes.map((t) => (
                  <p className="warning" key={t}>
                    {diagnostic(t)}
                  </p>
                ))}
              </div>
              <h2>{tr("快捷操作")}</h2>
              <p>
                {tr(
                  "Ctrl + A 全选筛选结果　·　Shift 连选　·　Ctrl + Z 撤销　·　Ctrl + Y 重做",
                )}
                <br />
                {tr(
                  "Alt + ↑ / ↓ 移动当前模组　·　点击序号定位　·　拖动左侧手柄排序",
                )}
              </p>
            </section>
          )}
          {!home && !standalone && (
            <footer className="flex">
              <button
                className="slotButton"
                title={tr("切换战役")}
                onClick={() => changePage("战役大厅")}
              >
                {slot ? (
                  <>
                    <Source slot={slot} />
                    <strong>{campaignName(slot, s, d.account)}</strong>
                  </>
                ) : (
                  tr("选择战役")
                )}{" "}
                <ChevronRight />
              </button>
              <span className="muted">
                {tr("已启用")} <b>{ids.length}</b> {tr("项")}
              </span>
              <button
                className="flat"
                onClick={() => P(missing.length ? "预设方案" : "冲突检查")}
              >
                {missing.length ||
                impact.count !== 0 ||
                impact.report?.skipped ? (
                  <>
                    <AlertTriangle className="yellow" />
                    {missing.length
                      ? missing.length + tr(" 项缺失")
                      : impact.count
                        ? impact.count + tr(" 项提示")
                        : tr("冲突检查")}
                  </>
                ) : (
                  <>
                    <CheckCircle2 />
                    {tr("检查通过")}
                  </>
                )}
              </button>
              <button
                disabled={busy || !slot}
                className="primary push launch"
                onClick={() => {
                  setLink(false);
                  setOnce(slot?.empty ? undefined : current.name);
                  changePage("战役大厅");
                }}
              >
                <Castle />
                {tr("前往大厅确认")}
              </button>
            </footer>
          )}
        </div>
      </DestinationContext.Provider>
      {atlas && (
        <CodexSearch
          data={d}
          close={() => showAtlas(false)}
          open={(dest) => {
            showAtlas(false);
            guard.go(() => {
              nextJump((index) => index + 1);
              jumpTo(dest);
              P(dest.page);
            });
          }}
        />
      )}
      {menu && page === "模组库" && (
        <ModMenu
          target={menu}
          locked={current.locked ?? []}
          lock={(id) => edit({ locked: toggle(current.locked ?? [], id) })}
          sort={(id) => sort({ focus: id })}
          close={closeMenu}
          favorites={s.fav}
          active={active}
          groups={groups}
          enable={batch}
          addToGroup={addToGroup}
          move={moveSelection}
          reveal={requestReveal}
          favorite={(keys, add) => {
            update({ fav: setFavorites(s.fav, keys, add) });
            if (!add && tab === "收藏") Sel([]);
          }}
        />
      )}
      {smart && (
        <SmartSort
          p={current}
          s={s}
          map={map}
          report={impact.report}
          error={impact.error}
          focus={smart.focus}
          close={() => sort(undefined)}
          apply={commitTransfer}
          review={(pair) => {
            sort(undefined);
            inspect(pair);
            P("冲突检查");
          }}
        />
      )}
      {transfer && (
        <Transfer
          mode={transfer}
          d={d}
          p={current}
          close={() => setTransfer(undefined)}
          save={commitTransfer}
          notify={notify}
          scan={async () => {
            await saveQueue.current;
            const fresh = await invoke<Scan>("scan");
            refreshMedia();
            D(fresh);
            setScanError("");
            Sel([]);
            return fresh;
          }}
        />
      )}
      {dialog}
      {checking && (
        <div className="checking" role="status">
          <RefreshCw className="spin" />
          {tr("正在核对模组、订阅与开局文件…")}
        </div>
      )}
      {modal && (
        <Dialog title={modal.title} close={() => M(undefined)}>
          {modal.type === "group" && (
            <p>
              {tr("将")} {modal.ids!.length}{" "}
              {tr("个模组加入新分组，已分组的模组会从原组移出。")}
            </p>
          )}
          {modal.type === "reveal" && (
            <p>
              {tr("将一次打开")} {modal.ids!.length} {tr("个")}
              {modal.workshop ? tr("创意工坊页面") : tr("模组目录")}
              {tr("，是否继续？")}
            </p>
          )}
          {modal.type === "move" && (
            <p>
              {modal.library
                ? tr("按完整列表的位置移动 ") +
                  modal.ids!.length +
                  tr(" 项，保留启用状态。")
                : ""}
              {tr("请输入 1 到")} {moveLimit} {tr("之间的")}
              {modal.library ? tr("起始位置") : tr("优先级")}
              {tr("。")}
            </p>
          )}
          {modal.type === "alias" && (
            <p>
              {tr("仅保存在启动器中，不改动游戏内的庄园名。清空可恢复原名。")}
            </p>
          )}
          {["new", "copy", "rename", "group", "move", "alias"].includes(
            modal.type,
          ) && (
            <input
              autoFocus
              maxLength={modal.type === "alias" ? 28 : 60}
              placeholder={
                modal.type === "move"
                  ? modal.library
                    ? tr("起始位置")
                    : tr("优先级")
                  : modal.type === "alias"
                    ? tr("输入别名")
                    : tr("输入名称")
              }
              value={modal.value ?? ""}
              onChange={(e) => M({ ...modal, value: e.target.value })}
              onKeyDown={(e) => {
                if (e.key === "Enter" && !e.nativeEvent.isComposing) submit();
              }}
            />
          )}
          {duplicateGroup && (
            <p className="warning">{tr("分组名已存在，请换一个名称。")}</p>
          )}
          {modal.type === "launch" && modal.slot && (
            <>
              <p>
                {slotName(modal.slot, s, d.account)}
                <br />
                {tr("方案「")}
                {modal.value}
                {tr("」")} · {modal.ids?.length}
                {tr(" 个模组")}
                {modal.slot.rules && (
                  <>
                    {" "}
                    · {modal.slot.rules.dlc.length}
                    {tr(" 项 DLC")}
                  </>
                )}
                {!!modal.issueCount && (
                  <>
                    <br />
                    {tr("冲突检查")} · {modal.issueCount}{" "}
                    {language() === "en" && modal.issueCount === 1
                      ? "alert"
                      : tr("条提示")}
                  </>
                )}
              </p>
              {modal.slot.empty ? (
                <p>
                  {modal.rules
                    ? openingSummary(modal.rules)
                    : tr("使用游戏默认庄园、极暗难度和默认 DLC。")}
                  {modal.rules?.skipRoad && tr(" 将直接进入城镇。")}
                </p>
              ) : modal.unchanged ? (
                <p>{tr("将备份当前战役，并沿用存档中的模组顺序。")}</p>
              ) : (
                <div className="warning">
                  {tr(
                    "将备份原档并让游戏应用新列表。移除职业或物品可能影响已有进度。",
                  )}
                  <br />
                  {modal.removed ? (
                    <>
                      {modal.removed} {tr("项原有模组将停用")}
                    </>
                  ) : (
                    tr("保留原有模组，加载顺序或内容将更改。")
                  )}
                </div>
              )}
              {modal.issues?.some((i) => i.kind === "template_fallback") && (
                <p className="warning">
                  {tr(
                    "自定义开局无法生成。继续启动将由游戏自行创建战役，仍使用所选模组方案。自定义庄园名、难度、DLC、游戏规则和跳过老路设置需在游戏内确认。",
                  )}
                </p>
              )}
              {modal.issues?.some((i) => i.kind === "missing") && (
                <p className="warning">
                  {tr(
                    "继续启动时，无法匹配的本地模组将从本次加载清单中省略，游戏也可能跳过未安装的工坊模组。",
                  )}
                </p>
              )}
              {once && !modal.slot.empty && (
                <div className="scopeBox">
                  <label>
                    <input
                      type="radio"
                      checked={!link}
                      onChange={() => setLink(false)}
                    />
                    {tr("仅本次使用")}
                  </label>
                  <label>
                    <input
                      type="radio"
                      checked={link}
                      onChange={() => setLink(true)}
                    />
                    {s.profiles.includes(once)
                      ? tr("启动时关联此方案")
                      : tr("启动时解除关联")}
                  </label>
                  <small>
                    {tr("仅本次使用会保留原关联，游戏仍可能保存新的模组列表。")}
                  </small>
                </div>
              )}
              <Checks
                visit={visit}
                issues={modal.issues ?? []}
                map={map}
                repair={(id, value) =>
                  M({
                    type: "repairFolder",
                    title: tr("更改本地模组目录名？"),
                    id,
                    value,
                  })
                }
                promote={(id) =>
                  M({
                    type: "promote",
                    title: tr("移动本地模组？"),
                    id,
                    value: map.get(id)?.path,
                  })
                }
              />
            </>
          )}
          {modal.type === "repairFolder" && (
            <p>
              {tr(
                "仅重命名本地目录，并同步更新启动器中的方案、收藏和依赖。模组文件、标题和存档保持不变。",
              )}
              <br />
              {map.get(modal.id!)?.folder} → {modal.value}
            </p>
          )}
          {modal.type === "promote" && (
            <p>
              {tr(
                "将下方目录移至游戏 mods 顶层，不覆盖已有目录。移动后重新扫描。",
              )}
              <br />
              {modal.value}
            </p>
          )}
          {modal.type === "remove_campaign" && modal.slot && (
            <>
              <p className="deleteTarget">
                {slotName(modal.slot, s, d.account)}
              </p>
              <p>
                {tr("庄园名「")}
                {modal.slot.estate}
                {tr("」")} · {modal.slot.mods.length} {tr("个模组")}{" "}
                {modal.slot.date && " · " + modal.slot.date}
              </p>
              <p className="warning">
                {tr(
                  "将先备份完整战役，再清空这个 Steam 槽位。可在该槽的「备份恢复」中恢复。别名与方案关联会解除，模组和方案都会保留。",
                )}
              </p>
              <p>
                {tr(
                  "请退出游戏并等待 Steam 同步结束。云同步可能恢复旧档或同步删除。",
                )}
              </p>
            </>
          )}
          {modal.type === "restore" && (
            <p>
              {slotName(modal.slot!, s, d.account)} {tr("将回退至")}{" "}
              {new Date(modal.key!).toLocaleString(language())}{" "}
              {tr(
                "的完整备份。Steam 云同步可能覆盖本地恢复，请确认游戏已退出且同步已结束。",
              )}
            </p>
          )}
          {modal.type === "delete" && (
            <p>
              {tr("将移除方案「")}
              {s.active}
              {tr("」及其关联，不影响游戏文件。")}
            </p>
          )}
          {["export", "launchError"].includes(modal.type) && (
            <p>{modal.value}</p>
          )}
          <div className="dialogFoot flex">
            {!["export", "launchError", "result"].includes(modal.type) && (
              <button onClick={() => M(undefined)}>{tr("取消")}</button>
            )}
            <button
              className={
                modal.type === "remove_campaign" ? "confirmRemoval" : "primary"
              }
              onClick={submit}
              disabled={
                (modal.type === "launch" && (!home || busy)) ||
                (modal.type === "move" && !validPosition) ||
                (modal.type === "group" &&
                  (!modal.value?.trim() || duplicateGroup))
              }
            >
              {modal.type === "launch"
                ? tr(modal.issues?.length ? "仍然启动" : "确认启动")
                : modal.type === "remove_campaign"
                  ? modal.slot?.recovery
                    ? tr("备份并清空")
                    : tr("备份并删除")
                  : modal.type === "restore"
                    ? tr("确认恢复")
                    : tr("确定")}
            </button>
          </div>
        </Dialog>
      )}
      {(msg || (startMsg && !dismissed)) && (
        <div className="toast" role="status">
          {msg || startMsg}
          {!msg && report && (
            <button onClick={() => diagnose()}>{tr("查看详情")}</button>
          )}
          <button
            className="icon"
            onClick={() => {
              Msg("");
              if (!msg) dismiss(true);
            }}
          >
            <X />
          </button>
        </div>
      )}
    </div>
  );
}

document.addEventListener(
  "contextmenu",
  (event) => event.preventDefault(),
  true,
);
createRoot(document.getElementById("root")!).render(<Root />);
