import { test } from "node:test";
import assert from "node:assert/strict";
import { quotaHint } from "../src/lib/quota.ts";

const now = Date.now();
const H = 3_600_000;
const entries = [
  { id: "cli:codex", group: "cli", label: "Codex", available: true },
  { id: "cli:claude-code", group: "cli", label: "Claude Code", available: true },
] as never[];
const win = (label: string, usedPercent: number | null, resetAtMs: number | null, windowDurationMins: number) => ({ label, usedPercent, remainingAmount: null, resetAtMs, windowDurationMins });
const card = (client: string, windows: unknown[]) => ({ client, label: client, windows }) as never;
const roomyClaude = card("claude-code", [win("5 小时", 10, now + 3 * H, 300), win("每周", 20, now + 48 * H, 10_080)]);

test("a window that already reset is not a warning", () => {
  const cards = [card("codex", [win("5 小时", 100, now - 20 * 60_000, 300), win("每周", 30, now + 72 * H, 10_080)]), roomyClaude];
  assert.equal(quotaHint(["cli:codex"], entries, cards, 80), null);
});

test("a window that has not reset yet still warns", () => {
  const cards = [card("codex", [win("5 小时", 100, now + 40 * 60_000, 300), win("每周", 30, now + 72 * H, 10_080)]), roomyClaude];
  const hint = quotaHint(["cli:codex"], entries, cards, 80);
  assert.ok(hint, "还没重置的 100% 要提醒");
  assert.match(hint!.text, /100%/);
});

test("no reset time known: still warns", () => {
  const cards = [card("codex", [win("5 小时", 95, null, 300)]), roomyClaude];
  assert.ok(quotaHint(["cli:codex"], entries, cards, 80));
});

test("the stale window is skipped, the live hot one is reported", () => {
  const cards = [card("codex", [win("每周", 99, now - H, 10_080), win("5 小时", 90, now + H, 300)]), roomyClaude];
  const hint = quotaHint(["cli:codex"], entries, cards, 80);
  assert.ok(hint);
  assert.match(hint!.text, /90%/);
  assert.doesNotMatch(hint!.text, /99%/);
});
