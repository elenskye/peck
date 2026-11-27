/** 「3 分钟前」「昨天」「3 月 4 日」。 */
export function ago(then: number, now: number): string {
  const s = Math.floor((now - then) / 1000);
  if (s < 60) return "刚刚";
  if (s < 3600) return `${Math.floor(s / 60)} 分钟前`;
  if (s < 86400) return `${Math.floor(s / 3600)} 小时前`;
  if (s < 2 * 86400) return "昨天";
  const d = new Date(then);
  return `${d.getMonth() + 1} 月 ${d.getDate()} 日`;
}
