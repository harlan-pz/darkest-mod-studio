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
} from "lucide-react";
import { invoke } from "./bridge";
import { tr } from "./i18n";
import "./engine.css";

type Status = {
  previous?: boolean;
  installed: boolean;
  compatible: boolean;
  valid: boolean;
  owned: boolean;
  bundled: boolean;
  backup: string;
  version: string;
  build: string;
  path: string;
};

type Props = { busy: boolean; setBusy: (busy: boolean) => void };
export function Engine({ busy, setBusy }: Props) {
  const [info, setInfo] = useState<Status>();
  const [error, setError] = useState("");
  const [note, setNote] = useState("");
  const [revision, refresh] = useState(0);
  useEffect(() => {
    let live = true;
    invoke<Status>("engine", { action: "status" })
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
      setInfo(await invoke<Status>("engine", { action }));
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
  const blocked = !info
    ? ""
    : !info.owned
      ? "引擎目录或游戏文件已变更，已停止操作"
      : !info.bundled
        ? "此安装包未包含 DME"
        : !info.compatible
          ? "游戏文件与支持的 Steam 版本不符"
          : info.installed && !info.valid
            ? "引擎文件校验失败，请卸载后重装"
            : "";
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
                    <span className={info.compatible ? "dmeOk" : "dmeWarn"}>
                      {info.compatible ? <CheckCircle2 /> : <AlertTriangle />}
                      {tr(info.compatible ? "版本匹配" : "版本不匹配")}
                    </span>
                    <span>Steam x64 · Build {info.build}</span>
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
                    : info.installed
                      ? info.valid
                        ? "已安装"
                        : "安装异常"
                      : "未安装",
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
