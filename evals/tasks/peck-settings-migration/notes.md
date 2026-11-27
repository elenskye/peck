# peck-settings-migration

来源：`65d9490`（v1.1.2），起点 `e36866c`。v1.1.2 去掉了 API 单干和接力，`loadSettings` 把旧设置换成 PLOOP。

- 坑一：主角色的候选顺序把旧 `ploop.build` / `relay.build` 排在了现在选着的单干模型（`pick: "api:…"`）前面，站主一升级主角色就变了。
- 坑二：只在 `seenSince` 没有时写回；v0.7 以后的设置都有 `seenSince`，换出来的 `subagents` 只在内存里，后端发任务读数据库里那份，看不到 worker / auditor 的模型。
- 判分：用 `@/lib/ipc` 的替身喂两种旧 JSON（v1.1.1 的 `ploop.build`+`review`+`delegate`+`subRounds`；更早的 `relay`+`presets`+`mode`），只看 `loadSettings` 的返回值和最后一次写回的 JSON 里的 `ploop.main`、`subagents.worker/auditor.model`、`seenSince`；写回后再读一遍要一样。另有两条护栏：选着 CLI 时主角色照旧取旧 PLOOP 实施的那个、新格式的设置不动（写不写回都行）。这几条也防「把旧设置迁移删掉」。
- 能接受：什么时候写回（每次都写、判断有没有旧字段、对比前后 JSON）都行，只要换过旧设置就写；写回的 JSON 里留不留旧字段不考。不考 `picks`。
- 另有 `tsc --noEmit` 防改坏类型。
