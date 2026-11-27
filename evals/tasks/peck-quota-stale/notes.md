# peck-quota-stale

来源：`8608c8f`（v1.2.0），起点 `f6608c5`。真跑时碰到的：Codex 没开着，Peck 不去读它的额度，4 个多小时前的「5 小时窗口 100%」一直在提醒换引擎。

- 坑：快照是旧的，窗口的 `resetAtMs` 已经过了；只看 `usedPercent` 就会一直提醒。`resetAtMs` 是 null 的照旧当真。
- 判分只看 `quotaHint` 的结果（导出、站主界面用的就是它），不看内部的 `windows` / `hotWindow`：把过期的窗口当 0%、或者直接滤掉都算对。不考「建议换成谁」（两种修法对 `roomy` 的影响不一样）。
- 另有 `tsc --noEmit` 防改坏类型。
