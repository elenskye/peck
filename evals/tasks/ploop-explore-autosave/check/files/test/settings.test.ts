import { test } from "node:test";
import assert from "node:assert/strict";
import { SettingsStore } from "../src/settings/store.ts";

test("old dark_mode becomes theme, out of range is clamped", () => {
  const s = new SettingsStore({ dark_mode: true, font: 99 });
  assert.equal(s.get("theme"), "dark");
  assert.equal(s.get("fontSize"), 32);
});

test("dump writes snake keys", () => {
  const s = new SettingsStore({});
  s.set("spellCheck", false);
  assert.equal(s.dump().spell_check, false);
});
