/** 截到最多 `max` 个字，截了就在末尾加「…」。 */
export function truncate(s: string, max: number): string {
  return s.length <= max ? s : `${s.slice(0, max)}…`;
}

/** 搜索用的写法：去掉前后空白、转小写。 */
export function normalize(s: string): string {
  return s.trim().toLowerCase();
}

/** 连着的空白换成一个空格。 */
export function squash(s: string): string {
  return s.replace(/\s+/g, " ").trim();
}
