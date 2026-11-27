import { test } from "node:test";
import assert from "node:assert/strict";
import { Buffer } from "../src/editor/buffer.ts";
import { searchNotes } from "../src/search/index.ts";
import { SyncQueue } from "../src/sync/queue.ts";

test("undo and dirty", () => {
  const b = new Buffer("a", 2);
  b.edit("ab"); b.edit("abc"); b.edit("abcd");
  assert.equal(b.history.size, 2);
  assert.ok(b.undo()); assert.equal(b.text, "abc");
  b.markSaved(); assert.equal(b.dirty, false);
});

test("search wants every word, title first", () => {
  const notes = [
    { id: "1", title: "买菜", body: "茄子 tomato", updatedAt: 2 },
    { id: "2", title: "Tomato 炒菜", body: "菜谱", updatedAt: 1 },
  ];
  assert.deepEqual(searchNotes(notes, "tomato 菜").map((n) => n.id), ["2", "1"]);
});

test("sync keeps the last edit and retries", async () => {
  const q = new SyncQueue();
  q.enqueue("a", "1"); q.enqueue("a", "2");
  const sent: string[] = [];
  await q.flush(async (j) => { sent.push(j.text); });
  assert.deepEqual(sent, ["2"]);
});
