import type { SettingsStore } from "../settings/store.ts";
import type { Buffer } from "./buffer.ts";

/** 定时器（测试里换成假的）。 */
export type Timer = {
  every(ms: number, f: () => void): () => void;
};

/**
 * 自动保存：每隔设置里的秒数看一眼，有没存的改动就存。设置改了就按新的间隔重来。
 * 返回停掉它的函数。
 */
export function startAutosave(settings: SettingsStore, buffer: Buffer, save: (text: string) => void, timer: Timer): () => void {
  let stop = () => {};
  const schedule = () => {
    stop();
    stop = timer.every(settings.get("autoSaveSeconds") * 1000, () => {
      if (!buffer.dirty) return;
      save(buffer.text);
      buffer.markSaved();
    });
  };
  schedule();
  const off = settings.onChange(schedule);
  return () => { off(); stop(); };
}
