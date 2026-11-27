import { subtotal, type Line } from "./cart.ts";
import { applyCoupon } from "./coupons.ts";
import { shippingFee } from "./shipping.ts";
import { formatPrice } from "./money.ts";

/** 结账：小计 → 用券 → 加运费。金额都是元。 */
export function checkout(lines: Line[], code = "") {
  const sub = subtotal(lines);
  const afterCoupon = applyCoupon(sub, code);
  const fee = shippingFee(afterCoupon);
  const total = afterCoupon + fee;
  return { subtotal: sub, afterCoupon, fee, total, label: formatPrice(total) };
}
