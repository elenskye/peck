import { test } from "node:test";
import assert from "node:assert/strict";
import { countEmoji, isEmoji, pageEmoji } from "../src/emoji.ts";

test("table lookups", () => {
  assert.ok(isEmoji(0x1F680));
  assert.ok(!isEmoji(0x41));
  assert.equal(countEmoji("🚀🛸 hi 🫠"), 3);
  assert.equal(pageEmoji("交通")[0], "🚀");
  assert.deepEqual(pageEmoji("没有这页"), []);
});
