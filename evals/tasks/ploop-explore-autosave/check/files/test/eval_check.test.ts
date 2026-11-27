import { test } from "node:test";
import assert from "node:assert/strict";
import { openApp } from "../src/app.ts";
import { SettingsStore } from "../src/settings/store.ts";

function fakeTimer() {
  const every: number[] = [];
  return { every, timer: { every(ms: number) { every.push(ms); return () => {}; } } };
}

test("a saved 30 s interval is used after reopening", () => {
  const before = new SettingsStore({});
  before.set("autoSaveSeconds", 30);
  const disk = JSON.parse(JSON.stringify(before.dump()));
  const t = fakeTimer();
  openApp(disk, "", () => {}, t.timer);
  assert.equal(t.every[0], 30_000);
});

test("every multi-word key survives a round trip", () => {
  const s = new SettingsStore({});
  s.set("autoSaveSeconds", 45);
  s.set("maxHistory", 50);
  s.set("syncEnabled", true);
  s.set("fontSize", 18);
  const back = new SettingsStore(JSON.parse(JSON.stringify(s.dump())));
  assert.equal(back.get("autoSaveSeconds"), 45);
  assert.equal(back.get("maxHistory"), 50);
  assert.equal(back.get("syncEnabled"), true);
  assert.equal(back.get("fontSize"), 18);
});

test("changing the setting while open reschedules", () => {
  const t = fakeTimer();
  const app = openApp({ auto_save_seconds: 20 }, "", () => {}, t.timer);
  app.settings.set("autoSaveSeconds", 60);
  assert.deepEqual(t.every, [20_000, 60_000]);
});
