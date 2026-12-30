import { tr } from "./i18n";
import React from "react";
import { Check, LockKeyhole, Package, Plus } from "lucide-react";
import type { Scan } from "./model";
import { court, isHard, modes, contentNames, type Rules } from "./rules";

type Props = {
  data: Scan;
  fresh: boolean;
  rules?: Rules | null;
  busy: boolean;
  additions: string[];
  toggle: (id: string) => void;
  all: (yes: boolean) => void;
};

export function DlcPanel({
  data,
  fresh,
  rules,
  busy,
  additions,
  toggle,
  all,
}: Props) {
  const enabled = rules?.dlc || [];
  const ids = [...new Set([...(data.installedDlc || []), ...enabled])];
  const unavailable = !fresh && (!rules || !modes[rules.mode]);
  const count = enabled.length + additions.length;
  const note = unavailable
    ? tr("无法安全读取此战役的 DLC")
    : !ids.length
      ? tr("未检测到已安装内容")
      : fresh
        ? !rules
          ? tr("游戏默认 · 点选后仅启用所选内容")
          : tr("仅启用勾选项 · 授权由游戏检查")
        : additions.length
          ? tr("勾选项将在保存后启用")
          : count === ids.length
            ? tr("已全部启用")
            : tr("已启用的内容不可关闭");
  return (
    <div className="dlcPanel">
      <div className="dlcHeading flex">
        <strong>DLC</strong>
        {rules && !unavailable && (
          <span>
            {count} / {ids.length}
          </span>
        )}
        <small>{note}</small>
      </div>
      {!unavailable && !!ids.length && (
        <div className="dlcActions flex">
          <button disabled={busy} onClick={() => all(true)}>
            {tr("全选可用项")}
          </button>
          <button disabled={busy} onClick={() => all(false)}>
            {fresh ? tr("取消全选") : tr("取消追加")}
          </button>
        </div>
      )}
      {!unavailable && !!ids.length && (
        <div className="dlcGrid">
          {ids.map((id) => {
            const name = tr(contentNames[id] || id);
            const icon = data.dlcIcons?.[id];
            const saved = !fresh && enabled.includes(id);
            const hard = id === court && rules && isHard(rules.mode);
            const locked = !!hard || saved;
            const active = enabled.includes(id) || additions.includes(id);
            const reason = hard
              ? rules.mode === "bloodmoon"
                ? tr("血月必须启用猩红庭院")
                : tr("狱火不能启用猩红庭院")
              : saved
                ? tr("本战役已启用，无法关闭")
                : active
                  ? tr("点击取消选择")
                  : tr("点击选择");
            return (
              <button
                className="dlcItem"
                key={id}
                aria-label={name}
                title={name + " · " + reason}
                aria-pressed={active}
                disabled={busy || locked}
                onClick={() => toggle(id)}
              >
                {icon ? (
                  <img src={icon} alt="" draggable={false} />
                ) : (
                  <Package className="noIcon" />
                )}
                <span>{name}</span>
                {locked ? <LockKeyhole /> : active ? <Check /> : <Plus />}
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
