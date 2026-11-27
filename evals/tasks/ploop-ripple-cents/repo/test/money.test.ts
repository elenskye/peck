import { test } from "node:test";
import assert from "node:assert/strict";
import { formatPrice } from "../src/money.ts";

test("two decimals", () => {
  assert.equal(formatPrice(12.5), "¥12.50");
});
