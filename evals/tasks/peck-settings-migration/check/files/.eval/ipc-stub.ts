// 隐藏测试用的 `@/lib/ipc` 替身：设置那一段 JSON 放在内存里，记下每次写回的内容。别的方法一律返回 null。
export const store: { raw: string | null; writes: string[] } = { raw: null, writes: [] };

const base: Record<string, unknown> = {
  async settingsGet(): Promise<string | null> {
    return store.raw;
  },
  async settingsSet(value: string): Promise<void> {
    store.writes.push(value);
    store.raw = value;
  },
};

export const ipc: any = new Proxy(base, { get: (t, k: string) => (k in t ? t[k] : async () => null) });
export const isMockMode = () => false;
