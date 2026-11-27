/** 价格显示成「¥12.50」。`yuan` 是元。 */
export function formatPrice(yuan: number): string {
  return `¥${yuan.toFixed(2)}`;
}
