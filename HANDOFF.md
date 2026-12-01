# 当前交接

更新：2026-12-01。**v1.4.2 做完，正式版还是 v1.4.1**：engine-pdf 改钉 `v1.0.2`（碎成一两个字一行的文字层，见 `docs/roadmap.md`「现在」），Peck 的代码没改；在 engine-pdf 的会话里做（站主 12-01 让引擎修好后直接改钉三家）。引擎的 `v1.0.2` 还没推：`src-tauri/Cargo.toml` 的两行还写 `v1.0.1`，下面加了 `[patch]` 指本机的 engine-pdf，`Cargo.lock` 跟着换。**等推**：站主推了 engine-pdf 的 tag 以后，两行改钉 `v1.0.2`、拿掉 `[patch]`，再照 `docs/testing.md`「更新正式版」装 1.4.2（说一声，Claude 来做）。后端全量 391 个过（16 个要真跑的照例跳过），`pnpm check`、`pnpm build` 过；碎行的判断和工具结果由引擎的测试管（Peck 这边不开 `pdfium`，走「当扫描页」那条）。下面「这一版」说的是 1.4.0。

> 规则更新（2026-12-01，在总仓库的会话里改的）：`CLAUDE.md`「开工前」「边界」加了「引擎的会话来改 Peck」和「统一钉最新版本」（总仓库 `docs/decisions/0017`）。代码没动，正式版仍是 v1.4.1；现在钉的 engine-pdf v1.0.1 是最新。

## 这一版（1.4.0）

- **读 PDF 换成 engine-pdf**（`harness/tools/pdf.rs` 只接线）：`read_pdf`、`ocr_pdf`、JXA、`gateway/mathpix.rs` 都删了，换成引擎的 8 个只读工具和 `pdf_mathpix_quote`、`pdf_mathpix`，工具名、说明（中文原文）、结果都是引擎的。读文件照 `read_file` 的边界，只读普通文件、不超过 1 GB、开头要有 `%PDF`；页图只给能看图的模型、张数按窗口、固定 JPEG 长边 1568；长页全文、表格这类附件落盘、结果里换成路径；进度推成这一步的输出。钉 engine-pdf `v1.0.0`（开 `fake`；dev 再开 `samples`）。
- **Mathpix 照引擎的花钱规矩**：先本机报价、照所有 App 共用的账本定要不要问（一次超过 $0.5、算不出、或 24 小时合计超过 $5），要问的弹卡片（只有 ALLOW、DENY），DENY 一个请求都不发；ONE SHOT、子代理要问的直接拒。一次只跑一个（几个子代理同时调时，后一个照前一个记上的账判断）。结果里放全文（最多 100KB），Mathpix 那边没删成的写一句。正式版用共用账本，开发版、`PECK_DATA_DIR` 记在 Peck 的数据目录下，测试不看账本。
- **按停传到引擎**：读 PDF、Mathpix 跑着时、或在这一步的 Hook 卡片上按停，引擎在下一页停、不再上传，那一步记「已停止」。别的只读工具（读网页、读文件）照旧等它们自己完。
- **对照**（Phase 1、2，引擎命令行对旧 JXA）：399 页里 398 页逐字一样；不同的一页旧版给乱码、引擎标没有可用文字并附页图。旧版出图的扫描页新版照样出图，空白页不出；有文字层的页现在也附图（引擎 `decisions/0007`，按窗口封顶）。
- **两份只读审查**（Rust、前端）找到的都修了：Hook 卡片上按停后 Mathpix 照样上传（加了测试，没修时这个测试会失败）、Mathpix 那边没删成没提示、读文件不查类型和大小（命名管道会卡死）、页图能要 PNG 和 4096 像素、几个子代理同时识别能越过 24 小时 $5、识别结果只有每页摘要、`?mock` 里 Mathpix 卡片 DENY 后的话、「（第…页）」的英文替换太宽。
- **正式版验收**（Claude 接管电脑，DeepSeek V4.1 Flash，任务 198–200，`tester` 项目的 `pdf/`）：读 `mixed` 第 1–5 页和一篇 8 页的知网论文，回答按物理页引用（第 1 页内容提要、第 2 页研究假设），附了页图（`mixed` 4 张、空白页不附），模型对照页图指出本机识别丢了「的」；扫描页 `pdf_ocr` 出字、空白页标空白；110 页全选识别弹卡片「第 1–110 页 · $0.550」「一次超过 $0.5」、只有 DENY / ALLOW，点 DENY 后什么都没上传、账本没有新内容；第 8 页 $0.005 不弹卡片直接识别、结果标第 8 页、共用账本记成 Peck；坏文件、加密文件各一句看得懂的提示；采样 3 分钟，读 PDF 时 Peck 没起 `osascript`。断网那条站主 11-30 定不测。主角色验完换回了 Claude Opus 5.5（XHIGH）。
- **Phase 6**（Pith、Pomelo 各自的会话，Claude 接管电脑代验）：Pith 1.2.1 扫描论文第 12 页的引用点回阅读器落在 12 / 15；Pomelo 1.2.1 引擎清单 v0.8.0 五条都过（① 验出点引用不画那一页，Pomelo 修了重验）。本会话核对了两边的报告和钉的 tag。
- 验过的：后端全量 391 个过（16 个要真跑的照例跳过），`pnpm check`、`pnpm build` 过；升级测试过（schema 12 不变，任务、事件、对话行数一样）；`otool -L` 看到链着 PDFKit、Vision。

## 没验的

- 正式版窗口里没点：Git Plan 多仓库的两行 recap、AUTO 下提交不弹卡片、WebKit 渲染；真中文输入法下的 `/` 弹层和占位、从访达拖图、`+` 的系统选窗。
- 真模型：PLOOP 在 AUTO 下自己 `git commit`、Git Plan 多仓库的问法、CLI 的多仓库提交；照不照五栏写交接摘要；动手和收尾的提醒只有假模型的测试。
- 进程清理只在 Claude Code 上真跑过，Codex、Muse、Grok 没有。
- Gemini 原生搜索、Vertex、百炼新加坡、通知横幅。
- 读 PDF（v1.4.0）：只用 DeepSeek V4.1 Flash 真跑过；子代理碰到要问的 Mathpix、定时任务碰到 Mathpix 卡片、按停在真窗口里，都只有测试。

## 留给站主的

- **钥匙串**：1.4.1 是新装的包，第一次打开 Peck 可能连着弹几个钥匙串框（每个 Key 一个），要你输密码。
- **push** 你做：先推 engine-pdf `main` 和 tag `v1.0.2`，再推 Peck、Pith、Pomelo（各自没推的提交见它们的 HANDOFF）。
- `projects/tester/pdf/` 是这次验收用的五份 PDF（含一篇知网论文的副本），你想在正式版里自己过一眼可以用；不要了直接删。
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
| 读 PDF 的引擎在 Peck 进程里调 PDFKit：坏的或恶意的 PDF 让 PDFKit 崩掉时整个 App 跟着崩（以前 JXA 在子进程里） | 真碰到再看 |
| 加了密码的 PDF：引擎让模型「请用户提供打开密码」，可 Peck 没有交密码的地方 | 读不了，让站主自己导出无密码副本 |
| 项目 Hook 的 matcher 写成 `read_pdf`、`ocr_pdf` 的不再匹配（映射成 `Read` 的还能用）；`tool_input` 里是 `file` 不是 `path` | 改 matcher |
| Mathpix 的公式现在是 `\( \)`、`\[ \]`（Mathpix 默认），以前是 `$`、`$$` | 模型都认得 |
| 定时任务碰到要问的 Mathpix 会停在卡片上等人点 | 先手动发一次 |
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

v1.4.2 做完，等站主推 engine-pdf 的 `v1.0.2` 再换回钉 tag、更新正式版（见开头）。Peck、Pith、Pomelo 都钉 engine-pdf `v1.0.2`（本机 `[patch]`）。下一个版本没定，候选见 roadmap「之后要做的」。
