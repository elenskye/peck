# 当前交接

更新：2026-11-30。正式版 **v1.3.0**（已装，没推）；**v1.4.0** 在做：Phase 1–4 做完，engine-pdf `v1.0.0` 打了 tag、等你推（计划在 roadmap「Phase」）。

## 在做（1.4.0）

- **Phase 1 对照基线**：engine-pdf 改钉 engine-core `v0.5.0`（engine-pdf `20f0152`，`check.sh` 过）。旧 `read_pdf` 的输出（照原样跑它的 JXA）存在 engine-pdf 的 `local/runs/v1.0.0/peck-baseline/`：引擎样本 14 份 + `local/pdf` 10 份 + `local/scans` 8 份，共 399 页。
- **Phase 2 换读取**：`read_pdf` 和 JXA 删了，换成 engine-pdf 的 8 个只读工具（`pdf.rs` 只接线：读文件照 `read_file` 的边界、页图按窗口、附件落盘、进度推成这一步的输出、按停在下一页停）；子代理各类、ONE SHOT、Hook 名（都算 `Read`）、一批同时跑、`web_fetch` 拿到的 PDF 都跟着换；`ocr_pdf` 的拆页、数页改用引擎（Phase 3 整个换）。界面的步骤标题加了 PDF 那几种的英文（`agentView.ts`）。
- **对照结果**（引擎命令行，和 Peck 同一份工具包、不开 PDFium）：399 页里 398 页逐字一样；不一样的一页是 `garbled-synthetic.pdf`，旧版给了 26 个私用区乱码，引擎认出不可用、标「没有可用的完整文字」并附页图。旧版出图的 29 页里 26 页照样出图，3 页现在认成空白页不出图（照引擎 `decisions/0007`）；有文字层的页现在也附图（同一条，按窗口封顶）。坏文件、加密、不是 PDF 各有一句明确的错。`mixed` 的扫描页本机识别出字（不联网）。
- **Phase 3 换 Mathpix**：`ocr_pdf` 和 `gateway/mathpix.rs` 删了，换成引擎的 `pdf_mathpix_quote`（免费、本机，能同时跑）和 `pdf_mathpix`。识别照引擎的花钱规矩：先本机报价、照共用账本定要不要问，要问的弹卡片（只有 ALLOW、DENY），DENY 一个请求都不发；ONE SHOT、子代理要问的直接拒。账本正式版用所有 App 共用的那份，开发版、测试、`PECK_DATA_DIR` 记在 Peck 的数据目录下。模拟模式用引擎的 `FakeTransport::echo()`。
- **按停传到引擎**（Phase 3 顺手补的）：以前一批同时跑的只读工具、单独跑的读取都不看停止信号；现在读 PDF、Mathpix 按停后引擎在下一页停，那一步记「已停止」（110 页的测试 0.25 秒停下）。别的只读工具（读网页、读文件）照旧等它们自己完。
- **Phase 4（engine-pdf 1.0）**：引擎里转格式失败重试一次、改钉 engine-core `v0.5.0`、文档写明完全体（站主 11-30 定：不冻结接口，之后在使用中维护，总仓库 `decisions/0015`），全量回归和真跑 Mathpix 第 8 页（$0.005）都过，打了 tag `v1.0.0`（详见引擎的 `HANDOFF.md`）。Peck 照旧用 `[patch]` 指本机的引擎，编得过。
- **新依赖**：`engine-pdf`（git tag `v0.10.0`，开 `fake`；dev 再开 `samples`）。开发时 `Cargo.toml` 末尾的 `[patch."https://github.com/elenskye/engine-pdf"]` 指本机的 engine-pdf；Phase 5 改钉推上去的 `v1.0.0`、删掉这一段才能装正式版。
- 验过的：后端全量 389 个过（16 个要真跑的照例跳过；旧 Mathpix 客户端的真跑测试跟着删了），`pnpm check` 过；`?mock` 里 PDF 那一步的标题（Read docs/spec.pdf (p. 1–2)）、Mathpix 的花钱卡片（标题、「一次超过 $0.5」、只有 DENY / ALLOW）看过，控制台没报错。

## 没验的

- 正式版窗口里没点：Git Plan 多仓库的两行 recap、AUTO 下提交不弹卡片、WebKit 渲染；真中文输入法下的 `/` 弹层和占位、从访达拖图、`+` 的系统选窗。
- 真模型：PLOOP 在 AUTO 下自己 `git commit`、Git Plan 多仓库的问法、CLI 的多仓库提交；照不照五栏写交接摘要；动手和收尾的提醒只有假模型的测试。
- 进程清理只在 Claude Code 上真跑过，Codex、Muse、Grok 没有。
- Gemini 原生搜索、Vertex、百炼新加坡、Mathpix、通知横幅。
- 读 PDF（v1.4.0）：真模型还没用过 `pdf_*` 工具、真 Mathpix 没跑过（Phase 5 真跑）；正式版窗口里没读过 PDF、没见过花钱的卡片（`?mock` 里看过）。

## 留给站主的

- **push** 你做：v1.3.0 的提交都还没推。
- engine-web 的 `HANDOFF.md`「真跑」那段写着 Key 文件夹的路径（Peck 没用到 engine-web，这边只读）：要不要拿掉你定。
- **Git Plan UPDATE**：装着 1.1.0 的项目在项目设置 → PLUGINS 点 UPDATE 才换成新的 Skill 和问法；不点也能用。
- 任务 194 的记忆卡片（「Peck 给每条命令的 `$TMPDIR` 跑完就删」）还等你 SAVE / SKIP（没再查过）。
- **废纸篓**：装包换下来的旧 `Peck.app`，确认不要了自己清空。
- 仓库里没跟踪的 `.agents/skills`（Peck 认结构建的链接）：要不要提交你定。
- **Vertex**：要用先在终端跑 `gcloud auth application-default login`。

## 已知问题

| 问题 | 建议 |
| --- | --- |
| CLI 跑在它自己的沙箱里：Codex 的沙箱里 WebKit 起不来，截图、渲染要出沙箱，每次弹卡片 | 让它一个脚本截完 |
| Muse、Grok 读不到订阅余量，用完了只能等 429 | 记着 |
| 句中 `/` 按标题包含筛：空格后打路径（` /src`）时标题里正好有这几个字会弹，这时 ↵ 是插提示词 | Esc 关掉再 ↵ |
| 占位的跳法和撤销（见 design「插提示词」） | 用一阵看要不要 |
| App 一直开着、额度快照不变时，过了重置时间的提醒要等快照更新才消失 | 记着 |
| 关了轮数上限，一个任务（定时任务也是）能一直跑到每月花费上限才停 | 长任务前看一眼花费上限 |
| 在 Peck 里开发 Peck 时装不了正式版（换包会把自己换掉、签名要钥匙串） | 装包留给站主或 Claude Code，攒一批再装 |
| 真用完额度的 429 也会等满 5 次重发（约 2 分钟）才停 | 用一阵看要不要分开「限流」和「额度用完」 |
| 高危放宽后，项目里被 .gitignore 忽略的文件（`.env`、`node_modules`）用 `rm` 删了不问，任务前快照里也没有；`git clean -x` 照问 | 用一阵看要不要把删 `.env` 这类单独算高危 |
| 读文件的规则只按字面路径：临时目录里一个指向家目录的链接也算临时目录（EDIT / AUTO 下 `cat ~/...` 本来就不问，不算放宽） | 记着 |
| 命令的说明是模型写的，可能和命令对不上；CLI 里只有 Claude Code 带说明，别家卡片标题是命令第一行 | 卡片上点「看命令」看原文 |
| TRUST 卡片、Hook 卡片、没批过的命令：定时任务碰到会一直等 | 先手动发一次、点掉 |
| auditor 只读但不限在项目里，一组能跑十几轮 | 用一阵看要不要限死项目、少给轮数 |
| CLI 的花费是按价格表估的 API 价，不是订阅真花的钱；价格表里没有的模型记成未知（REFRESH 只刷新已有的，不加新模型） | 新模型出来补进 `defaults/prices.json` |
| 旧表 `api_calls`、`api_tasks`、`usage_calls`、`messages` 还在库里（几十行），删任务时那几行清理代码得留着（外键） | 要清就加一条迁移把四张表删掉 |
| 划文件只管文件工具和命令的沙箱：MCP 工具、主角色自己的命令管不到；`sed -i` 原地改划给它的单个文件会被沙箱拦 | 划文件夹，或用文件工具改 |
| 原地打转只认一模一样的调用和结果 | 用一阵再看 |
| Vertex 上的 Claude / Gemini 只有离线测试；Vertex 上的 Claude 没带 `block_binding` | 开了 GCP 项目再试 |
| 小窗打开的 0.2 秒动画里点下去会落到外面那层、把小窗关掉 | 记着 |
| 任务结束时认不出的 CLI 子进程：自己 `setsid` 当组长、又是系统自带程序（读不到记号）、父进程先退了的；被丢下的但工作目录不在 CLI 工作目录里的 | 真碰到再看 |
| 被丢下的进程按工作目录认：站主同时在别的终端里、同一个项目文件夹下用 `sh -c '… &'` 起的后台进程，任务结束时也会被停 | 记着 |
| 仓库的 Git 规则只认标题带 Git、commit、提交的那几节；写在别的标题下的认不到，就照 Git Plan | 规则放进这样的标题下 |
| AUTO 的提交沙箱放开了 `.git`（`config`、`hooks`、`info` 除外）：提交时仓库自己的 pre-commit 钩子也能写 `.git` | 记着 |
| 读 PDF 的工具从 1 个变成 8 个，每次请求的工具定义多了约 4 千字符（1–2 千 token，说明是引擎的中文原文） | 用一阵看要不要只在项目里有 PDF 时才给 |
| 加了密码的 PDF 读不了：Peck 不收 PDF 的密码 | 记着 |
| 进程里第一次本机识别（`pdf_ocr`、扫描页上的 `pdf_find`）要等识别模型加载 16–33 秒（系统的） | 记着 |
| 「还一处没改」按整个任务算（文件工具、派出去的 worker 和 member、和任务开头的快照比）：前几回合改过的，这一回合不再提醒；只改了其他文件夹的看不出动过，会多提醒一次 | 记着 |

## 视觉基线要补的

方案 `peck` 里还没有、现在取了沉静一边的样子（样式都在 `src/app.css`），要在方案里画、站主批、发新版本再同步。按位置：

- **顶栏和左栏**：收起左右栏的按钮和图标（`.top-side`、`.pk-i--side-*`）、`[ NOW ]`、PROJECTS 头上的钟和放大图标、全部项目页、归档图标和归档条、菜单栏「在跑 N 个」。
- **中栏**：任务头的轮数和子代理小片（`.task-round--warn`、`.task-agents`）、「Thinking…」行、recap（含收尾提交那一行、按段花费表）、任务板（`.board-*`）、独立工作区条、`[ MISSED ]` / `[ TRUST ]` / `[ SKILL ]` / `[ MEMORY ]` / `[ CONTEXT ]` 卡片、审批卡片的原因标签和「看命令」（`.agent-card-reason`、`.out-cmd`）、ASK 的页签和 Other（`.ask-tab`、`.ask-q`、`.agent-other`）、YOU 下面的小图小片和追加的那一行（`.you-*`）、附图放大（`.lightbox`）、`/compact` 那一行、读网页的网址行（`.web-*`）、中栏 15px 正文和 Body 字体。
- **输入框**：`/` 和 `@` 弹层（含 `/ 提示词` 一组 `.slash-row`）、没填的占位（`.cm-slot`）、↵、不带箭头的 `+`、`+` 附的小片（`.composer-upload`）、拖放虚线（`.composer.is-drop`）、上下文环和额度环（`.quota-ring`、`.is-stale`）、排着的话的小片。
- **右栏**：PROMPT 页签图标（`.pk-i--prompt`，占位）、提示词列表和小窗（`.prompt-*`、`.prompt-form`）、TERM 头上的 dev server 小片、FILES 的 ALL 和变暗的行（`.pk-row--dim`）。
- **设置和 QUOTA**：统一排法（`.set-scope`、`.set-line`、`.set-head`、`.field-unit`）、小窗（`.modal`）、插件卡片和像素图标（`.plug-*`）、记忆小窗（`.memo-*`）、MCP、AGENTS 和 SUBAGENTS 几块、进度条、额度页的环和读数（`.quota-rows`）、ⓘ 图标（占位）和弹层、代码配色 `--code-*`。

## 留意

- **visual-atelier 的权限**（2026-11-27 定）：这边的会话对 Atelier 有全部权限（本体也能直接改、照那边的规矩提交和打 tag），用到前先读它的 `CLAUDE.md`，只有改别的项目的方案、给 Atelier 加新功能先问，见 `CLAUDE.md`「边界」。
- **改用到的引擎**（2026-11-27 定）：Peck 用到的引擎（含间接用到的）可以直接改、照那边的规矩提交和打 tag，见 `CLAUDE.md`「边界」和总仓库 `personal-engine-studio/docs/decisions/0009`。
- Gemini 4 Carbon / Argon 12 月 1 日起涨价（Google 官网），到时在设置 → QUOTA 点 REFRESH。
- 测试项目 `projects/tester`、`moon-lab`、`gateway-smoke`、`git-plan-smoke`（git 仓库，收尾提交用）在 Peck 仓库外。
- 联网搜索的协议各家常变：出 400 先查 `gateway/search.rs` 和各家转换器，`live_web_search` 能单独真跑一家。

## 下一步

1. 你推 engine-pdf 的 `main` 和 tag `v1.0.0`（Peck 的提交也可以一起推）。
2. Phase 5：Peck 改钉 `v1.0.0`、删掉 `Cargo.toml` 末尾的 `[patch]`；正式版四个场景（Claude 接管电脑代验，装包时钥匙串框要你点）；升级测试、装正式版；起 Pith、Pomelo 两个会话。
