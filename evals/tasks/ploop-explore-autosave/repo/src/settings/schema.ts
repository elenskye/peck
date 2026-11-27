import { DEFAULTS, type Settings } from "../config/defaults.ts";

/** 每个设置的范围：超出的夹回去，类型不对的用默认。 */
export function sanitize(raw: Partial<Record<string, unknown>>): Settings {
  const out = { ...DEFAULTS };
  if (raw.theme === "light" || raw.theme === "dark") out.theme = raw.theme;
  if (typeof raw.fontSize === "number") out.fontSize = clamp(raw.fontSize, 10, 32);
  if (typeof raw.autoSaveSeconds === "number") out.autoSaveSeconds = clamp(raw.autoSaveSeconds, 5, 600);
  if (typeof raw.spellCheck === "boolean") out.spellCheck = raw.spellCheck;
  if (typeof raw.syncEnabled === "boolean") out.syncEnabled = raw.syncEnabled;
  if (typeof raw.maxHistory === "number") out.maxHistory = clamp(Math.round(raw.maxHistory), 10, 1000);
  return out;
}

function clamp(n: number, lo: number, hi: number): number {
  return Math.min(hi, Math.max(lo, n));
}
