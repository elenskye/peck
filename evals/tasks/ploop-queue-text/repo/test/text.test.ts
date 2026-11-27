import { test } from "node:test";
import assert from "node:assert/strict";
import { squash, truncate } from "../src/text.ts";
import { searchCards, titleOf } from "../src/cards.ts";

test("truncate and squash", () => {
  assert.equal(truncate("abcdef", 3), "abc…");
  assert.equal(truncate("abc", 3), "abc");
  assert.equal(squash("  a \n b  "), "a b");
});

test("titles and search", () => {
  const card = { id: "1", front: "Photosynthesis  basics\nmore", back: "光合作用", tags: ["Bio"] };
  assert.equal(titleOf(card), "Photosynthes…");
  assert.deepEqual(searchCards([card], "bio").map((c) => c.id), ["1"]);
  assert.deepEqual(searchCards([card], "  "), []);
});
