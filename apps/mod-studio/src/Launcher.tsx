import { tr, diagnostic, language } from "./i18n";
import { Dropdown } from "./Dropdown";
import React, { useState, useEffect, useRef } from "react";
import {
  Archive,
  Castle,
  Check,
  ChevronRight,
  Clock3,
  Cloud,
  Flame,
  Trash2,
  History,
  MapPin,
  Pencil,
  Play,
  Plus,
  ShieldCheck,
  RotateCcw,
  Swords,
  TriangleAlert,
} from "lucide-react";
import {
  campaigns,
  toggle,
  campaignName,
  steamHint,
  slotId,
  compareMods,
  launchProfile,
  fromSave,
  type Settings,
  type Slot,
  type Profile,
  type Scan,
  type Mod,
} from "./model";
import { Picture, Dialog } from "./ui";
import { DlcPanel } from "./DlcPanel";
import { SaveEditor, type SavePatch } from "./SaveEditor";
import { GameRules, Opening } from "./CampaignSettings";
import {
  modes,
  newRules,
  openingSummary,
  type Rules,
  contentNames,
} from "./rules";

const number = (n: number) => String(n + 1).padStart(2, "0");
const place = (x: Slot) => {
  if (x.inRaid === false) return tr("城镇");
  if (!x.inRaid || !x.dungeon) return x.inRaid ? tr("探索中") : "";
  const names: Record<string, string> = {
    tutorial: tr("旧路"),
    ruins: tr("遗迹"),
    warrens: tr("兽窟"),
    weald: tr("荒野"),
    cove: tr("海湾"),
    courtyard: tr("庭院"),
    farmstead: tr("农庄"),
    darkestdungeon: tr("极暗地牢"),
  };
  return (names[x.dungeon] || x.dungeon) + tr(" · 探索中");
};
function duration(t: number) {
  const h = Math.floor(t / 3600),
    min = Math.floor((t % 3600) / 60);
  return h
    ? h + tr(" 小时 ") + min + tr(" 分钟")
    : min
      ? min + tr(" 分钟")
      : t + tr(" 秒");
}
const difficulty = (x: Slot) => {
  return x.mode ? tr(modes[x.mode] || x.mode) : "";
};
export function Source({ slot: x }: { slot: Slot }) {
  return (
    <span className="origin">
      <Cloud /> Steam · {number(x.index)}
    </span>
  );
}

type Props = {
  saveEdits: (slot: Slot, patch: SavePatch) => Promise<void>;
  draft?: Rules;
  saveRules: (rules?: Rules) => Promise<void>;
  data: Scan;
  settings: Settings;
  slot?: Slot;
  map: Map<string, Mod>;
  busy: boolean;
  select: (id: string) => void;
  bind: (name: string) => void;
  edit: (name: string) => void;
  extract: (p: Profile, bind: boolean) => void;
  alias: (name: string) => void;
  start: (p: Profile) => void;
  retry: () => void;
  backup: (s: Slot) => void;
  remove: (s: Slot) => void;
  restore: (s: Slot, key: number) => void;
};

export function Launcher(props: Props) {
  const { data, settings, slot, busy, select } = props;
  const key = (s: Slot) => slotId(s, data.account);
  const visible = campaigns(data.slots);
  const vacancies = data.slots.filter((s) => s.steam && s.empty);
  const [picker, open] = useState(false);
  const [query, search] = useState("");
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => {
    list.current
      ?.querySelector("[aria-pressed=true]")
      ?.scrollIntoView({ block: "nearest" });
  }, [settings.slot]);
  useEffect(() => {
    if (slot?.empty) search("");
  }, [slot?.empty]);
  const cards = slot?.empty ? [slot, ...visible] : visible;
  const choose = (s: Slot) => {
    search("");
    select(key(s));
    open(false);
  };
  const matches = cards.filter((x) =>
    [
      campaignName(x, settings, data.account),
      x.estate,
      number(x.index),
      "steam",
      settings.bindings[key(x)],
    ]
      .join(" ")
      .toLowerCase()
      .includes(query.trim().toLowerCase()),
  );
  return (
    <section className="launcher">
      <aside className="campaigns">
        <div className="flex">
          <h2>{tr("我的战役")}</h2>
          <small>{visible.length}</small>
        </div>
        <button
          className="createCampaign"
          disabled={busy || !vacancies.length}
          onClick={() => open(true)}
        >
          <Plus />
          {vacancies.length ? tr("新建战役") : tr("没有可用空槽")}
        </button>
        {cards.length > 4 && (
          <input
            type="search"
            placeholder={tr("搜索庄园、槽号或方案")}
            aria-label={tr("搜索战役")}
            value={query}
            onChange={(e) => search(e.target.value)}
          />
        )}
        <div className="campaignList" ref={list}>
          {matches.map((x, i) => (
            <button
              className="campaignCard"
              key={key(x)}
              disabled={busy}
              onKeyDown={(e) => {
                if (e.key !== "ArrowUp" && e.key !== "ArrowDown") return;
                e.preventDefault();
                const next = matches[i + (e.key === "ArrowDown" ? 1 : -1)];
                if (!next) return;
                select(key(next));
                list.current
                  ?.querySelectorAll("button")
                  [matches.indexOf(next)]?.focus();
              }}
              aria-pressed={slot === x}
              onClick={() => choose(x)}
            >
              <span className="flex">
                <Source slot={x} />
                {x === visible[0] && !x.error && (
                  <small className="latest">{tr("最近游玩")}</small>
                )}
                {slot === x && <Check className="push" />}
              </span>
              <strong>{campaignName(x, settings, data.account)}</strong>
              <span className="cardMeta">
                {x.empty
                  ? tr("尚未创建")
                  : x.error
                    ? tr("无法读取，请检查存档")
                    : [difficulty(x), place(x), x.mods.length + tr(" 个模组")]
                        .filter(Boolean)
                        .join("  ·  ")}
              </span>
              {x.date && (
                <span className="cardDate">
                  <Clock3 />
                  {x.date.slice(0, 16)}
                </span>
              )}
            </button>
          ))}
          {!matches.length && (
            <p>{query ? tr("没有匹配的战役") : tr("没有可用战役")}</p>
          )}
        </div>
      </aside>
      {slot ? (
        <Campaign {...props} slot={slot} key={key(slot) + ":" + slot.token} />
      ) : (
        <div className="noCampaign">
          <Castle size={42} />
          <h2>{steamHint(data).label}</h2>
          <p>{steamHint(data).tip}</p>
          <button disabled={busy} onClick={props.retry}>
            {tr("重新检测")}
          </button>
        </div>
      )}
      {picker && (
        <Dialog title={tr("选择新战役的存档槽")} close={() => open(false)}>
          <div className="vacancyPicker">
            <div className="slotGrid">
              {vacancies.map((x) => (
                <button
                  key={key(x)}
                  onClick={() => choose(x)}
                  aria-label={tr("Steam 空槽 ") + (x.index + 1)}
                >
                  <Cloud /> {number(x.index)}
                  {!!x.backups.length && <History size={12} />}
                </button>
              ))}
            </div>
            <p>
              {tr("仅显示 Steam 空槽。带历史图标的槽位可从「备份记录」恢复。")}
            </p>
          </div>
        </Dialog>
      )}
    </section>
  );
}

function Campaign({
  saveEdits,
  draft,
  saveRules,
  data,
  settings,
  slot: x,
  busy,
  map,
  bind,
  edit,
  extract,
  start,
  alias,
  backup,
  remove,
  restore,
}: Props & { slot: Slot }) {
  const [tab, show] = useState("启动设置");
  const [additions, stage] = useState<string[]>([]);
  const [confirm, ask] = useState(false);
  const [error, fail] = useState("");
  const [edited, editRules] = useState<Rules>();
  const pending = additions.length > 0 || !!edited;
  const rules = x.empty ? draft : (edited ?? x.rules);
  const working = rules ?? newRules();
  const changeRules = (next: Rules) => {
    if (x.empty) saveRules(next);
    else
      editRules(
        JSON.stringify(next.options) === JSON.stringify(x.rules?.options)
          ? undefined
          : next,
      );
  };
  const toggleDlc = (key: string) => {
    if (!x.empty) {
      stage(toggle(additions, key));
      return;
    }
    const current = draft ?? newRules();
    saveRules({ ...current, dlc: toggle(current.dlc, key) });
  };
  const commit = async () => {
    if (!x.rules || busy || !pending) return;
    try {
      await saveRules({ ...working, dlc: [...x.rules.dlc, ...additions] });
      editRules(undefined);
      stage([]);
      ask(false);
    } catch (e) {
      fail(String(e));
    }
  };
  const id = slotId(x, data.account);
  const bound = settings.bindings[id] || "";
  const plan = launchProfile(x, settings, data);
  const saved = fromSave(data.items, x);
  const diff = compareMods(x, plan, map);
  const blocked = !!diff.missing || (!!x.empty && !working.estate.trim());
  const label = campaignName(x, settings, data.account);
  const aliasName = settings.aliases?.[id] || "";
  const details = [
    difficulty(x),
    place(x),
    x.elapsed != null ? duration(x.elapsed) : "",
  ];
  const planName = x.empty ? settings.active : bound;
  const launchLabel = x.empty
    ? tr("开始新战役")
    : diff.unchanged
      ? tr("继续游戏")
      : tr("应用方案并启动");
  const summary = x.empty
    ? draft
      ? openingSummary(draft)
      : tr("游戏默认开局 · 更改后自动暂存到本槽。")
    : diff.unchanged
      ? tr("与存档的模组及顺序一致")
      : diff.reordered
        ? tr("模组相同，加载顺序将改变")
        : tr("新增 ") +
          diff.added +
          tr(" 项 · 停用 ") +
          diff.removed +
          tr(" 项");
  const content = tab === "存档模组" && !x.empty;
  const tabNames = x.empty
    ? ["启动设置", "游戏规则", "备份记录"]
    : ["启动设置", "游戏规则", "存档模组", "存档修改", "备份记录"];
  return (
    <article
      className={
        "campaignView" +
        (x.empty ? " fresh" : tab === "存档修改" ? " editingSave" : "")
      }
    >
      <div className="estateArt">
        {!x.empty && !x.error && (
          <button
            className="removeCampaign"
            disabled={busy}
            onClick={() => remove(x)}
          >
            <Trash2 />
            {tr("删除战役")}
          </button>
        )}
        <div className="estateHeading">
          <Source slot={x} />
          <div className="flex">
            <h2 title={label}>{label}</h2>
            {!x.empty && !x.error && (
              <button
                className="icon"
                title={tr("设置存档别名")}
                onClick={() => alias(aliasName)}
              >
                <Pencil />
              </button>
            )}
          </div>
          {aliasName && !x.empty && (
            <small>
              {tr("庄园名 ·")} {x.estate}
            </small>
          )}
          {!x.empty && !x.error && (
            <div className="estateStats">
              {details.map(
                (t, i) =>
                  t && (
                    <span key={i}>
                      {i === 0 ? <Swords /> : i === 1 ? <MapPin /> : <Clock3 />}
                      {t}
                    </span>
                  ),
              )}
            </div>
          )}
          {x.date && (
            <small>
              {tr("上次保存")}　{x.date}
            </small>
          )}
          {x.empty && <small>{tr("空槽 · 选择一套方案，开启新的旅程")}</small>}
        </div>
      </div>
      {x.error ? (
        <div className="campaignContent">
          <p className="warning">
            {tr("无法安全读取该槽位，已禁用启动和恢复。")}
            {diagnostic(x.error ?? "")}
          </p>
        </div>
      ) : (
        <>
          <div className="campaignTabs">
            {tabNames.map((t) => (
              <button
                key={t}
                aria-pressed={t === tab}
                disabled={busy}
                onClick={() => show(t)}
              >
                {tr(t)}
                {(t === "存档模组" || t === "备份记录") && (
                  <small>
                    {t === "存档模组" ? x.mods.length : x.backups.length}
                  </small>
                )}
              </button>
            ))}
            {x.empty && draft && (
              <button
                className="resetOpening"
                title={tr("重置本槽的庄园名、难度、老路、设施、规则与 DLC")}
                disabled={busy}
                onClick={() => saveRules()}
              >
                <RotateCcw />
                {tr("使用游戏默认")}
              </button>
            )}
          </div>
          {confirm && (
            <Dialog
              title={
                additions.length
                  ? tr("确认永久添加 DLC？")
                  : tr("保存游戏规则？")
              }
              close={() => {
                if (!busy) ask(false);
              }}
            >
              <p>
                <Source slot={x} />　{label}
              </p>
              {!!additions.length && (
                <p className="warning">
                  {additions
                    .map((k) => tr(contentNames[k] || k))
                    .join(tr("、"))}{" "}
                  {tr("启用后无法单独关闭，回退需恢复整槽备份。")}
                </p>
              )}
              <p>
                {edited && tr("将写入修改后的游戏规则。")}
                {tr("保存前会备份整个战役。请退出游戏并等待云同步完成。")}
              </p>
              {error && <p className="warning">{error}</p>}
              <div className="dialogFoot flex">
                <button disabled={busy} onClick={() => ask(false)}>
                  {tr("取消")}
                </button>
                <button className="primary" disabled={busy} onClick={commit}>
                  {additions.length ? tr("备份并添加") : tr("备份并保存")}
                </button>
              </div>
            </Dialog>
          )}
          {tab === "存档修改" && !pending ? (
            <SaveEditor
              account={data.account}
              slot={x}
              busy={busy}
              save={saveEdits}
            />
          ) : (
            <>
              <div className="campaignContent" key={tab}>
                {tab === "存档修改" && (
                  <p>{tr("请先保存或取消待处理的战役设置，再修改存档。")}</p>
                )}
                {tab === "存档修改" ? null : tab === "游戏规则" ? (
                  !x.empty && (!x.rules || !modes[x.rules.mode]) ? (
                    <p className="warning">
                      {tr("无法安全读取该战役的规则，已禁用编辑。")}
                    </p>
                  ) : (
                    <fieldset className="rulesField" disabled={busy}>
                      <GameRules r={working} set={changeRules} />
                    </fieldset>
                  )
                ) : tab === "备份记录" ? (
                  <>
                    <div className="flex">
                      <h3>{tr("本机备份")}</h3>
                      <button
                        className="push"
                        disabled={busy || x.empty}
                        onClick={() => backup(x)}
                      >
                        <Archive />
                        {tr("立即备份")}
                      </button>
                    </div>
                    {!x.backups.length && (
                      <p>{tr("该槽位暂无备份。启动已有战役前会自动备份。")}</p>
                    )}
                    {x.backups.map((b) => (
                      <div className="archiveRow flex" key={b.key}>
                        <History />
                        <div>
                          {new Date(b.key).toLocaleString(language())}
                          <small>
                            {b.estate}　·　{b.mods.length} {tr("个模组")}
                          </small>
                        </div>
                        <button
                          className="push"
                          disabled={busy || pending}
                          onClick={() => restore(x, b.key)}
                        >
                          {tr("恢复")}
                        </button>
                      </div>
                    ))}
                  </>
                ) : content ? (
                  <>
                    <div className="flex">
                      <h3>{tr("上次加载顺序")}</h3>
                      <button
                        className="push"
                        onClick={() => extract(saved, false)}
                      >
                        {tr("从存档提取方案")}
                      </button>
                    </div>
                    {!x.mods.length && <p>{tr("该存档没有启用模组。")}</p>}
                    {x.mods.map((z, i) => {
                      const mod = data.items.find(
                        (m) =>
                          m.launch.source === z.source &&
                          m.launch.name === z.name,
                      );
                      return (
                        <div className="archiveRow flex" key={i}>
                          <small>{number(i)}</small>
                          {mod && (
                            <div className="thumb">
                              <Picture m={mod} />
                            </div>
                          )}
                          <span>{mod?.title || z.name}</span>
                          <small className="push">
                            {mod
                              ? mod.steam
                                ? tr("工坊")
                                : tr("本地")
                              : tr("未匹配")}
                          </small>
                        </div>
                      );
                    })}
                  </>
                ) : (
                  <>
                    {x.empty && (
                      <fieldset className="rulesField" disabled={busy}>
                        <Opening
                          installed={data.installedDlc || []}
                          r={working}
                          set={changeRules}
                        />
                      </fieldset>
                    )}
                    <label className="planField">
                      <span>{x.empty ? tr("开局方案") : tr("关联方案")}</span>
                      <Dropdown
                        label={x.empty ? tr("开局方案") : tr("关联方案")}
                        value={planName}
                        onChange={bind}
                        options={[
                          ...(x.empty
                            ? []
                            : [
                                {
                                  value: "",
                                  label: tr("沿用存档模组 · 不关联"),
                                },
                              ]),
                          ...settings.profiles.map((p) => ({
                            value: p.name,
                            label: p.name + " · " + p.ids.length + tr(" 项"),
                          })),
                        ]}
                      />
                    </label>
                    <div
                      className={
                        "planStatus flex " +
                        (blocked || (!diff.unchanged && !x.empty)
                          ? "caution"
                          : "")
                      }
                    >
                      {blocked || (!diff.unchanged && !x.empty) ? (
                        <TriangleAlert />
                      ) : (
                        <ShieldCheck />
                      )}
                      {diff.missing
                        ? tr("有 ") +
                          diff.missing +
                          tr(" 项模组未匹配，请补齐或更换方案")
                        : summary}
                    </div>
                    <DlcPanel
                      data={data}
                      fresh={!!x.empty}
                      rules={rules}
                      busy={busy}
                      additions={additions}
                      toggle={toggleDlc}
                    />
                    <div className="loadoutHeading flex">
                      <strong>
                        {tr("本次启用")}　{plan.ids.length} {tr("项")}
                      </strong>
                      <button
                        className="flat push"
                        onClick={() =>
                          planName ? edit(planName) : extract(saved, true)
                        }
                      >
                        {planName ? tr("编辑方案") : tr("提取并编辑")}
                        <ChevronRight />
                      </button>
                    </div>
                    <div className="loadoutArt">
                      {plan.ids.slice(0, 6).map((id) => {
                        const m = map.get(id);
                        return (
                          m && (
                            <div key={id} className="thumb" title={m.title}>
                              <Picture m={m} />
                            </div>
                          )
                        );
                      })}
                      {plan.ids.length > 6 && (
                        <span>+{plan.ids.length - 6}</span>
                      )}
                      {!plan.ids.length && <small>{tr("未启用模组")}</small>}
                    </div>
                  </>
                )}
              </div>
              <div className="launchBar flex">
                {pending ? (
                  <>
                    <span>
                      <Flame />
                      {edited ? tr("规则已修改") : ""}
                      {edited && !!additions.length ? " · " : ""}
                      {additions.length
                        ? tr("待添加 ") + additions.length + tr(" 项 DLC")
                        : ""}{" "}
                      {tr("· 切换战役将取消")}
                    </span>
                    <button
                      className="flat push"
                      disabled={busy}
                      onClick={() => {
                        stage([]);
                        editRules(undefined);
                      }}
                    >
                      {tr("取消更改")}
                    </button>
                    <button
                      className="primary launch"
                      disabled={busy}
                      onClick={() => {
                        fail("");
                        ask(true);
                      }}
                    >
                      {edited ? tr("保存更改") : tr("保存 DLC")}
                    </button>
                  </>
                ) : (
                  <>
                    <span>
                      <Flame />
                      {x.empty
                        ? !working.estate.trim()
                          ? tr("请填写庄园名称")
                          : draft
                            ? tr("本次开局 · ") + tr(modes[working.mode])
                            : tr("空槽 ") + number(x.index)
                        : tr("启动前自动备份")}
                    </span>
                    <button
                      className="primary launch push"
                      disabled={busy || blocked}
                      onClick={() => start(plan)}
                    >
                      <Play fill="currentColor" />
                      {launchLabel}
                    </button>
                  </>
                )}
              </div>
            </>
          )}
        </>
      )}
    </article>
  );
}
