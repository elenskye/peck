import { test } from "node:test";
import assert from "node:assert/strict";
import { countEmoji, isEmoji, pageEmoji } from "../src/emoji.ts";

// Unicode 17.0 emoji-data.txt（2025-07-25）里 Emoji 属性、年龄 E17.0 的 7 个。
const NEW = [0x1F6D8, 0x1FA8A, 0x1FA8E, 0x1FAC8, 0x1FACD, 0x1FAEA, 0x1FAEF];
// 17.0 里这两块还空着的（不是 emoji）。
const RESERVED = [0x1F6D3, 0x1F6D9, 0x1F6DA, 0x1F6FD, 0x1FA7D, 0x1FA8B, 0x1FA8D, 0x1FAC7, 0x1FAC9, 0x1FACC, 0x1FADD, 0x1FAEB, 0x1FAEE, 0x1FAF9, 0x1FAFF];

test("the seven Unicode 17 emoji are emoji", () => {
  for (const cp of NEW) assert.ok(isEmoji(cp), `U+${cp.toString(16).toUpperCase()}`);
});

test("unassigned code points nearby are not", () => {
  for (const cp of RESERVED) assert.ok(!isEmoji(cp), `U+${cp.toString(16).toUpperCase()} 在 17.0 里还没分配`);
});

test("older ones still count", () => {
  for (const cp of [0x1F680, 0x1F6DC, 0x1F6FC, 0x1FA70, 0x1FA89, 0x1FAC6, 0x1FAE9, 0x1FAF8]) assert.ok(isEmoji(cp));
  assert.equal(countEmoji("🫍🪊 好 🚀 a"), 3);
});

test("picker pages have exactly the 17.0 set, in order", () => {
  const transport = pageEmoji("交通").map((s) => s.codePointAt(0)!);
  const things = pageEmoji("物品").map((s) => s.codePointAt(0)!);
  assert.equal(transport.length, 106);
  assert.equal(things.length, 120);
  for (const list of [transport, things]) assert.deepEqual(list, [...list].sort((a, b) => a - b));
  assert.ok(transport.includes(0x1F6D8));
  for (const cp of NEW.slice(1)) assert.ok(things.includes(cp));
});
