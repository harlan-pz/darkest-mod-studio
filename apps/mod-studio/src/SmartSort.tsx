import React, { useMemo, useState } from "react";
import {
  LockKeyhole,
  ArrowUpDown,
  ChevronUp,
  ChevronDown,
  X,
  Pin,
  ArrowRight,
} from "lucide-react";
import {
  type Profile,
  type Settings,
  type Mod,
  toggle,
  libraryOrder,
} from "./model";
import { type Report, t } from "./impact";
import {
  arrange,
  evidence,
  withRule,
  type Pair,
  community,
  parseRules,
  ruleset,
  workshopOrigin,
} from "./sorting";
import { Dialog } from "./ui";
import { Dropdown } from "./Dropdown";
import { invoke } from "./bridge";
type Props = {
  p: Profile;
  s: Settings;
  map: Map<string, Mod>;
  report?: Report;
  error?: string;
  review: (pair: Pair) => void;
  focus?: string;
  close: () => void;
  apply: (p: Profile, copy: boolean) => void;
};
export function SmartSort({
  p,
  s,
  map,
  report,
  error,
  focus,
  close,
  apply,
  review,
}: Props) {
  const [rules, setRules] = useState<Pair[]>(p.before ?? []),
    [locks, lock] = useState(p.locked ?? []);
  const [left, choose] = useState(focus ?? p.ids[0] ?? ""),
    [right, target] = useState(p.ids.find((x) => x !== left) ?? ""),
    [above, dir] = useState(true);
  const [tab, pick] = useState(focus ? 1 : 0);
  const name = (id: string) =>
    map.get(id)?.title ?? p.sources?.[id]?.title ?? id;
  const suggestions = useMemo(
    () => evidence({ ...p, before: rules }, map, report, s),
    [p, map, report, s, rules],
  );
  const auto = suggestions.filter((x) => x.automatic);
  const result = useMemo(
    () => arrange(p.ids, [...rules, ...auto.map((x) => x.pair)], locks),
    [p.ids, rules, suggestions, locks],
  );
  const changed = result.ids.filter((x, i) => p.ids[i] !== x);
  const conflict = result.cycle || result.blocked;
  const notChosen = suggestions.filter(
    ({ pair: [a, b], automatic }) =>
      !automatic &&
      p.ids.indexOf(a) < p.ids.indexOf(b) !==
        result.ids.indexOf(a) < result.ids.indexOf(b),
  );
  const dirty =
    JSON.stringify([rules, locks]) !==
    JSON.stringify([p.before ?? [], p.locked ?? []]);
  const commit = (copy: boolean) => {
    const next = {
      ...p,
      ids: result.ids,
      locked: locks,
      before: rules,
      name: p.name + (copy ? t(" · 智能排序", " · Sorted") : ""),
    };
    next.libraryOrder = libraryOrder(next, [...map.values()]);
    apply(next, copy);
  };
  const options = p.ids.map((id, i) => ({
    value: id,
    label: i + 1 + " · " + name(id),
  }));
  const move = (a: string, b: string) => setRules(withRule(rules, [a, b]));
  const pair = (a: string, b: string) => (
    <div className="priorityPair">
      <b>{name(a)}</b>
      <ChevronUp size={15} />
      <span>{name(b)}</span>
    </div>
  );
  const diffs = changed.map((id) => ({
    id,
    from: p.ids.indexOf(id) + 1,
    to: result.ids.indexOf(id) + 1,
  }));
  const needs = suggestions.filter((r) => !r.automatic);
  const hints = needs.flatMap((x) => (x.hint ? [x.hint] : []));
  const ready = !!report || !!error;
  return (
    <Dialog title={t("智能排序", "Smart sort")} close={close}>
      <div className="transfer smart">
        <div className="summaryBar">
          <b>{p.name}</b>
          <span>
            {p.ids.length} {t("已启用", "enabled")}　{changed.length}{" "}
            {t("调整", "moves")}　{locks.length} {t("锁定", "locked")}
          </span>
        </div>
        <div className="subTabs">
          {[
            t("排序预览", "Preview"),
            t("我的规则", "My rules") + " " + rules.length,
            t("待选择", "Review") + " " + needs.length,
          ].map((label, i) => (
            <button
              key={i}
              aria-pressed={i === tab}
              className={i === tab ? "chosen" : ""}
              onClick={() => pick(i)}
            >
              {label}
            </button>
          ))}
        </div>
        {conflict && (
          <p className="warning" role="alert">
            {result.cycle
              ? t(
                  "规则成环，请移除冲突的规则",
                  "Circular rules. Remove a conflicting rule",
                )
              : t(
                  "锁定位置无法满足排序，请解锁或调整规则",
                  "Locked position conflicts with rules",
                )}{" "}
            · {result.cycle?.map(name).join(" → ") ?? name(result.blocked!)}
          </p>
        )}
        {!!notChosen.length && (
          <p className="warning">
            {t(
              "连带改变以下覆盖关系，可在「待选择」指定优先项",
              "Other overrides will change. Pick a winner in Review",
            )}{" "}
            · {notChosen.map((x) => x.pair.map(name).join(" / ")).join("、")}
          </p>
        )}
        {error && <p className="warning">{error}</p>}
        {!report && !error && (
          <p>{t("正在分析文件差异…", "Comparing files…")}</p>
        )}
        {!!report?.skipped && (
          <p className="warning">
            {t("部分文件未能分析", "Some files could not be analyzed")} ·{" "}
            {report.skipped}
          </p>
        )}
        <div className="transferScroll">
          {tab === 0 && (
            <>
              {auto.map((x) => (
                <div key={x.pair.join("|")} className="ruleRow">
                  {pair(...x.pair)}
                  <small>{x.why}</small>
                </div>
              ))}
              {rules.map(
                ([a, b]) =>
                  p.ids.includes(a) &&
                  p.ids.includes(b) && (
                    <div key={a + "|" + b} className="ruleRow">
                      {pair(a, b)}
                      <small>
                        {t("我的规则 · 前者优先", "Your rule · first wins")}
                      </small>
                    </div>
                  ),
              )}
              {!changed.length && !conflict && (
                <p className="quiet">
                  {t(
                    "当前顺序满足已确定的规则。其余冲突可在「待选择」中逐项处理。",
                    "Current order satisfies all confirmed rules. Check Review for other conflicts.",
                  )}
                </p>
              )}
              {diffs.map((x) => (
                <div key={x.id} className="transferRow">
                  <span className={x.from > x.to ? "up" : "down"}>
                    {x.from > x.to ? <ChevronUp /> : <ChevronDown />}
                    {x.from}
                    <ArrowRight />
                    {x.to}
                  </span>
                  <b>{name(x.id)}</b>
                </div>
              ))}
            </>
          )}
          {tab === 1 && (
            <>
              <p>
                {t(
                  "锁定会保留本次排序前的启用序号。指定上下关系只影响排序，不会自动启用前置。",
                  "Pins keep current enabled positions during smart sorting. Priority rules never enable mods.",
                )}
              </p>
              {!!options.length && (
                <>
                  <div className="ruleEdit">
                    <Dropdown
                      label={t("模组", "Mod")}
                      value={left}
                      options={options}
                      onChange={(id) => {
                        choose(id);
                        if (id === right) target(left);
                      }}
                    />
                    <button
                      aria-pressed={locks.includes(left)}
                      onClick={() => lock(toggle(locks, left))}
                    >
                      <LockKeyhole />
                      {locks.includes(left)
                        ? t("解锁", "Unpin")
                        : t("锁定", "Pin")}
                    </button>
                    {options.length > 1 && (
                      <>
                        <Dropdown
                          value={right}
                          options={options.filter((o) => o.value !== left)}
                          label={t("参照模组", "Other mod")}
                          onChange={target}
                        />
                        <button onClick={() => dir(!above)}>
                          <ArrowUpDown />
                          {above
                            ? t("排在上方", "Above")
                            : t("排在下方", "Below")}
                        </button>
                        <button
                          className="primary"
                          disabled={!left || !right || left === right}
                          onClick={() =>
                            above ? move(left, right) : move(right, left)
                          }
                        >
                          {t("添加规则", "Add rule")}
                        </button>
                      </>
                    )}
                  </div>
                </>
              )}
              {locks.map((id) => (
                <div className="transferRow" key={id}>
                  <Pin />
                  <b>{name(id)}</b>
                  <button onClick={() => lock(toggle(locks, id))}>
                    {t("解锁", "Unpin")}
                  </button>
                </div>
              ))}
              {rules.map(([a, b], i) => (
                <div className="transferRow" key={i}>
                  {pair(a, b)}
                  <button
                    className="icon"
                    title={t("移除", "Remove")}
                    onClick={() => setRules(rules.filter((_, j) => i !== j))}
                  >
                    <X />
                  </button>
                </div>
              ))}
            </>
          )}
          {tab === 2 && (
            <>
              {!!hints.length && (
                <button
                  className="suggested"
                  onClick={() => {
                    setRules(hints.reduce(withRule, rules));
                    pick(0);
                  }}
                >
                  {t("预览全部推荐调整", "Preview all suggestions")} ·{" "}
                  {hints.length}
                </button>
              )}
              {!needs.length && (
                <p>
                  {t(
                    "没有需要手动选择的同路径差异。",
                    "No other differing file overrides.",
                  )}
                </p>
              )}
              {needs.map(({ pair: [a, b], hint, why }) => (
                <div className="ruleRow" key={a + "|" + b}>
                  <small>{why}</small>
                  <div className="flex wrap">
                    {[a, b].map((x) => (
                      <button
                        key={x}
                        className={hint?.[0] === x ? "suggested" : ""}
                        onClick={() => move(x, x === a ? b : a)}
                      >
                        {t("优先", "Prefer")} · {name(x)}
                      </button>
                    ))}
                    <button
                      onClick={() => {
                        if (
                          !dirty ||
                          window.confirm(
                            t(
                              "离开将放弃尚未应用的规则，继续？",
                              "Discard unapplied rules and inspect?",
                            ),
                          )
                        )
                          review([a, b]);
                      }}
                    >
                      {t("查看冲突", "Inspect")}
                    </button>
                  </div>
                </div>
              ))}
            </>
          )}
        </div>
        <div className="dialogFoot flex">
          <small>{t("仅改变方案，可撤销", "Profile only · undoable")}</small>
          <button className="push" onClick={close}>
            {t("取消", "Cancel")}
          </button>
          <button
            disabled={!ready || !!conflict || !p.ids.length}
            onClick={() => commit(true)}
          >
            {t("另存为新方案", "Save as new")}
          </button>
          <button
            className="primary"
            disabled={!ready || !!conflict || !p.ids.length}
            onClick={() => commit(false)}
          >
            {t("应用排序", "Apply order")}
          </button>
        </div>
      </div>
    </Dialog>
  );
}

export function SortingSettings({
  s,
  update,
  name,
  notify,
}: {
  s: Settings;
  update: (v: Partial<Settings>) => void;
  name: (id: string) => string;
  notify: (v: string) => void;
}) {
  const rules = ruleset(s);
  const current = s.profiles.find((x) => x.name === s.active);
  const shareable: Pair[] =
    current?.before?.flatMap(([a, b]) => {
      const first = workshopOrigin(current, a),
        second = workshopOrigin(current, b);
      return first && second && first !== second
        ? [[first, second] as Pair]
        : [];
    }) ?? [];
  return (
    <>
      <h2>{t("智能排序与模组安装", "Sorting & installation")}</h2>
      <div className="panel transferSettings">
        <label>
          <input
            type="checkbox"
            checked={s.useCommunity !== false}
            onChange={(e) => update({ useCommunity: e.target.checked })}
          />
          {t("预览时应用兼容规则库", "Apply compatibility rules in previews")}
        </label>
        <label>
          <input
            type="checkbox"
            checked={s.useSuggestions !== false}
            onChange={(e) => update({ useSuggestions: e.target.checked })}
          />
          {t("标出可能的局部补丁", "Highlight likely patches")}
        </label>
        <details>
          <summary>
            {t("管理公共兼容规则", "Manage shared rules")} · {rules.length}
          </summary>
          <p>
            {t(
              "每条规则由两个工坊 ID 组成，左侧优先。导入会替换本机规则库，不影响方案里的个人规则。",
              "Left Workshop ID wins. Import replaces this device’s library only. Profile rules take precedence.",
            )}
          </p>
          {rules.map(([a, b], i) => (
            <div className="transferRow" key={i}>
              <b>
                {name(a)} ({a}) ↑ {name(b)} ({b})
              </b>
              <button
                className="icon"
                title={t("删除", "Remove")}
                onClick={() =>
                  update({ communityRules: rules.filter((_, j) => j !== i) })
                }
              >
                <X />
              </button>
            </div>
          ))}
          <div className="flex wrap">
            <label className="fileButton">
              {t("导入规则库", "Import rules")}
              <input
                type="file"
                accept=".json"
                onChange={async (e) => {
                  const f = e.target.files?.[0];
                  e.target.value = "";
                  if (!f) return;
                  try {
                    if (f.size > 1000000)
                      throw Error(t("文件过大", "File too large"));
                    const data = JSON.parse(await f.text());
                    if (data.format !== "dms-rules" || data.version !== 1)
                      throw Error(t("规则库格式错误", "Invalid library"));
                    const list = parseRules(data.rules);
                    if (
                      window.confirm(
                        t(
                          "替换本机兼容规则库？",
                          "Replace local rule library?",
                        ) +
                          " (" +
                          list.length +
                          ")",
                      )
                    )
                      update({ communityRules: list });
                  } catch (e) {
                    notify(String(e));
                  }
                }}
              />
            </label>
            <button
              onClick={() =>
                invoke<string>("export_json", {
                  data: { format: "dms-rules", version: 1, rules },
                })
                  .then(notify)
                  .catch((e) => notify(String(e)))
              }
            >
              {t("导出规则库", "Export rules")}
            </button>
            {shareable.length > 0 && (
              <button
                onClick={() =>
                  update({ communityRules: shareable.reduce(withRule, rules) })
                }
              >
                {t("合并当前方案的工坊规则", "Merge current Workshop rules")} ·{" "}
                {shareable.length}
              </button>
            )}
            <button onClick={() => update({ communityRules: community })}>
              {t("恢复内置规则", "Restore defaults")}
            </button>
          </div>
        </details>
        <div className="flex wrap">
          <button
            onClick={() =>
              invoke("transfer", { action: "backups", request: {} }).catch(
                (e) => notify(String(e)),
              )
            }
          >
            {t("打开模组安装备份", "Open installation backups")}
          </button>
          <small>
            {t(
              "更新前保留原目录。选择备份文件夹可重新安装。",
              "Updates retain the old folder. Select it to reinstall.",
            )}
          </small>
        </div>
      </div>
    </>
  );
}
