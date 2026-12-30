import { tr, language } from "./i18n";
import { Dropdown } from "./Dropdown";
import React from "react";
import { LockKeyhole, Check } from "lucide-react";
import {
  type Rules,
  advanced,
  court,
  general,
  isHard,
  modes,
  setMode,
  setOption,
} from "./rules";
import "./rules.css";

function Switch({
  label,
  on,
  locked,
  change,
}: {
  label: string;
  on: boolean;
  locked?: boolean;
  change: () => void;
}) {
  return (
    <button
      className="ruleControl"
      aria-label={label}
      role="switch"
      aria-checked={on}
      onClick={change}
      disabled={locked}
    >
      {label}
      {locked && <LockKeyhole />}
      <i />
    </button>
  );
}
type PanelProps = { r: Rules; set: (r: Rules) => void };
export function Opening({
  r,
  set,
  installed,
}: { installed: string[] } & PanelProps) {
  const hasCourt = installed.includes(court);
  return (
    <div className="opening">
      <div className="openingRow">
        <label className="estateField">
          <span>{tr("庄园名称")}</span>
          <input
            value={r.estate}
            maxLength={24}
            placeholder={tr("请输入庄园名")}
            aria-invalid={!r.estate.trim()}
            onChange={(e) => set({ ...r, estate: e.target.value })}
          />
        </label>
      </div>
      <div className="ruleGrid openingSwitches">
        <Switch
          label={tr("跳过老路")}
          on={r.skipRoad}
          change={() => set({ ...r, skipRoad: !r.skipRoad })}
        />
        <Switch
          label={tr("开局解锁全部设施")}
          on={r.unlockBuildings}
          change={() => set({ ...r, unlockBuildings: !r.unlockBuildings })}
        />
      </div>
      <div className="modeChoices">
        <span>{tr("战役难度")}</span>
        {Object.entries(modes).map(([id, name]) => (
          <button
            key={id}
            disabled={id === "bloodmoon" && !hasCourt}
            title={
              id === "bloodmoon" && !hasCourt
                ? tr("需要安装猩红庭院")
                : undefined
            }
            aria-pressed={r.mode === id}
            onClick={() => {
              if (id !== r.mode) set(setMode(r, id));
            }}
          >
            {tr(name)}
            {id === r.mode && <Check />}
          </button>
        ))}
      </div>
      <small>
        {!r.estate.trim()
          ? tr("请填写庄园名称。")
          : r.skipRoad || r.unlockBuildings
            ? (r.skipRoad
                ? tr("直接进镇，领取老路固定金币和经验。")
                : tr("正常走老路。")) +
              (r.unlockBuildings
                ? tr("首次进镇开放全部设施。")
                : tr("设施按战役进度开放。"))
            : isHard(r.mode)
              ? tr("高级规则已锁定。血月启用猩红庭院，狱火关闭庭院。")
              : tr("切换难度会重置高级规则。血月需要猩红庭院。")}
      </small>
    </div>
  );
}
export function GameRules({ r, set }: PanelProps) {
  const hard = isHard(r.mode);
  const locked = hard || !!r.options.dd_mode;
  const options = (dict: Record<string, string>, lock = false) =>
    Object.entries(dict).map(([id, label]) => (
      <Switch
        key={id}
        label={tr(label)}
        on={!!r.options[id]}
        locked={lock}
        change={() => set(setOption(r, id, !r.options[id]))}
      />
    ));
  return (
    <div className="rulesEditor">
      <div className="rulesHeading flex">
        <strong>{tr("通用选项")}</strong>
        <small>
          {tr(modes[r.mode])}
          {tr("难度")}
        </small>
      </div>
      <div className="ruleGrid">{options(general)}</div>
      <h3>{tr("高级规则")}</h3>
      <div className="ruleMaster">
        <Switch
          label={tr("极暗地牢默认")}
          on={!!r.options.dd_mode}
          locked={hard}
          change={() => set(setOption(r, "dd_mode", !r.options.dd_mode))}
        />
        <small>
          {hard
            ? tr(modes[r.mode]) + tr("难度锁定以下规则。")
            : locked
              ? tr("关闭默认设置后可单独调整下列规则。")
              : tr("恢复默认会重置以下选项。")}
        </small>
      </div>
      <h3>{tr("战斗规则")}</h3>
      <div className="ruleGrid">{options(advanced, locked)}</div>
      <h3>{tr("城镇规则")}</h3>
      <div className="ruleGrid">
        <label>
          {tr("城镇事件")}
          <Dropdown
            label={tr("城镇事件")}
            disabled={locked}
            value={String(r.options.town_events)}
            onChange={(v) => set(setOption(r, "town_events", v))}
            options={[
              { value: "off", label: language() === "en" ? "Off" : "关闭" },
              { value: "normal", label: tr("正常") },
              { value: "plentiful", label: tr("频繁") },
            ]}
          />
        </label>
        <label>
          {tr("余生不回")}
          <Dropdown
            label={tr("余生不回")}
            disabled={locked}
            value={String(r.options.never_again)}
            onChange={(v) => set(setOption(r, "never_again", v))}
            options={[
              { value: "strict", label: tr("严格") },
              { value: "permissive", label: tr("宽松") },
            ]}
          />
        </label>
      </div>
    </div>
  );
}
