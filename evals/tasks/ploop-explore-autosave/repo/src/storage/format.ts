/** 存盘的键名用下划线，程序里用驼峰。 */
export function camelToSnake(key: string): string {
  return key.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`);
}

export function snakeToCamel(key: string): string {
  return key.replace(/_([a-z])/, (_, c: string) => c.toUpperCase());
}

export function toDisk(values: Record<string, unknown>): Record<string, unknown> {
  return Object.fromEntries(Object.entries(values).map(([k, v]) => [camelToSnake(k), v]));
}

export function fromDisk(disk: Record<string, unknown>): Record<string, unknown> {
  return Object.fromEntries(Object.entries(disk).map(([k, v]) => [snakeToCamel(k), v]));
}
