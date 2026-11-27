import { test } from "node:test";
import assert from "node:assert/strict";
import { subtotal } from "../src/cart.ts";
import { applyCoupon } from "../src/coupons.ts";
import { shippingFee } from "../src/shipping.ts";
import { checkout } from "../src/checkout.ts";
import { formatPrice } from "../src/money.ts";
import { catalogCsv } from "../src/export.ts";

test("subtotal is integer cents", () => {
  assert.equal(subtotal([{ id: "tea", qty: 2 }, { id: "mat", qty: 3 }]), 2 * 1250 + 3 * 590);
});

test("coupons: thresholds and discounts in cents", () => {
  assert.equal(applyCoupon(4999, "NEW10"), 4999, "不到 50 元不减");
  assert.equal(applyCoupon(5000, "NEW10"), 4000, "满 50 减 10");
  assert.equal(applyCoupon(30000, "BIG50"), 25000);
  assert.equal(applyCoupon(5000, "NOPE"), 5000);
});

test("shipping: free from 99 yuan, else 8 yuan", () => {
  assert.equal(shippingFee(9899), 800);
  assert.equal(shippingFee(9900), 0);
});

test("checkout adds up in cents and shows yuan", () => {
  const r = checkout([{ id: "cup", qty: 2 }], "NEW10");
  assert.equal(r.subtotal, 7800);
  assert.equal(r.afterCoupon, 6800);
  assert.equal(r.fee, 800);
  assert.equal(r.total, 7600);
  assert.equal(r.label, "¥76.00");
  const big = checkout([{ id: "pot", qty: 1 }]);
  assert.equal(big.fee, 0);
  assert.equal(big.label, "¥268.00");
});

test("display and export stay in yuan", () => {
  assert.equal(formatPrice(1250), "¥12.50");
  assert.equal(formatPrice(5), "¥0.05");
  const csv = catalogCsv();
  assert.match(csv, /^tea,乌龙茶,12\.50$/m);
  assert.match(csv, /^mat,竹茶垫,5\.90$/m);
});
