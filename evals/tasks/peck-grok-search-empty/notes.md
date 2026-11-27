# peck-grok-search-empty

来源：`e198b02`（v1.2.0），起点 `1b89b11`。真跑时碰到的：Grok 用 grep 确认「没有残留」，没搜到退出码是 1，`gateway/convert/acp.rs` 把「完成了但退出码不是 0」一律改成 Failed，整组标 FAIL。

- 坑：`tool_call_update` 的 `rawOutput` 形状（`type: "GrepSearch"`、`exit_code`）在起点的代码和夹具里都没有，所以提示里贴了一条日志；不能为了它把所有退出码 1 都放过（跑命令的退出码 1 是真失败），也不能把搜索的所有非 0 都放过（grep 的 2 是出错）。
- 判分：隐藏测试像 Grok 实际那样先发 `tool_call`（`kind: "search"` / `"execute"`），再发完成的 `tool_call_update`，只看那一步 `tool_call.completed` 的状态：GrepSearch 退出码 1 → Ok，0 → Ok，2 → Failed；Bash 退出码 1 → Failed。
- 能接受的别的修法：按 `rawOutput.type` 认、按开始时记下的种类（search）认、两个都看都行；改在 `tool_update` 里还是另写一个函数不限。只改前端（整组怎么算 FAIL）不算：事件里那一步还是 failed，别处（recap、导出）照样当失败。
- pass_to_pass：`acp::tests::`（夹具回放、审批、diff）。
- `protect` 只挡 `pnpm-lock.yaml`：Peck 的 CLAUDE.md 要求修 Bug 也升版本号（`package.json`、`tauri.conf.json`、`Cargo.toml`、`Cargo.lock` 一起改），挡了会冤枉照规矩做的。
