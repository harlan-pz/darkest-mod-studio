import React from "react";
import { FolderOpen, LoaderCircle } from "lucide-react";
import { t } from "./impact";

type Totals = {
  count: number;
  bytes: number;
  metadata: number;
};
export type Plan = {
  ticket: number;
  full: boolean;
  regular: Totals;
  optional: Totals;
  examples: string[];
  directory: string;
  free: number;
  duplicates: string[];
  unavailable: string[];
};
export type Progress = {
  phase: string;
  item: string;
  bytes: number;
  total: number;
  count: number;
};
export function sizeText(n: number) {
  const i = n >= 2 ** 30 ? 3 : n >= 2 ** 20 ? 2 : n >= 1024 ? 1 : 0;
  return (
    (n / 1024 ** i).toLocaleString(undefined, { maximumFractionDigits: 2 }) +
    " " +
    ["B", "KiB", "MiB", "GiB"][i]
  );
}
export function checkPlan(plan: Plan, include: boolean) {
  const count = plan.regular.count + (include ? plan.optional.count : 0);
  const bytes = plan.regular.bytes + (include ? plan.optional.bytes : 0);
  const error =
    plan.free === 0
      ? t("磁盘已满，请更换目录。", "Disk full. Choose another folder.")
      : "";
  return { bytes, count, error };
}
export function ProgramList({
  count,
  paths,
  included,
}: {
  count: number;
  paths: string[];
  included: boolean;
}) {
  if (!count) return null;
  return (
    <details className="programList">
      <summary>
        {included
          ? t("包含的程序和脚本", "Included programs and scripts")
          : t("已跳过的程序和脚本", "Skipped programs and scripts")}{" "}
        · {count.toLocaleString()}
      </summary>
      <div>
        {paths.map((name, i) => (
          <small key={i} dir="auto">
            {name}
          </small>
        ))}
        {paths.length < count && (
          <small>
            {t("仅显示前", "Showing first")} {paths.length}
          </small>
        )}
      </div>
    </details>
  );
}
export function PackReview({
  plan,
  include,
  toggle,
  choose,
  back,
  submit,
}: {
  plan: Plan;
  include: boolean;
  toggle: (v: boolean) => void;
  choose: () => void;
  back: () => void;
  submit: () => void;
}) {
  const { bytes, count, error } = checkPlan(plan, include);
  return (
    <>
      <div className="summaryBar">
        <b>
          {plan.full
            ? t("完整离线整合包", "Offline pack")
            : t("轻量整合包", "Light pack")}
        </b>
        <span>
          {count.toLocaleString()} {t("个文件", "files")} · {sizeText(bytes)}
        </span>
      </div>
      <div className="packDestination">
        <div>
          <small>
            {t("导出目录", "Destination")} · {t("可用", "Free")}{" "}
            {sizeText(plan.free)}
          </small>
          <div>{plan.directory}</div>
        </div>
        <button onClick={choose}>
          <FolderOpen />
          {t("更改目录", "Change folder")}
        </button>
      </div>
      {bytes + plan.regular.metadata + (include ? plan.optional.metadata : 0) >
        plan.free &&
        !error && (
          <p className="warning">
            {t(
              "压缩前大小超过可用空间。可以继续，建议选择空间更大的目录。",
              "Uncompressed size exceeds free space. You can continue or choose a larger drive.",
            )}
          </p>
        )}
      {plan.duplicates.length > 0 && (
        <details className="programList">
          <summary>
            {t("同名模组已分别保留", "Same-title mods kept separately")} ·{" "}
            {plan.duplicates.length}
          </summary>
          <div>
            {plan.duplicates.map((name, i) => (
              <small key={i}>{name}</small>
            ))}
          </div>
        </details>
      )}
      {plan.unavailable.length > 0 && (
        <details className="programList">
          <summary>
            {t(
              "缺失项仅保留清单和顺序",
              "Missing files · references and order retained",
            )}{" "}
            · {plan.unavailable.length}
          </summary>
          <div>
            {plan.unavailable.map((name, i) => (
              <small key={i}>{name}</small>
            ))}
          </div>
        </details>
      )}
      {plan.optional.count > 0 && (
        <div className="shareScope packOptional">
          <label>
            <input
              type="checkbox"
              checked={include}
              onChange={(e) => toggle(e.target.checked)}
            />
            {t("包含可执行文件及脚本", "Include executables and scripts")} ·{" "}
            {sizeText(plan.optional.bytes)}
          </label>
          <small className={include ? "warning" : ""}>
            {include
              ? t(
                  "程序和脚本可能修改系统。请核实来源和分发权限，接收方需在安装前确认信任。",
                  "Programs and scripts can change the system. Verify their source and permissions. Recipients must confirm trust before installation.",
                )
              : t(
                  "默认跳过 BAT、EXE、DLL 等文件。Lua 和 DME 内容随模组打包。",
                  "BAT, EXE, DLL and similar files are skipped by default. Lua and DME content stays in the pack.",
                )}
          </small>
          <ProgramList
            count={plan.optional.count}
            paths={plan.examples}
            included={include}
          />
        </div>
      )}
      {error && (
        <p role="alert" className="warning">
          {error}
        </p>
      )}
      <div className="dialogFoot flex">
        <button onClick={back}>{t("返回", "Back")}</button>
        <button disabled={!!error} className="primary" onClick={submit}>
          {t("确认导出", "Export pack")}
        </button>
      </div>
    </>
  );
}
export function TransferWork({
  status,
  elapsed,
  stop,
  stopping,
}: {
  status?: Progress;
  elapsed: number;
  stop: () => void;
  stopping: boolean;
}) {
  const names: Record<string, string> = {
    inspect: t("正在预检模组", "Checking mods"),
    pack: t("正在打包", "Packing"),
    seal: t("正在写入校验清单", "Writing checksums"),
    unpack: t("正在解压并校验", "Extracting and verifying"),
    verify: t("正在核对校验清单", "Checking file hashes"),
    compare: t("正在比对本地模组", "Comparing installed mods"),
    install: t("正在复制并校验", "Copying and verifying"),
    commit: t("正在核对并换入模组", "Verifying and applying changes"),
    refresh: t("正在刷新模组库", "Refreshing library"),
  };
  const total = status?.total ?? 0;
  const percent =
    total && status ? Math.min(100, (100 * status.bytes) / total) : 0;
  return (
    <div className="packWork">
      <div className="summaryBar" role="status">
        <b>
          <LoaderCircle className="spin" />
          {stopping
            ? t("正在取消并清理…", "Cancelling and cleaning up…")
            : names[status?.phase ?? ""] ||
              t(
                "等待选择或准备文件…",
                "Waiting for selection or preparing files…",
              )}
        </b>
        <span>{elapsed}s</span>
      </div>
      {status && status.phase !== "refresh" && (
        <>
          <progress
            aria-label={t("传输进度", "Transfer progress")}
            value={total ? percent : undefined}
            max={100}
          />
          <div className="packNumbers">
            <span>
              {status.count.toLocaleString()} {t("个文件", "files")} ·{" "}
              {sizeText(status.bytes)}
              {total ? " / " + sizeText(total) : ""}
            </span>
            {total > 0 && <b>{percent.toFixed(1)}%</b>}
          </div>
          <p>{status.item}</p>
          <div className="dialogFoot flex">
            <button disabled={stopping} onClick={stop}>
              {t("取消传输", "Cancel transfer")}
            </button>
          </div>
        </>
      )}
    </div>
  );
}
