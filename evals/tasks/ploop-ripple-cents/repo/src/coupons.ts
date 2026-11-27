/** 满减券：满 `min` 元减 `off` 元。 */
export type Coupon = { code: string; min: number; off: number };

export const COUPONS: Coupon[] = [
  { code: "NEW10", min: 50, off: 10 },
  { code: "BIG50", min: 300, off: 50 },
];

/** 用券以后的金额（元）；不够门槛、券不存在就原价。 */
export function applyCoupon(total: number, code: string): number {
  const c = COUPONS.find((x) => x.code === code);
  if (!c || total < c.min) return total;
  return Math.max(0, total - c.off);
}
