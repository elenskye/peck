# 开发路线

## 现在

**v1.4.3**（2026-12-01）：API 模型每次请求的输出上限从写死的 32,000 换成各家官方文档写的最大输出（含思考，每个模型的值和出处见 HANDOFF），窗口放不下「提示 + 输出」时才少给；以后加的模型按「官方表 → models.dev → 同系列推断」定，REFRESH 顺带刷新没查过官方的。轮数默认放开（任务 100、ONE SHOT 24、子代理 48、member 80），一句话最多派 24 个子代理，读网页一页按窗口放 32–128 KB、PDF 读前 50 页。Gemini 4 Carbon / Argon 价格换成 12-01 起的官方价。

**v1.4.2**（2026-12-01）：engine-pdf 改钉 `v1.0.2`：Notion、网页打印成的 PDF 文字层碎成一两个字一行，引擎认得出了。Peck 不开 `pdfium`，这种页 `pdf_read` 交回原样的碎行、提示用 `pdf_ocr`（带 `ocr: true` 就直接识别），`pdf_find` 识别整页再找；Peck 的代码没改。

**v1.4.1**（2026-11-30）：engine-pdf 改钉 `v1.0.1`（1.0 之后的维护版）：读 PDF 遇到扫描页上只盖了几行字、或本机识别不太准的页，工具结果多一句提示，让模型换用 `pdf_ocr` 或 `pdf_mathpix`；Peck 的代码没改。

**v1.4.0**（2026-11-30）：Peck Loop 读 PDF 和 Mathpix 换成共用引擎 engine-pdf `v1.0.0` 的工具包（8 个只读工具 + `pdf_mathpix_quote`、`pdf_mathpix`），Mathpix 照引擎的花钱规矩弹卡片；读 PDF、Mathpix 按停传到引擎；engine-pdf 跟着收成 1.0 完全体，Pith 1.2.1、Pomelo 1.2.1 也改钉了 `v1.0.0`、验收过（Phase 6）。

## 定位

Peck 是只为站主、只在站主这台 Mac 上跑的个人 **Harness**：包在模型外面的那一层——把各家模型和 CLI 接进来（Model Gateway）、给模型手脚（工具箱）、管它看到什么和记住什么（上下文）、每个任务前后存快照、把这一切摆给站主看（界面）。能在对话里说清楚的事不做成界面：反悔、定时任务、起 dev server、改完跑什么测试都交给模型。不考虑多用户、跨平台、团队，放开用 macOS 本机的能力。不跑本地模型、不做云同步。

- **Peck Loop：Peck 深度参与**。通过 Gateway 调任何 API 模型，带自己的工具箱、上下文管理和联网搜索；PLOOP 是它的工作方式（主角色 + 子代理）。优化的重点在这里。
- **CLI 引擎：Peck 只当外壳**。Claude Code、Codex、Muse、Grok 整包干，Peck 用它们官方的原生接口显示每一步、替它们审批、记花费，不把它们放进工作流；CLI 之间交接靠换引擎接着发一句或 `/review`。
- **视觉**照 `src/vendor/peck/`；新图标、新组件先在方案里画，同步办法见 architecture「视觉、打包和签名」。

## Phase

分 Phase 的版本（`1.x.0`、`2.0.0`）开工前在这里写表，站主看过再做。只做表里写的，不扩；状态只在「状态」列，四种：`未开始`、`进行中`、`等站主批`、`完成`；一个 Phase 做完改状态、提交。一个版本做完，表换成下一个版本的。

**v1.4.0：Peck Loop 的 PDF 改用 engine-pdf，engine-pdf 跟着收成 1.0 完成体。** 引擎那边的计划只写在这里（engine-pdf `ROADMAP.md` 指过来）。站主定的：

- **范围**（2026-11-27 定，11-29 确认不加）：主角色、子代理、ONE SHOT 的 `read_pdf`、`ocr_pdf` 换成引擎的 8 个只读工具（`pdf_info`、`pdf_read`、`pdf_render`、`pdf_ocr`、`pdf_find`、`pdf_outline`、`pdf_annotations`、`pdf_fields`）加 `pdf_mathpix_quote`、`pdf_mathpix`。工具名、说明、结果都用引擎的原文（说明是中文，不覆盖）。不开 PDFium；CLI 不挂、改文件的 PDF 工具不给、右栏的 PDF 预览不换。
- **页图**：`pdf_read` 的 `max_images` 填 `image_budget`（每 5 万 token 一张）。
- **Mathpix** 照引擎的花钱规矩：一次超过 $0.5、算不出、或所有 App 24 小时合计超过 $5 才弹卡片；子代理碰到要问的直接拒，让它交给主角色。
- **engine-pdf 1.0**（11-29、11-30）：1.0 是完全体，只在文档里写明开发状态结束、之后在使用中维护，不冻结接口；engine-core 不跟着出 1.0，engine-pdf 1.x 钉 engine-core 0.5.x（总仓库 `decisions/0015`）。1.0 之前只修一条：Mathpix 转格式偶尔转不出来时引擎自己重试一次（转格式不扣费，站主 11-30 在 Mathpix 后台看过）；盖字的扫描页（JSTOR）留作已知问题。改已有接口的照旧先问。
- **Pith、Pomelo**（11-29）：`v1.0.0` 推上去以后各开一个会话，在它们自己的仓库升补丁版、钉 `v1.0.0`、回归、装正式版。
- **谁做、怎么验**（11-29）：Claude Code 直接改 Peck 和引擎；正式版窗口里的验收 Claude 接管电脑代验，站主最后过一眼。不跑评测（`CLAUDE.md`「不做评测」），对照只比读出来的字和页图。

| Phase | 谁来做 | 内容 | 验收 | 状态 |
| --- | --- | --- | --- | --- |
| 1 对照基线 | Claude Code | engine-pdf 改钉 engine-core `v0.5.0`。换之前用旧的 `read_pdf` 读引擎 `samples` 生成的全部样本和 `local/pdf` 的真实 PDF，记下每页的文字、哪几页出图、出错时的说法；`web_fetch` 拿到 PDF 的输出也记一份。存 engine-pdf 的 `local/runs/v1.0.0/`，不进 Git | 对照数据在案；engine-pdf `check.sh` 过 | 完成 |
| 2 换读取 | Claude Code | `Cargo.toml` 依赖 engine-pdf（开发时 `[patch]` 指本机，dev 开 `samples`、`fake`）；`toolkit_with_mathpix` 注册 8 个只读工具。`Ctx`：`Files` 照 Peck 原来读文件的边界、加这次的附件，`Cancel` 接 STOP，`Progress` 进任务事件，页图附件给能看图的模型，长文字照旧落 spill。主角色、各类子代理、ONE SHOT 的工具表，一批同时跑、Hook 的名字、只读权限跟着换；`web_fetch` 拿到的 PDF 用引擎的 `read`。删 JXA、`read_pdf` 和它们的测试 | 和 Phase 1 对照：每页文字、出图的页一致（不一致的逐条写原因）；页码是物理页；扫描页断网 `pdf_ocr` 出字；读 PDF 不再起 `osascript`；`pnpm check`、改到的后端模块、`?mock` | 完成 |
| 3 换 Mathpix | Claude Code | `pdf_mathpix_quote`、`pdf_mathpix`：TOOL KEYS 填了 Mathpix 才给（模拟模式也给），`Keys` 交 App ID、App Key。`prepare` 说要问时弹审批卡片（第几页、预计费用、为什么问），同意了才 `run`。交回的 `Usage` 照旧进任务花费和月花费上限；账本只由引擎记（正式版用共用账本、App 名 Peck，开发版和测试用 `Ledger::At`）。模拟模式注入 `FakeTransport::echo()`；删 `gateway/mathpix.rs` | 测试：拒绝零请求、只上传选中的页、结果标原页码、失败也记费、子代理不弹卡片；`?mock` 看卡片 | 完成 |
| 4 engine-pdf 1.0 | Claude Code（在 engine-pdf 仓库，照它的规矩） | `mathpix::convert` 转不出来时重试一次；只读查三家没有留下自己的 PDF 实现。全量回归：`check.sh` 三种配置、`local/checks/` 的真实文件核对、Mathpix 真跑样本第 8 页。终端跑 `engine-pdf tools`、`call`，代验 v0.7.0 那条。文档定稿：README、design、toolkit、CHANGELOG「v1.0.0」写清 App 升级要改什么。打 tag `v1.0.0` | `check.sh` 过；真实文件核对和以前一样；tag 打了，**等站主推 engine-pdf 的 `main` 和 `v1.0.0`** | 完成 |
| 5 验收、收尾 | Claude Code（接管电脑） | Peck 改钉 `v1.0.0`、去掉 `[patch]`；正式版里过下面四个场景；升级测试、装正式版；Peck 和 engine-pdf 的文档、HANDOFF；起 Pith、Pomelo 两个会话 | 四个场景都过；真跑在授权内、记了账 | 完成 |
| 6 完全体 | Pith、Pomelo 各自的会话，本会话汇总 | 两边升补丁版、钉 `v1.0.0`（Pomelo 删掉自己的转格式重试）、回归、装正式版、代验各自那几条（两个会话错开用电脑）。回报后核对，engine-pdf 的用户验收清单全勾、版本表 v1.0.0 改成完成，总仓库 README、ROADMAP 跟着改 | 三家都钉 `v1.0.0`、正式版装好、清单全勾 | 完成 |

Phase 5 的四个场景（正式版窗口）：

1. DeepSeek 读 `mixed` 和一篇中文双栏论文，问一个问题，回答引用的页码对；一家能看图的模型读扫描页，拿到页图。
2. ~~关 Wi-Fi 读 `mixed`~~（站主 11-30 定不测断网：关了 Wi-Fi 模型和 Claude 都连不上）；扫描页用 `pdf_ocr` 出字、空白页标空白并进场景 1 看。
3. Mathpix：一份 101 页以上的 PDF 全选识别，弹卡片（页数、约 $0.505、为什么问），点拒绝后没有请求；只选第 8 页（$0.005，不到门槛）直接识别，结果标第 8 页、记一笔。
4. 坏文件、加密文件的提示看得懂；读 PDF 时没有 `osascript` 子进程。

## 之后要做的

候选，没排期，要做时站主定进哪个版本：

- **自定义子代理**（下一步）：在五类以外自己加类型（名字、做什么、给哪些工具、模型）；插件带的子代理（`agents/`）一起接。
- **自动审查**：先不做；现在审查是主角色自己派 auditor，或 `/review`。
- Peck 接手站主的其他项目。
- xAI 直连、GitHub Copilot CLI、Amp、Qwen Code。
- 快照回退、定时任务在真 CLI 上各走一遍（现在只有假模型和假 MCP 客户端的测试）。
- 插件：带自己的 MCP 服务器（现在只列出来）；联网的插件市场、在界面里编辑库都没做，要做再定。
- Gemini 4 的 long decode：一次请求写满 65,536 后带 `continuationToken` 接着写（最多约 100 万，每段重算一次输入；Vertex 只有 v1beta1 支持）。
- 收尾提交在 Claude Code、Muse、Grok 上各真跑一遍（现在只有 Codex 真跑过）；定时任务在从没点开过的老项目里跑之前先认结构。

## 不做

站主定了不要的，不再当候选提：

- GitHub PR 和 CI 回路；同一个项目里并行跑几个任务。
- 通用的 ACP 接入层：每家 CLI 用它官方的原生接口（Grok 官方给的就是 ACP，照它的来）。
- CLI 进工作流（接力、CLI 审查、CLI 委派）。
- 跨任务的任务板：任务板只管这一个任务。
- 改完代码自动拿到编译错误（LSP 诊断）、会话树和分叉浏览、轨迹记录：改完跑什么写在项目说明里由模型自己跑；换引擎接着发、`@` 旧任务、事件日志已经够用。
- **评测框架、Benchmark**（站主 2026-11-29 定，规则见 `CLAUDE.md`「不做评测」）：v1.3.0 做过一套 PLOOP 评测（24 道题、自动判分、四个对照臂、两页报告），是一次非常失败、性价比很差的尝试：API 花了 $32.19（Qwen4 Max $23.14、DeepSeek Flash $7.21、试跑 Flash 和 Opus 5.5 $1.84），Codex 订阅 24 个小任务，前后约 35 小时（2026-11-27 15:26 到 11-29 02:46），磁盘最多占过约 120G；得出的只是「几个配置差不多」这种和站主要的不相关的模糊结论。代码、题库、报告和数据都已删掉，今后不再考虑这个方向。留下的有用结论：主角色 DeepSeek Flash 和 Qwen4 Max 总分持平，Qwen4 Max 每次贵约 10 倍、慢约一倍；关掉子代理没看出变差；PLOOP 会查资料停不下来、撞上限时交半成品（v1.3.0 已修，见 architecture「Peck Loop」）。

## 现行授权

只管 Claude 自己的真跑，每个版本重新算；站主自己在 App 里发的任务不算，只受设置里的花费上限管。

| 对象 | 每个版本的上限 | 说明 |
| --- | ---: | --- |
| 每家 API（Anthropic、OpenAI、DeepSeek、Aliyun、Gemini、Vertex 上的 Claude、Vertex 上的 Gemini） | 5 次尝试 | 一次 HTTP 发送尝试计一次，失败、取消、重试都计 |
| 每家 CLI（Codex、Claude Code、Muse、Grok） | 3 个小任务 | 用站主已登录的订阅；每个任务不超过 12 轮；Claude Code 尽量不用（站主平时要用） |

- 一律用这家最便宜、又测得到要测功能的模型，做无关紧要的小任务；测试项目放仓库外的 `personal-cli-studio/projects/`。
- 用之前和之后都记账；失败不静默重试；用完先停下问站主。
- 站主另给的额度（比如某一周按钱算）以站主当时说的为准，记在下面。
- **v1.4.0 另给的**（2026-11-25 定）：DeepSeek 10 次尝试；Mathpix 一共 $0.05（含 Phase 4 引擎的真跑）。能看图的模型用上表的 5 次。

**账本**（只留当前版本）：

| 版本 | 对象 | 模型 | 用了 | 做了什么 |
| --- | --- | --- | ---: | --- |
| v1.4.0 | Mathpix（engine-pdf 的真跑测试） | — | $0.005 | Phase 4：样本第 8 页 1 页，记进所有 App 共用的账本 |
| v1.4.0 | DeepSeek | DeepSeek V4.1 Flash | 10 次请求（$0.0066） | Phase 5 正式版验收：任务 198（读 `mixed` 和中文论文、本机识别）、199（110 页弹卡片点 DENY）、200（第 8 页 Mathpix、坏文件和加密文件） |
| v1.4.0 | Mathpix（Peck 正式版） | — | $0.005 | Phase 5：`mixed` 第 8 页 1 页，账本里记成 Peck |
