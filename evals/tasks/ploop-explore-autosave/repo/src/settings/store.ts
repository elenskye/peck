import { type Settings } from "../config/defaults.ts";
import { sanitize } from "./schema.ts";
import { fromDisk, toDisk } from "../storage/format.ts";
import { migrate } from "./migrate.ts";

/** 设置：从存盘的 JSON 读进来，改了以后能再写回去。 */
export class SettingsStore {
  private values: Settings;
  private listeners: ((s: Settings) => void)[] = [];

  constructor(disk: Record<string, unknown> = {}) {
    this.values = sanitize(fromDisk(migrate(disk)));
  }

  get<K extends keyof Settings>(key: K): Settings[K] {
    return this.values[key];
  }

  set<K extends keyof Settings>(key: K, value: Settings[K]): void {
    this.values = sanitize({ ...this.values, [key]: value });
    for (const f of this.listeners) f(this.values);
  }

  onChange(f: (s: Settings) => void): () => void {
    this.listeners.push(f);
    return () => { this.listeners = this.listeners.filter((x) => x !== f); };
  }

  /** 写回存盘用的 JSON（键名是下划线的）。 */
  dump(): Record<string, unknown> {
    return toDisk(this.values);
  }
}
