import { tr, diagnostic, language } from "./i18n";
export async function invoke<T = any>(
  command: string,
  args: Record<string, any> = {},
): Promise<T> {
  const core = (window as any).__TAURI__?.core;
  if (!core) throw Error(tr("请在 Darkest Mod Studio 桌面程序中打开。"));
  try {
    return await core.invoke(
      command,
      command === "pick_game"
        ? { ...args, english: language() === "en" }
        : args,
    );
  } catch (e) {
    // Detection stays mounted while switching languages.
    throw command === "scan" ? String(e) : diagnostic(String(e));
  }
}
