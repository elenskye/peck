import type { Settings } from "../config/defaults.ts";

/** 设置页每一项的名字和说明里的值（直接读存盘的 JSON 显示）。 */
export function settingsRows(disk: Record<string, unknown>): [string, string][] {
  const label: Record<string, string> = { theme: "主题", font_size: "字号", auto_save_seconds: "自动保存（秒）", spell_check: "拼写检查", sync_enabled: "同步", max_history: "撤销步数" };
  return Object.entries(label).map(([k, name]) => [name, String(disk[k] ?? "默认")]);
}

export function themeName(t: Settings["theme"]): string {
  return t === "dark" ? "深色" : "浅色";
}
