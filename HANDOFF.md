# 当前交接

更新：2026-12-01。正式版 **v1.4.3**（12-01 装，没推；装完清了 `src-tauri/target/release`，腾出 1.7 GB）：API 模型每次请求的输出上限换成官方最大（含思考），轮数、子代理、读网页的上限一起放开（见 `docs/roadmap.md`「现在」）。钉 engine-pdf `v1.0.2`。

## 这一版（1.4.3）

- **输出上限**：主角色、子代理、ONE SHOT 每次请求带模型的最大输出（以前写死 32,000，不知道的 8,192）；窗口放不下「估的提示 + 输出」时才少给（留 2%，最少 4096）。压缩写摘要、收尾 Hook 那一问照旧。请求本来都是流式的。上下文不截断；各家要用满窗口都不用另开请求头或参数（Anthropic 的 1M 默认就开）。
- **以后加的模型**：`scripts/models-snapshot.mjs` 先看 `OFFICIAL`（查过官方文档、带出处），没有就用 models.dev 报的，再没有照同一系列推断（`maxOutputFrom: inferred`）。设置 → QUOTA 的 REFRESH 顺带刷新不是 `official` 的上限（现在目录里全是 `official`，所以暂时不会动）。
- **分档价**：价格表和账本本来就按单次请求的提示大小换档，这次逐家对过官方：Haiku 5.5 超过 10 万、OpenAI 四个超过 27.2 万（整个请求换档）、Qwen3.7 Plus 超过 25.6 万、DeepSeek 按高峰 / 空闲，都对；Gemini、Vertex 上的 Claude Opus / Sonnet 不分档。内置价格表里 Gemini 4 Carbon / Argon 换成 12-01 起的 $4 / $20 / 缓存 $0.20。
- **放开的上限**：任务默认 100 轮（以前 40）、ONE SHOT 24（12）、子代理 48（24）、member 80（40）；一句话最多派 24 个子代理（12）；读网页一页放 32–128 KB（按窗口，100 万约 125 KB；以前固定 32），网页上的 PDF 读前 50 页（20）。迁移 `0013` 把存着的还等于旧默认的轮数跟着升：你的正式设置里只有 ONE SHOT 会从 12 变 24，任务 400 轮、worker 72、member 36 是你改过的，不动（拿正式库的克隆试过）。
- **月上限**：照你定的不加「最坏情况」检查，照旧到了上限才停。
- **文档精简**：roadmap 只留当前版本（v1.4.0 做完的 Phase 表、旧账本删了），design / architecture 里和代码对不上的改了（`ocr_pdf`、Hook 的 `Read` 对应、默认轮数、时区读法、备份名），README 压短，重复的改成「见 …」。
- **代码清理**（只读子代理列清单、逐条核对）：删了接力时代的「步骤」（`flow.rs`、`steps` 表、`runs.plan`、事件日志的 `step_id`，迁移 `0014`，快照名改用任务号）；`AgentCaps` 只留有人读的 `steer`、`resume`；`TokenUsage` 的两个上下文字段、额度卡 7 个只写不读的字段、`diff.updated` 事件（连同只为它的 diff 拆分）、模型列表的 `testedVersion`（录夹具的 CLI 版本挪进 `convert/mod.rs` 的 `fixtures` 注释）、`EngineSpec.protocol`、撤销的 `changed_since`、几份没人读的夹具；去颜色码、「总是允许」、静默请求、发任务收尾、图长边 1568 各合成一份。没动的：三家 JSON-RPC 循环、截断帮手（字节和字符混着，收益小）、金额格式化（会改显示）、高危判断里重复的引号处理。
- 验过的：后端全量 394 个过（16 个要真跑的照例跳过）；`pnpm check`、`pnpm build` 过；`?mock` 里设置 → GENERAL、AGENTS 的默认轮数，QUOTA 的 REFRESH 提示和额度卡，发一个任务、两张卡片、STOP 收尾。升级测试（正式库的克隆用新程序开一次）：schema 12 → 14、先备份了 `before-v14`，任务 45、事件 61,087、对话 17、记忆 2 都没少，`steps` 表和 `runs.plan` 没了。

### 每个模型的最大输出

全是官方文档写的（没有推断的），2026-12-01 查。

| 模型 | 最大输出（含思考） | 出处 |
| --- | ---: | --- |
| Claude Fable 5.2、Opus 5.5、Sonnet 5.5、Haiku 5.5 | 128,000 | platform.claude.com/docs/en/about-claude/models/overview |
| GPT-6.1 Sol、GPT-6.1 Terra、GPT-6 Astra、GPT-6 Luna | 128,000 | developers.openai.com/api/docs/models/〈模型〉 |
| DeepSeek V4 Pro、V4.1 Flash（`deepseek-flash`） | 393,216 | api-docs.deepseek.com/zh-cn/quick_start/pricing |
| Qwen4 Max | 131,072；开思考 262,144 | help.aliyun.com/zh/model-studio/qwen4-max |
| Qwen3.8 Max、Qwen3.8 Flash | 131,072 | help.aliyun.com/zh/model-studio/qwen3-8-max、qwen3-8-flash |
| Qwen3.7 Plus | 131,072（清单以前写 64,000）；思维链另算，最多 262,144 | help.aliyun.com/zh/model-studio/qwen3-7-plus |
| Gemini 4 Carbon、Gemini 4 Argon | 65,536（以前 32,768） | aistudio.google.com/docs/models/〈模型〉 |
| Gemini 3.8 Flash、Gemini 3.5 Flash Lite | 65,536 | aistudio.google.com/docs/models/〈模型〉 |
| Vertex 上的 Claude Opus / Sonnet / Haiku 5.5 | 128,000 | docs.cloud.google.com/gemini-enterprise-agent-platform/models/partner-models/claude/〈模型〉 |
| Vertex 上的 Gemini 4 Carbon | 65,536 | docs.cloud.google.com/gemini-enterprise-agent-platform/models/guides/gemini-4-carbon |
| Vertex 上的 Gemini 3.8 Flash | 65,536 | docs.cloud.google.com/gemini-enterprise-agent-platform/models/gemini/3-8-flash |

- Gemini 4 的 65,536 是一次流式请求的上限；long decode 你定了这一版不做，见 roadmap「之后要做的」。
- 思考：Anthropic、OpenAI、DeepSeek、Gemini、Qwen4 Max、Qwen3.8 的上限都含思考；Qwen3.7 Plus 的 `max_output_tokens` 只管回复。

## 没验的

- 新的输出上限没真跑：只有假模型的测试看请求里带的数（Opus 128,000、DeepSeek 393,216、Qwen4 Max 开 / 不开思考 262,144 / 131,072）。
- 正式版窗口里没点：Git Plan 多仓库的两行 recap、AUTO 下提交不弹卡片、WebKit 渲染；真中文输入法下的 `/` 弹层和占位、从访达拖图、`+` 的系统选窗。
- 真模型：PLOOP 在 AUTO 下自己 `git commit`、Git Plan 多仓库的问法、CLI 的多仓库提交；照不照五栏写交接摘要；动手和收尾的提醒只有假模型的测试。
- 进程清理只在 Claude Code 上真跑过，Codex、Muse、Grok 没有；收尾提交只在 Codex 上真跑过。
- 快照回退、定时任务在真 CLI 上没走过（只有假模型和假 MCP 客户端的测试）。
- Gemini 原生搜索、Vertex、百炼新加坡、通知横幅。
- 读 PDF：只用 DeepSeek V4.1 Flash 真跑过；子代理碰到要问的 Mathpix、定时任务碰到 Mathpix 卡片、按停在真窗口里，都只有测试。

## 留给站主的

- **push** 你做：这一轮 Peck 的提交。
- **钥匙串**：新装的包第一次打开可能连着弹几个钥匙串框（每个 Key 一个），要你输密码。
- **REFRESH 先别点**：models.dev 上 Gemini 4 Carbon / Argon 还是旧价 $2 / $10，点了会盖掉内置的新价；要点的话点完在价格表里把这两行改回 $4 / $20。
- `projects/tester/pdf/` 是 v1.4.0 验收用的五份 PDF（含一篇知网论文的副本），不要了直接删。
- engine-web 的 `HANDOFF.md`「真跑」那段写着 Key 文件夹的路径（Peck 没用到 engine-web，这边只读）：要不要拿掉你定。
- **Git Plan UPDATE**：装着 1.1.0 的项目在项目设置 → PLUGINS 点 UPDATE 才换成新的 Skill 和问法；不点也能用。
- 任务 194 的记忆卡片（「Peck 给每条命令的 `$TMPDIR` 跑完就删」）还等你 SAVE / SKIP（没再查过）。
- **废纸篓**：装包换下来的旧 `Peck.app`，确认不要了自己清空。
- 仓库里没跟踪的 `.agents/skills`（Peck 认结构建的链接）：要不要提交你定。
- **Vertex**：要用先在终端跑 `gcloud auth application-default login`。

## 已知问题

| 问题 | 建议 |
| --- | --- |
| 输出上限放大后，一次请求写满最多花：Fable 5.2 约 $5.12、Opus 5.5 约 $2.56；月上限只在发下一次之前看，最后一次能超出这么多 | 记着 |
| 百炼的 Responses 接口输入超过窗口约 80% 时自己截掉（官方说的，不报错）；Peck 到 80% 才压缩，同一轮里涨过去的那次可能被截 | 用一阵看要不要给百炼早点压 |
| OpenAI 四个实际最多收 922K 输入（窗口减最大输出）；压缩完还在 92–95% 之间时会 400 | 真碰到再看 |
| 计价页上 Qwen3.7 Plus 别名限时 8 折，价格表按原价记（多估一点） | 记着 |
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
| TRUST 卡片、Hook 卡片、没批过的命令、要问的 Mathpix：定时任务碰到会一直等 | 先手动发一次、点掉 |
| auditor 只读但不限在项目里，一组能跑十几轮 | 用一阵看要不要限死项目、少给轮数 |
| CLI 的花费是按价格表估的 API 价，不是订阅真花的钱；价格表里没有的模型记成未知（REFRESH 只刷新已有的，不加新模型） | 新模型出来补进 `defaults/prices.json` |
| 旧表 `api_calls`、`api_tasks`、`usage_calls`、`messages` 还在库里（几十行），删任务时那几行清理代码得留着（外键） | 要清就加一条迁移把四张表删掉 |
| 划文件只管文件工具和命令的沙箱：MCP 工具、主角色自己的命令管不到；`sed -i` 原地改划给它的单个文件会被沙箱拦 | 划文件夹，或用文件工具改 |
| 原地打转只认一模一样的调用和结果 | 用一阵再看 |
| Vertex 上的 Claude / Gemini 只有离线测试；Vertex 上的 Claude 没带 `block_binding`；Google 的页面上模型名不带 `@default` | 开了 GCP 项目再试 |
| 小窗打开的 0.2 秒动画里点下去会落到外面那层、把小窗关掉 | 记着 |
| 任务结束时认不出的 CLI 子进程：自己 `setsid` 当组长、又是系统自带程序（读不到记号）、父进程先退了的；被丢下的但工作目录不在 CLI 工作目录里的 | 真碰到再看 |
| 被丢下的进程按工作目录认：站主同时在别的终端里、同一个项目文件夹下用 `sh -c '… &'` 起的后台进程，任务结束时也会被停 | 记着 |
| 仓库的 Git 规则只认标题带 Git、commit、提交的那几节；写在别的标题下的认不到，就照 Git Plan | 规则放进这样的标题下 |
| AUTO 的提交沙箱放开了 `.git`（`config`、`hooks`、`info` 除外）：提交时仓库自己的 pre-commit 钩子也能写 `.git` | 记着 |
| 读 PDF 的工具有 8 个，每次请求的工具定义多约 4 千字符（1–2 千 token，说明是引擎的中文原文） | 用一阵看要不要只在项目里有 PDF 时才给 |
| 加了密码的 PDF 读不了：Peck 不收 PDF 的密码，引擎却让模型「请用户提供打开密码」 | 让站主自己导出无密码副本 |
| 进程里第一次本机识别（`pdf_ocr`、扫描页上的 `pdf_find`）要等识别模型加载 16–33 秒（系统的） | 记着 |
| 读 PDF 的引擎在 Peck 进程里调 PDFKit：坏的或恶意的 PDF 让 PDFKit 崩掉时整个 App 跟着崩 | 真碰到再看 |
| 项目 Hook 的 matcher 写成旧的 `read_pdf`、`ocr_pdf` 不再匹配（映射成 `Read` 的还能用）；`tool_input` 里是 `file` 不是 `path` | 改 matcher |
| 「还一处没改」按整个任务算（文件工具、派出去的 worker 和 member、和任务开头的快照比）：前几回合改过的，这一回合不再提醒；只改了其他文件夹的看不出动过，会多提醒一次 | 记着 |

## 视觉基线要补的

方案 `peck` 里还没有、现在取了沉静一边的样子（样式都在 `src/app.css`），要在方案里画、站主批、发新版本再同步。按位置：

- **顶栏和左栏**：收起左右栏的按钮和图标（`.top-side`、`.pk-i--side-*`）、`[ NOW ]`、PROJECTS 头上的钟和放大图标、全部项目页、归档图标和归档条、菜单栏「在跑 N 个」。
- **中栏**：任务头的轮数和子代理小片（`.task-round--warn`、`.task-agents`）、「Thinking…」行、recap（含收尾提交那一行、按段花费表）、任务板（`.board-*`）、独立工作区条、`[ MISSED ]` / `[ TRUST ]` / `[ SKILL ]` / `[ MEMORY ]` / `[ CONTEXT ]` 卡片、审批卡片的原因标签和「看命令」（`.agent-card-reason`、`.out-cmd`）、ASK 的页签和 Other（`.ask-tab`、`.ask-q`、`.agent-other`）、YOU 下面的小图小片和追加的那一行（`.you-*`）、附图放大（`.lightbox`）、`/compact` 那一行、读网页的网址行（`.web-*`）、中栏 15px 正文和 Body 字体。
- **输入框**：`/` 和 `@` 弹层（含 `/ 提示词` 一组 `.slash-row`）、没填的占位（`.cm-slot`）、↵、不带箭头的 `+`、`+` 附的小片（`.composer-upload`）、拖放虚线（`.composer.is-drop`）、上下文环和额度环（`.quota-ring`、`.is-stale`）、排着的话的小片。
- **右栏**：PROMPT 页签图标（`.pk-i--prompt`，占位）、提示词列表和小窗（`.prompt-*`、`.prompt-form`）、TERM 头上的 dev server 小片、FILES 的 ALL 和变暗的行（`.pk-row--dim`）。
- **设置和 QUOTA**：统一排法（`.set-scope`、`.set-line`、`.set-head`、`.field-unit`）、小窗（`.modal`）、插件卡片和像素图标（`.plug-*`）、记忆小窗（`.memo-*`）、MCP、AGENTS 和 SUBAGENTS 几块、进度条、额度页的环和读数（`.quota-rows`）、ⓘ 图标（占位）和弹层、代码配色 `--code-*`。

## 留意

- Gemini 3.8 Flash 2027-01-01 起涨价（$1.50 / $7.50 / 缓存 $0.15，Google 官网），到时改价格表。
- 测试项目 `projects/tester`、`moon-lab`、`gateway-smoke`、`git-plan-smoke`（git 仓库，收尾提交用）在 Peck 仓库外。
- 联网搜索的协议各家常变：出 400 先查 `gateway/search.rs` 和各家转换器，`live_web_search` 能单独真跑一家。

## 下一步

v1.4.3 做完、装了正式版。下一个版本没定，候选见 roadmap「之后要做的」。
