import { test } from "node:test";
import assert from "node:assert/strict";
import { product, search } from "../src/catalog.ts";

test("find by id and search by name", () => {
  assert.equal(product("cup").name, "白瓷杯");
  assert.deepEqual(search("茶").map((p) => p.id), ["tea", "mat"]);
  assert.deepEqual(search("  "), []);
});
