import React, { useEffect, useState } from "react";
import {
  Cpu,
  CheckCircle2,
  AlertTriangle,
  ShieldCheck,
  Download,
  Trash2,
  RefreshCw,
  FolderOpen,
  Blocks,
  Check,
  Copy,
} from "lucide-react";
import { invoke } from "./bridge";
import { tr } from "./i18n";
import {
  engineBlock,
  engineReport,
  installationState,
  type EngineStatus,
} from "./engineReport";
import "./engine.css";

function EngineChecks({ info, busy }: { info: EngineStatus; busy: boolean }) {
  const [copy, setCopy] = useState<"idle" | "done" | "manual">("idle");
  useEffect(() => {
    if (copy !== "done") return;
    const timer = setTimeout(() => setCopy("idle"), 2200);
    return () => clearTimeout(timer);
  }, [copy]);
  const report = engineReport(info);
  return (
    <>
      <div className="dmeCheckRow">
        <div className="dmeBuild">
          <span>
            {tr("本机 Build")} <b>{info.actualBuild ?? tr("未识别")}</b>
          </span>
          <span>
            {tr("支持的 Build")} <b>{info.build}</b>
          </span>
        </div>
        <button
          disabled={busy}
          onClick={async () => {
            try {
              await navigator.clipboard.writeText(report);
              setCopy("done");
            } catch {
              setCopy("manual");
            }
          }}
        >
          {copy === "done" ? <Check /> : <Copy />}
          <span aria-live="polite">
            {tr(copy === "done" ? "已复制" : "复制诊断报告")}
          </span>
        </button>
      </div>
      {info.issues.length > 0 && (
        <ul className="dmeIssues">
          {info.issues.map((issue) => (
            <li key={issue.path}>
              <code>{issue.path}</code>
              <span className="dmeWarn">{tr(issue.reason)}</span>
            </li>
          ))}
        </ul>
      )}
      {copy === "manual" && (
        <label className="dmeManual">
          {tr("无法写入剪贴板，请按 Ctrl+C 复制报告。")}
          <textarea
            readOnly
            autoFocus
            onFocus={(e) => e.target.select()}
            value={report}
          />
        </label>
      )}
    </>
  );
}

type Props = { busy: boolean; setBusy: (busy: boolean) => void };
export function Engine({ busy, setBusy }: Props) {
  const [info, setInfo] = useState<EngineStatus>();
  const [error, setError] = useState("");
  const [note, setNote] = useState("");
  const [revision, refresh] = useState(0);
  useEffect(() => {
    let live = true;
    invoke<EngineStatus>("engine", { action: "status" })
      .then((s) => {
        if (live) setInfo(s);
      })
      .catch((e) => {
        if (live) setError(String(e));
      });
    return () => {
      live = false;
    };
  }, [revision]);
  const change = async (action: "install" | "uninstall") => {
    if (busy) return;
    setBusy(true);
    setError("");
    setNote("");
    try {
      setInfo(await invoke<EngineStatus>("engine", { action }));
      setNote(
        action === "install"
          ? "DME 已安装到游戏目录。"
          : "已恢复原版游戏文件。",
      );
    } catch (e) {
      setError(String(e));
      refresh((r) => r + 1);
    } finally {
      setBusy(false);
    }
  };
  const blocked = info ? engineBlock(info) : "";
  const warning = error || blocked;
  return (
    <div className="dmeScroll">
      <div className="dme">
        <section className="dmeCore">
          <div className="dmeHead">
            <div className="dmeChip">
              <Cpu />
            </div>
            <div>
              <h2>
                Darkest Mod Engine <small>{info && "v" + info.version}</small>
              </h2>
              <div className="dmeBuild">
                {info && (
                  <>
                    <span className={info.issues.length ? "dmeWarn" : "dmeOk"}>
                      {info.issues.length ? (
                        <AlertTriangle />
                      ) : (
                        <CheckCircle2 />
                      )}
                      {tr(info.issues.length ? "文件校验失败" : "文件校验通过")}
                    </span>
                    <span>Steam x64</span>
                  </>
                )}
              </div>
            </div>
            <div className="dmeActions">
              <strong aria-live="polite" className={info?.valid ? "dmeOk" : ""}>
                {tr(
                  !info
                    ? error
                      ? "检测失败"
                      : "正在检测引擎…"
                    : installationState(info),
                )}
              </strong>

              <button
                disabled={busy || (!info && !error)}
                title={tr("重新检测")}
                aria-label={tr("重新检测")}
                onClick={() => {
                  setInfo(undefined);
                  setError("");
                  setNote("");
                  refresh((r) => r + 1);
                }}
              >
                <RefreshCw />
              </button>
              {info?.installed ? (
                <button
                  disabled={busy || !info.owned}
                  onClick={() => change("uninstall")}
                >
                  <Trash2 />
                  {tr("卸载并恢复原版")}
                </button>
              ) : (
                <button
                  className="primary"
                  disabled={busy || !info || !!blocked}
                  onClick={() => change("install")}
                >
                  <Download />
                  {tr("一键安装 DME")}
                </button>
              )}
            </div>
          </div>
          {info && (
            <EngineChecks
              key={revision + ":" + info.installed}
              info={info}
              busy={busy}
            />
          )}
          {info?.previous && (
            <p>
              {tr(
                "当前版本可继续使用。要预览宝箱和任务奖励的词条，请卸载旧版，安装内置新版，并更新随机饰品模组。",
              )}
            </p>
          )}
          {(warning || note) && (
            <div role="status" className={warning ? "dmeWarn" : "dmeOk"}>
              {warning ? <AlertTriangle /> : <CheckCircle2 />}
              {tr(warning || note)}
            </div>
          )}
          {info && (
            <dl className="dmePaths">
              <dt>
                <FolderOpen />
                {tr("游戏目录")}
              </dt>
              <dd>{info.path}</dd>
              <dt>
                <ShieldCheck />
                {tr(info.installed ? "原版备份" : "备份位置")}
              </dt>
              <dd>{info.backup}</dd>
            </dl>
          )}
        </section>
        <section className="dmeHelp">
          <div>
            <Blocks />
            <div>
              <h3>{tr("管理扩展模组")}</h3>
              <p>
                {tr(
                  "每个游戏目录安装一次，内置 Lua 5.4。在模组库中将扩展加入方案。脚本可影响战役，请只启用可信模组。",
                )}
              </p>
            </div>
          </div>
          <div>
            <ShieldCheck />
            <div>
              <h3>{tr("备份与恢复")}</h3>
              <p>
                {tr(
                  "安装前自动备份 64 位 SDL2.dll，卸载时校验并恢复原文件。安装和卸载都不会修改存档或移除模组。",
                )}
              </p>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
}
