import { SettingsStore } from "./settings/store.ts";
import { Buffer } from "./editor/buffer.ts";
import { startAutosave, type Timer } from "./editor/autosave.ts";

/** 打开 App：读设置、开一篇、起自动保存。 */
export function openApp(disk: Record<string, unknown>, text: string, save: (t: string) => void, timer: Timer) {
  const settings = new SettingsStore(disk);
  const buffer = new Buffer(text, settings.get("maxHistory"));
  const stop = startAutosave(settings, buffer, save, timer);
  return { settings, buffer, stop };
}
