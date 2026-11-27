import { test } from "node:test";
import assert from "node:assert/strict";
import { truncate } from "../src/text.ts";
import { searchCards, titleOf } from "../src/cards.ts";

const lone = /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/;

test("never cuts an emoji in half", () => {
  const s = "今天😀😀😀很好🎉🎉";
  for (let n = 0; n <= 12; n++) assert.ok(!lone.test(truncate(s, n)), `max=${n}: ${JSON.stringify(truncate(s, n))}`);
  assert.equal(truncate("😀😀😀", 2), "😀😀…");
  assert.equal(truncate("😀😀", 2), "😀😀", "两个字不用截");
  assert.equal(truncate("abcdef", 3), "abc…");
});

test("card titles with emoji stay whole", () => {
  const card = { id: "1", front: "🍎🍌🍇🍉🍓🍒🍑🥝🍍🥭🍋🍐🍏", back: "", tags: [] };
  const t = titleOf(card);
  assert.ok(!lone.test(t), t);
  assert.ok(t.startsWith("🍎🍌🍇🍉🍓🍒🍑🥝🍍🥭🍋🍐") && t.endsWith("…"), t);
});

test("full-width and half-width search the same", () => {
  const cards = [
    { id: "a", front: "abc 单词", back: "", tags: [] },
    { id: "n", front: "第 123 题", back: "", tags: [] },
    { id: "w", front: "ＡＢＣ（全角写的）", back: "", tags: ["Ｔａｇ"] },
  ];
  assert.deepEqual(searchCards(cards, "ＡＢＣ").map((c) => c.id), ["a", "w"]);
  assert.deepEqual(searchCards(cards, "abc").map((c) => c.id), ["a", "w"]);
  assert.deepEqual(searchCards(cards, "１２３").map((c) => c.id), ["n"]);
  assert.deepEqual(searchCards(cards, "tag").map((c) => c.id), ["w"]);
});
