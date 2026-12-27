import { LanguagePicker } from "./LanguagePicker";
import { diagnostic, language, tr } from "./i18n";
import React, { useState } from "react";
import {
  CheckCircle2,
  CircleAlert,
  FolderOpen,
  FolderSearch,
  RefreshCw,
  RotateCcw,
} from "lucide-react";
import type { Scan } from "./model";
import { invoke } from "./bridge";
import { Brand } from "./ui";
import "./environment.css";

import { steamHint } from "./model";
type Props = { retry: () => void; busy?: boolean; data?: Scan };
function DirectoryControls({ retry, data, busy }: Props) {
  const [working, wait] = useState(false);
  const [error, fail] = useState("");
  const action = async (command: string) => {
    wait(true);
    fail("");
    try {
      if (command === "reveal")
        await invoke("reveal", { id: "@game", workshop: false });
      else if (await invoke(command)) await retry();
    } catch (e) {
      fail(String(e));
    } finally {
      wait(false);
    }
  };
  return (
    <>
      <div className="dirButtons flex wrap">
        {!data && (
          <button disabled={working} onClick={retry}>
            <RefreshCw />
            {tr("重新检测")}
          </button>
        )}
        {data && (
          <button disabled={working || busy} onClick={() => action("reveal")}>
            <FolderOpen />
            {tr("打开目录")}
          </button>
        )}
        <button
          className={data ? "" : "primary"}
          disabled={working || busy}
          onClick={() => action("pick_game")}
        >
          <FolderSearch />
          {data ? tr("更改目录") : tr("选择游戏目录")}
        </button>
        {data?.environment?.manual && (
          <button
            disabled={working || busy}
            onClick={() => action("reset_game")}
          >
            <RotateCcw />
            {tr("恢复自动检测")}
          </button>
        )}
      </div>
      {error && (
        <p className="warning" role="alert">
          {diagnostic(error)}
        </p>
      )}
    </>
  );
}
export function Detection({
  retry,
  error,
}: {
  retry: () => void;
  error: string;
}) {
  return (
    <main className="loading detection">
      <LanguagePicker />
      <div className="detectBox">
        <div className="flex">
          <Brand />
          <strong>Darkest Mod Studio</strong>
        </div>
        <h2>{error ? tr("未能自动定位游戏") : tr("正在识别游戏与战役…")}</h2>
        {error && (
          <>
            <p>{diagnostic(error)}</p>
            <p>
              {tr("可选择包含游戏的 Steam 库，或直接选择")}{" "}
              <strong>DarkestDungeon</strong>{" "}
              {tr("文件夹。识别成功后会记住位置。")}
            </p>
            <DirectoryControls retry={retry} />
          </>
        )}
      </div>
    </main>
  );
}
export function Environment({ data, retry, busy }: Props & { data: Scan }) {
  const env = data.environment;
  const hint = steamHint(data);
  const count = data.slots.filter((x) => !!x.estate).length;
  const mods = data.items.filter((x) => x.steam).length;
  const rows = [
    [
      tr("Steam 客户端"),
      env?.running ? tr("运行中") : env?.client ? tr("未启动") : tr("未找到"),
      env?.running,
    ],
    [
      tr("Steam 账号"),
      data.account ? tr("已识别") : tr("未识别"),
      !!data.account,
    ],
    [tr("暗黑地牢 Ⅰ"), tr("已安装"), true],
    [
      tr("创意工坊"),
      env?.workshop ? mods + tr(" 个模组") : tr("未发现目录"),
      env?.workshop,
    ],
    [
      tr("战役存档"),
      data.slots.length
        ? count +
          (language() === "en" && count === 1 ? " campaign" : tr(" 个战役"))
        : tr("不可用"),
      !!data.slots.length,
    ],
  ] as const;
  return (
    <div className="panel envPanel">
      <div className="checkGrid">
        {rows.map(([name, state, ok]) => (
          <div key={name}>
            <small>{name}</small>
            <span>
              {ok ? <CheckCircle2 /> : <CircleAlert className="attention" />}
              {state}
            </span>
          </div>
        ))}
      </div>
      {!!hint.tip && <p className="warning">{hint.tip}</p>}
      <div className="directoryLine">
        <div>
          <h4>
            {tr("游戏安装目录")}{" "}
            <small>{env?.manual ? tr("手动指定") : tr("自动识别")}</small>
          </h4>
          <p>{data.game}</p>
        </div>
        <DirectoryControls data={data} retry={retry} busy={busy} />
      </div>
      <h4>{tr("Steam 创意工坊")}</h4>
      <p>{data.workshop}</p>
    </div>
  );
}
