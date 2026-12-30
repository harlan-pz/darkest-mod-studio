import { english } from "./english";

export type Language = "zh-CN" | "en";
const storageKey = "darkest-mod-studio.language";
const listeners = new Set<() => void>();
let current: Language = "zh-CN";
try {
  if (globalThis.localStorage?.getItem(storageKey) === "en") current = "en";
} catch {
  /* WebView storage may be unavailable. */
}

export const language = () => current;
export function subscribeLanguage(fn: () => void) {
  listeners.add(fn);
  return () => {
    listeners.delete(fn);
  };
}
export function setLanguage(next: string) {
  if (next !== "en" && next !== "zh-CN") return;
  current = next;
  if (typeof document !== "undefined") document.documentElement.lang = next;
  try {
    globalThis.localStorage?.setItem(storageKey, next);
  } catch {
    /* Keep the in-memory preference. */
  }
  listeners.forEach((fn) => fn());
}
if (typeof document !== "undefined") document.documentElement.lang = current;

export function tr(source: string): string {
  return current === "en" && Object.hasOwn(english, source)
    ? english[source]
    : source;
}

// Native diagnostics can contain file paths, mod titles or IDs. Only replace
// the known message template, preserving the values inserted by the backend.
const templates = Object.entries(english)
  .filter(([key]) => key.includes("{"))
  .map(([key, en]) => {
    const fields: string[] = [];
    const pattern = key
      .split(/(\{\w*\})/)
      .map((part) => {
        if (part.startsWith("{")) {
          fields.push(part);
          return "(.+?)";
        }
        return part.replace(/[.*+?^$()|[\]\\]/g, "\\$&");
      })
      .join("");
    return { pattern: new RegExp("^" + pattern + "$"), fields, en };
  });
export function diagnostic(raw: string): string {
  if (current !== "en" || !/[\u3400-\u9fff]/.test(raw)) return raw;
  if (Object.hasOwn(english, raw)) return tr(raw);
  if (raw.startsWith("Error: ")) return diagnostic(raw.slice(7));
  const split = raw.lastIndexOf(" · ");
  if (split >= 0) {
    const prefix = raw.slice(0, split);
    if (Object.hasOwn(english, prefix)) return tr(prefix) + raw.slice(split);
    return raw.slice(0, split + 3) + diagnostic(raw.slice(split + 3));
  }
  for (const { pattern, fields, en } of templates) {
    const match = pattern.exec(raw);
    if (match)
      return en.replace(/\{\w*\}/g, (id) => match[1 + fields.indexOf(id)]);
  }
  return raw;
}
