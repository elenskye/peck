# peck-codex-search-title

来源：`88b57f8`（v1.2.0），起点 `da2b99e`。真跑时碰到的：Codex 的 `webSearch` 开始那条 `query` 常是空的，搜完那条才有搜索词和 `action`（`search` / `openPage` / `findInPage`）；`gateway/convert/codex.rs` 在开始时就出了「搜网页 」这一步，完成时只出状态，界面上的标题一直是空的。

- 坑：标题只在 `tool_call.started` 里，界面（`agentView.ts`）同一个 callId 再来一条 started 会多出一步、前一步一直转圈；所以不能「开始出一条空的、完成时再出一条带标题的」。`action` 的几种形状起点里没有，提示里贴了日志。
- 判分：把事件转成 JSON 看（和界面收到的一样），每一步：`tool_call.started` 正好一条、`tool_call.completed` 在它后面；最后写出的标题是「读网页 …网址」「搜网页 …关键词」「在网页里找 …词」（`starts_with` + `contains`，不卡空格和截断）；开始时就有关键词的，喂开始那条时就出带关键词的 started。不卡出几条别的事件、`input` 里放什么。
- 能接受的别的修法：开始时空的先压着、完成时补出（参考答案）；或者开始照出、另加一种「更新标题」的事件（只要最后那条带 title 的事件对、started 只有一条，这里就算过，前端要跟着改，这里不查）。
- `protect` 只挡 `pnpm-lock.yaml`：CLAUDE.md 要求修 Bug 也升版本号。
