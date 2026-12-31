import React, { useEffect, useState } from "react";
import {
  ArrowDownToLine,
  FolderOpen,
  FileJson,
  Package,
  ExternalLink,
  Upload,
} from "lucide-react";
import { invoke } from "./bridge";
import { t } from "./impact";
import { type Scan, type Profile, toggle } from "./model";
import { decode, orderOnly, portable, versionChanges } from "./portable";
import {
  PackReview,
  TransferWork,
  ProgramList,
  sizeText as mb,
  type Progress,
  type Plan,
} from "./PackReview";
import { Dialog } from "./ui";
export type TransferMode = "import" | "export" | "drop" | "pick" | "folder";
type Row = {
  id: string;
  title: string;
  version: string;
  status: "steam" | "same" | "update" | "new";
  installed?: string;
  script: boolean;
  previousTitle?: string;
  folder: string;
  sourceFolder: string;
  programCount: number;
  programs: string[];
  size: number;
  workshopDuplicate?: boolean;
};
type Preview = {
  ticket?: number;
  profile?: any;
  aliases: Record<string, string>;
  rows: Row[];
  bytes?: number;
  free?: number;
};
const native = (action: string, request: object = {}) =>
  invoke("transfer", { action, request });
const workshop = (id: string) => native("workshop", { id: id.slice(2) });
export function WorkshopLinks({
  profile,
  d,
  notify,
  retry,
}: {
  profile: Pick<Profile, "ids" | "sources" | "missing">;
  d: Scan;
  notify?: (msg: string) => void;
  retry?: () => void;
}) {
  const byId = new Map(d.items.map((x) => [x.id, x]));
  const subscriptions = d.subscribed ? new Set(d.subscribed) : null;
  const needed = profile.ids.filter(
    (id) =>
      /^s:\d+$/.test(id) &&
      (!byId.has(id) || (subscriptions && !subscriptions.has(id.slice(2)))),
  );
  const neededSet = new Set(needed);
  const local = [
    ...profile.missing,
    ...profile.ids
      .filter((id) => !byId.has(id) && !neededSet.has(id))
      .map((id) => profile.sources?.[id]?.title || id),
  ];
  const key = needed.join(",");
  const [states, set] = useState<Record<string, string>>({});
  const [error, fail] = useState("");
  useEffect(() => {
    set({});
    fail("");
    if (!key || !retry) return;
    let stopped = false,
      timer = 0;
    const poll = async () => {
      try {
        const result = await invoke<Record<string, string>>("workshop_status", {
          account: d.account,
          ids: key.split(","),
        });
        if (!stopped) {
          set(result ?? {});
          fail("");
        }
      } catch (e) {
        if (!stopped) fail(String(e));
      }
      if (!stopped) timer = window.setTimeout(poll, 5000);
    };
    void poll();
    return () => {
      stopped = true;
      window.clearTimeout(timer);
    };
  }, [key, d.account, !!retry]);
  if (!needed.length && !local.length) return null;
  return (
    <section className="downloadCenter">
      <div className="flex">
        <b>
          {t("缺失模组", "Missing mods")} · {needed.length + local.length}
        </b>
        {retry && (
          <button className="push" onClick={retry}>
            {t("重新扫描并匹配", "Rescan and match")}
          </button>
        )}
      </div>
      {needed.length > 0 && (
        <small>
          {t(
            "在 Steam 中订阅或启用。下载完成后重新扫描，保留原顺序。",
            "Subscribe or enable in Steam, then rescan to restore the original order.",
          )}
        </small>
      )}
      <div className="downloadRows">
        {needed.map((id) => {
          const status =
            states[id] ??
            (subscriptions && !subscriptions.has(id.slice(2))
              ? "subscribe"
              : "waiting");
          return (
            <button
              key={id}
              onClick={() =>
                workshop(id).catch((e) => (notify ?? fail)(String(e)))
              }
            >
              <ExternalLink />
              <span>
                {profile.sources?.[id]?.title ||
                  byId.get(id)?.title ||
                  id.slice(2)}
              </span>
              <small>
                {status === "detected"
                  ? t("检测到文件，请扫描", "Files detected · rescan")
                  : status === "subscribe"
                    ? t("订阅或启用", "Subscribe or enable")
                    : t("等待下载", "Waiting for files")}
              </small>
            </button>
          );
        })}
        {local.map((name, i) => (
          <div key={i}>
            {name} ·{" "}
            {t(
              "请安装本地文件或核对来源",
              "Install local files or check source",
            )}
          </div>
        ))}
      </div>
      {error && <small className="warning">{error}</small>}
    </section>
  );
}
type Props = {
  mode: TransferMode;
  p: Profile;
  d: Scan;
  close: () => void;
  save: (p: Profile, copy: boolean) => void;
  scan: () => Promise<Scan>;
  notify: (s: string) => void;
};
export function Transfer({ mode, p, d, close, save, scan, notify }: Props) {
  const [elapsed, tick] = useState(0);
  const [library, includeLibrary] = useState(false);
  const [busy, setBusy] = useState(false),
    [error, fail] = useState(""),
    [preview, show] = useState<Preview>(),
    [checked, check] = useState<string[]>([]),
    [incoming, set] = useState<Profile>(),
    [choice, choose] = useState("new"),
    [trust, accept] = useState(false),
    [path, done] = useState(""),
    [plan, setPlan] = useState<Plan>(),
    [programs, setPrograms] = useState(false),
    [progress, report] = useState<Progress>(),
    [stopping, setStopping] = useState(false);
  const job = React.useRef(0);
  const command = (action: string, request: object = {}) =>
    native(action, { ...request, job: job.current });
  useEffect(() => {
    if (!busy) return;
    const id = job.current;
    let live = true,
      polling = false;
    const timer = window.setInterval(async () => {
      if (polling) return;
      polling = true;
      try {
        const status = await native("progress", { job: id });
        if (live && status?.phase && job.current === id) report(status);
      } catch {
        /* A failed poll doesn't end the native operation. */
      } finally {
        polling = false;
      }
    }, 250);
    return () => {
      live = false;
      window.clearInterval(timer);
    };
  }, [busy]);
  const stop = async () => {
    setStopping(true);
    try {
      await command("stop");
    } catch (e) {
      setStopping(false);
      fail(String(e));
    }
  };
  const openOutput = () => native("openOutput").catch((e) => fail(String(e)));
  useEffect(() => {
    if (!busy) return;
    const timer = window.setInterval(() => tick((t) => t + 1), 1000);
    return () => window.clearInterval(timer);
  }, [busy]);
  const exp = mode === "export",
    map = new Map(d.items.map((m) => [m.id, m]));
  const size = p.ids.reduce((n, id) => n + (map.get(id)?.size ?? 0), 0);
  const local = p.ids.reduce(
    (n, id) => n + (map.get(id)?.steam ? 0 : (map.get(id)?.size ?? 0)),
    0,
  );
  const missing = !!p.missing.length || p.ids.some((id) => !map.has(id));
  const run = async (action: () => Promise<void>) => {
    tick(0);
    job.current = Date.now();
    report(undefined);
    setStopping(false);
    setBusy(true);
    fail("");
    try {
      await action();
    } catch (e) {
      fail(String(e));
    } finally {
      job.current = 0;
      setBusy(false);
    }
  };
  const cancel = () => {
    if (!busy) {
      const ticket = preview?.ticket || (!path && plan?.ticket);
      if (ticket) void native("cancel", { ticket }).catch(() => {});
      close();
    }
  };
  const inspect = (action: string) =>
    run(async () => {
      const v = (await command(action)) as Preview | null;
      if (!v) return;
      try {
        const next = v.profile
          ? decode(v.profile, d.items, v.aliases)
          : undefined;
        if (!next && !v.rows.length)
          throw Error(t("没有可导入的内容", "Nothing to import"));
        set(next);
        show(v);
        check(
          v.rows
            .filter((r) => r.status === "new" && !r.workshopDuplicate)
            .map((r) => r.id),
        );
        accept(false);
      } catch (e) {
        if (v.ticket) await native("cancel", { ticket: v.ticket });
        throw e;
      }
    });
  useEffect(() => {
    if (exp || busy || preview) return;
    const drop = () => void inspect("drop");
    window.addEventListener("studio-drop", drop);
    return () => window.removeEventListener("studio-drop", drop);
  }, [exp, busy, preview]);
  const started = React.useRef(false);
  useEffect(() => {
    if (!started.current && !exp && mode !== "import") {
      started.current = true;
      void inspect(mode);
    }
  }, []);
  const output = (type: string) =>
    run(async () => {
      const profile = portable(p, d.items, library ? "library" : "enabled");
      if (type === "order")
        done(await invoke<string>("export_json", { data: profile }));
      else {
        setPrograms(false);
        setPlan(await command("inspect", { profile, full: type === "full" }));
      }
    });
  const chooseDirectory = () =>
    run(async () => {
      const result = await command("chooseOutput");
      if (result && plan) setPlan({ ...plan, ...result });
    });
  const back = () =>
    run(async () => {
      await command("cancel", { ticket: plan?.ticket });
      setPlan(undefined);
    });
  const pack = () =>
    run(async () => {
      done(await command("export", { ticket: plan?.ticket, programs }));
    });
  const apply = () =>
    run(async () => {
      let data = d,
        backup = "";
      if (preview?.ticket && choice !== "order" && checked.length) {
        const result = await command("install", {
          trusted: trust,
          ticket: preview.ticket,
          selected: checked,
        });
        backup = result.backup;
        show({ ...preview, ticket: undefined, rows: [] });
        check([]);
        job.current = 0;
        report({ phase: "refresh", bytes: 0, count: 0, item: "", total: 0 });
        data = await scan();
      } else if (preview?.ticket)
        await native("cancel", { ticket: preview.ticket });
      if (incoming) {
        const next = decode(preview!.profile, data.items, preview!.aliases);
        if (choice === "order") save(orderOnly(p, next, data.items), false);
        else
          save(
            choice === "new" ? next : { ...next, name: p.name },
            choice === "new",
          );
      }
      close();
      if (backup) notify(t("已备份原模组", "Backup created") + " · " + backup);
      else if (!incoming)
        notify(
          t("已安装，模组库已刷新", "Installed. Library refreshed.") +
            " · " +
            checked.length,
        );
    });
  const rows = preview?.rows ?? [];
  const selected = new Set(checked);
  const installing =
    choice === "order" ? [] : rows.filter((r) => selected.has(r.id));
  const scripts = installing.some((r) => r.script || r.programCount > 0);
  const required = installing.reduce((n, r) => n + r.size, 0);
  const count = installing.reduce((n, r) => n + r.programCount, 0);
  const insufficient = preview?.free !== undefined && required > preview.free;
  const versions = incoming ? versionChanges(incoming, map) : [];
  const status = {
    steam: t("沿用已安装工坊版", "Keep Workshop copy"),
    same: t("内容一致，跳过", "Identical · skip"),
    update: t("备份并更新", "Back up & update"),
    new: t("安装到本地", "Install locally"),
  };
  const title = exp
    ? t("导出排序与整合包", "Export order or pack")
    : preview
      ? t("确认导入", "Review import")
      : t("安装模组与导入排序", "Install & import");
  return (
    <Dialog title={title} close={cancel}>
      <div className="transfer packages">
        {busy ? (
          <TransferWork
            status={progress}
            elapsed={elapsed}
            stop={stop}
            stopping={stopping}
          />
        ) : path ? (
          <>
            <p>{t("文件已导出", "Export complete")}</p>
            {plan && (
              <ProgramList
                count={plan.optional.count}
                paths={plan.examples}
                included={programs}
              />
            )}
            <input
              className="outputPath"
              readOnly
              value={path}
              onFocus={(e) => e.target.select()}
            />
            <div className="dialogFoot flex">
              <button
                onClick={() =>
                  plan
                    ? openOutput()
                    : invoke("reveal", {
                        id: "@exports",
                        workshop: false,
                      }).catch((e) => fail(String(e)))
                }
              >
                <FolderOpen />
                {t("打开目录", "Open folder")}
              </button>
              <button className="primary" onClick={cancel}>
                {t("完成", "Done")}
              </button>
            </div>
          </>
        ) : plan ? (
          <PackReview
            plan={plan}
            include={programs}
            toggle={setPrograms}
            choose={chooseDirectory}
            submit={pack}
            back={back}
          />
        ) : exp ? (
          <>
            <div className="summaryBar">
              <b>{p.name}</b>
              <span>
                {p.ids.length} {t("已启用", "enabled")}
              </span>
            </div>
            <fieldset className="shareScope">
              <legend>{t("分享范围", "Share scope")}</legend>
              <label>
                <input
                  type="radio"
                  name="scope"
                  checked={!library}
                  onChange={() => includeLibrary(false)}
                />
                {t("仅启用项", "Enabled only")} · {p.ids.length}
              </label>
              <label>
                <input
                  type="radio"
                  name="scope"
                  checked={library}
                  onChange={() => includeLibrary(true)}
                />
                {t("完整库排序", "Full library order")} ·{" "}
                {portable(p, d.items).mods.length}
              </label>
              <small>
                {library
                  ? t(
                      "包含未启用项的名称和排序。整合包仍只打包已启用文件。",
                      "Includes disabled names and positions. Packs still contain enabled files only.",
                    )
                  : t(
                      "排除未启用项及其规则。分享前请核对方案备注。",
                      "Excludes disabled rows and their rules. Review your profile notes before sharing.",
                    )}
              </small>
            </fieldset>
            <button className="transferChoice" onClick={() => output("order")}>
              <FileJson />
              <span>
                <b>{t("仅导出排序", "Export order only")}</b>
                <small>
                  {t(
                    "按上方范围导出顺序、分组、锁定及规则，不含文件",
                    "Selected order, groups, pins and rules. No files.",
                  )}
                </small>
              </span>
              <strong>JSON</strong>
            </button>
            <button
              className="transferChoice"
              disabled={!p.ids.length}
              onClick={() => output("light")}
            >
              <Package />
              <span>
                <b>{t("轻量整合包", "Light pack")}</b>
                <small>
                  {t(
                    "打包已启用的本地模组，工坊项目保留订阅链接",
                    "Bundle enabled local files and link to Workshop items.",
                  )}
                </small>
              </span>
              <strong>{mb(local)}</strong>
            </button>
            <button
              className="transferChoice"
              disabled={!p.ids.length}
              onClick={() => output("full")}
            >
              <ArrowDownToLine />
              <span>
                <b>{t("完整离线整合包", "Offline pack")}</b>
                <small>
                  {t(
                    "包含启用项的文件。缺少工坊订阅时可安装为本地副本。",
                    "Includes enabled files. Unsubscribed items can be installed locally.",
                  )}
                </small>
              </span>
              <strong>{mb(size)}</strong>
            </button>
            {missing ? (
              <p className="warning">
                {t(
                  "缺失项将保留在清单中，可用的模组文件照常打包。",
                  "Missing mods stay in the list. Available files will be packed.",
                )}
              </p>
            ) : (
              <p>
                {t(
                  "显示压缩前大小。仅打包有权使用的内容，分享前请确认授权。",
                  "Sizes before compression. Check permissions before sharing.",
                )}
              </p>
            )}
            <button onClick={openOutput}>
              <FolderOpen />
              {t("打开整合包目录", "Open pack folder")}
            </button>
          </>
        ) : !preview ? (
          <>
            <button className="transferChoice" onClick={() => inspect("pick")}>
              <Upload />
              <span>
                <b>
                  {t(
                    "选择模组、整合包或排序文件",
                    "Choose mods, pack or order",
                  )}
                </b>
                <small>ZIP · 7z · DMSpack · JSON</small>
              </span>
            </button>
            <button
              className="transferChoice"
              onClick={() => inspect("folder")}
            >
              <FolderOpen />
              <span>
                <b>{t("选择模组文件夹", "Choose mod folder")}</b>
                <small>
                  {t(
                    "自动查找子目录的 project.xml",
                    "Find project.xml in subfolders",
                  )}
                </small>
              </span>
            </button>
            <p>
              {t(
                "也可直接将文件或文件夹拖入启动器。预览后才会安装。",
                "You can also drop files or folders onto the launcher. Review before installation.",
              )}
            </p>
          </>
        ) : (
          <>
            <div className="summaryBar">
              <b>{incoming?.name || t("安装模组", "Install mods")}</b>
              <span>
                {incoming
                  ? incoming.ids.length + " " + t("已启用", "enabled")
                  : ""}
                　{preview.bytes ? mb(preview.bytes) : ""}
              </span>
            </div>
            {incoming && (
              <div className="subTabs">
                {[
                  ["new", t("创建新方案", "New profile")],
                  ["replace", t("替换当前方案", "Replace current")],
                  ["order", t("仅应用排序", "Order only")],
                ].map(([k, v]) => (
                  <button
                    key={k}
                    aria-pressed={choice === k}
                    onClick={() => {
                      choose(k);
                      accept(false);
                    }}
                  >
                    {v}
                  </button>
                ))}
              </div>
            )}
            {choice === "replace" && (
              <p className="warning">
                {t(
                  "将替换当前方案的启用项及规则，保留原方案名。",
                  "Replaces enabled items and rules, keeping the name.",
                )}{" "}
                · {p.name}
              </p>
            )}
            {choice === "order" && (
              <p>
                {t(
                  "仅重排双方共有的模组，不安装文件，不改变启用状态。",
                  "Only reorder shared mods. No installation or enablement changes.",
                )}
              </p>
            )}
            <div className="transferScroll">
              {choice !== "order" &&
                rows.map((r) => (
                  <label className="transferRow" key={r.id}>
                    <input
                      type="checkbox"
                      disabled={r.status === "steam" || r.status === "same"}
                      checked={selected.has(r.id)}
                      onChange={() => {
                        accept(false);
                        check(toggle(checked, r.id));
                      }}
                    />
                    <b>
                      {r.title}
                      {r.previousTitle && (
                        <span className="programTag">
                          {t(
                            "本地副本已区分同名标题，原名",
                            "Local copy renamed from",
                          )}{" "}
                          {r.previousTitle}
                        </span>
                      )}
                      {r.sourceFolder !== r.folder && r.status !== "steam" && (
                        <span className="programTag">
                          {t("安装目录", "Install folder")} · {r.folder}
                        </span>
                      )}
                      {r.script ? " · Lua/DME" : ""}
                      {r.programCount > 0 && (
                        <span className="programTag">
                          {t("程序或脚本", "Programs or scripts")} ×{" "}
                          {r.programCount}
                        </span>
                      )}
                    </b>
                    <small>
                      {r.installed ? r.installed + " → " : ""}
                      {r.version} ·{" "}
                      {r.workshopDuplicate
                        ? t(
                            "已有同名工坊模组，安装本地副本",
                            "Workshop title exists · install local copy",
                          )
                        : status[r.status]}
                    </small>
                  </label>
                ))}
              {incoming && (
                <>
                  <WorkshopLinks
                    profile={{
                      ...incoming,
                      ids: incoming.ids.filter(
                        (id) => choice === "order" || !selected.has(id),
                      ),
                    }}
                    d={d}
                    notify={fail}
                  />
                  {versions.map((v, i) => (
                    <p className="warning" key={i}>
                      {t("版本差异", "Version mismatch")} · {v}
                    </p>
                  ))}
                  <details open={!rows.length || choice === "order"}>
                    <summary>
                      {t("本次启用顺序", "Resulting enabled order")}
                    </summary>
                    {(choice === "order"
                      ? orderOnly(p, incoming, d.items)
                      : incoming
                    ).ids.map((id, i) => (
                      <div className="transferRow" key={id}>
                        <small>{i + 1}</small>
                        <b>
                          {map.get(id)?.title ||
                            incoming.sources?.[id]?.title ||
                            id}
                        </b>
                      </div>
                    ))}
                  </details>
                </>
              )}
            </div>
            {preview.free !== undefined && required > 0 && (
              <p className={insufficient ? "warning" : ""}>
                {t("安装需", "Install size")} {mb(required)} ·{" "}
                {t("游戏盘可用", "Free on game drive")} {mb(preview.free)}
                {insufficient && t("，空间不足", " · Not enough space")}
              </p>
            )}
            {count > 0 && (
              <ProgramList
                count={count}
                paths={installing
                  .flatMap((r) =>
                    r.programs.map((name) => r.title + " · " + name),
                  )
                  .slice(0, 200)}
                included
              />
            )}
            {scripts && (
              <label className="warning">
                <input
                  type="checkbox"
                  checked={trust}
                  onChange={(e) => accept(e.target.checked)}
                />
                {t(
                  "所选模组包含程序、脚本或 DME 内容，可能修改系统。我信任来源，允许安装。",
                  "Selected mods contain programs, scripts or DME content that may change the system. I trust the source and allow installation.",
                )}
              </label>
            )}
            <div className="dialogFoot flex">
              <button onClick={cancel}>{t("取消", "Cancel")}</button>
              <button
                className="primary"
                onClick={apply}
                disabled={
                  insufficient ||
                  (scripts && !trust) ||
                  (!incoming && !checked.length)
                }
              >
                {incoming
                  ? t("确认导入", "Import")
                  : t("确认安装", "Install") + " · " + checked.length}
              </button>
            </div>
          </>
        )}
        {error && (
          <p role="alert" className="warning">
            {error}
          </p>
        )}
      </div>
    </Dialog>
  );
}
