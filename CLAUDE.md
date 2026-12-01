# CLAUDE.md

Peck：只为站主、只在站主这台 Mac 上跑的个人 Harness（Tauri 2 + React + Rust + SQLite）。站主不是设计师、不是全职开发者，用自然语言指挥 Agent。这里只放核心规则，细则在 `docs/`（分工见「文档」），同一条规则只写在一处。`AGENTS.md` 指向这里。

## 界面（优先级最高）

**说明文字能不写就不写，必须写就写短。** 新做的、改到的界面都照这条：

- 不加解释「这是什么、会怎样」的句子、提示行和 ⓘ；状态用图标、数字、颜色、位置说。
- 非写不可的（确认、错误、空状态）只留一句，越短越好；弹层、卡片里也一样。
- 改到旧界面时顺手把那里多余的说明删掉。细则见 `docs/design.md`「默认取舍」。

## 不做评测

**Peck 不开发评测框架**（站主 2026-11-29 定）：题库、自动判分、对照臂、跑分报告、Benchmark 都不做，也不提议、不列成候选。Peck 的能力和效果由站主自己用的体感决定：改 PLOOP、提示词、子代理时照「开工前」第 5 条验功能对不对，好不好用站主说了算。v1.3.0 试过一次，记在 `docs/roadmap.md`「不做」。

## 开工前

1. 读本文件、`docs/roadmap.md`、`HANDOFF.md`；定过的不重复问。
2. `git status`、`git log --oneline -3`：有不认识的改动不动、不还原，先问。
3. 用提问功能问站主这次属于哪种程度（见「版本」），答了再动手；站主已经写明版本号就不用再问；引擎的会话来改 Peck 时不用问（见「边界」）。
4. 开发中拿不准的决策点也用提问功能问；问了没人答，按 `docs/` 里写的默认做法做，记进 HANDOFF。
5. 改完自己验：前端 `pnpm check`，后端跑改到的模块，界面开 `?mock` 看（命令见 `docs/testing.md`「每次改完」）。
6. 这次要用到 visual-atelier（改视觉、同步方案、用 `dw` 看画布、改 Atelier 本身），开工前先读它的 `CLAUDE.md`（见「边界」）。

## 版本

版本号 `x.y.z`，写在 `package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` 和 `Cargo.lock` 里 peck 那一项，四处一起改。

| 程度 | 例子 | 分 Phase | 更新正式版 |
| --- | --- | --- | --- |
| 小幅优化、修 Bug | `1.0.0 → 1.0.1` | 不分，直接做 | 做完自动更新 |
| 新增功能、大幅优化 | `1.0.0 → 1.1.0` | 先在 roadmap 写 Phase 计划，站主看过再做 | 只在最后一轮收尾时自动更新；中间站主自己更新，或在某个 Phase 里要求更新 |
| 大版本 | `1.0.0 → 2.0.0` | 同上；升不升大版本只由站主定 | 同上 |

更新正式版的步骤在 `docs/testing.md`「更新正式版」。

## Git

- 在 `main` 上改。每一轮开发做完自动提交，**push 由站主做**；每轮结束告诉站主这一轮有哪几笔提交（短哈希、说明、一句话做了什么）。
- 说明写 `v<版本>: <description>`，小写英文、简约概括：`v1.0.1: fix some problems`、`v1.1.0: minor improvement`。
- 不署名（不加 `Co-Authored-By`、「Generated with」）；用仓库配好的 `user.name` / `user.email`，不改 git 配置。
- 不 force push、不改已推的历史、不开 PR。tag 站主说打才打，叫 `peck-v<版本>`。

## 清理

每轮提交以后清掉这轮留下的占磁盘的东西（路径相对 `personal-cli-studio/`），在汇报里写腾了多少：

- **每轮清**：`peck/src-tauri/target/release`（更新正式版装好以后）；测试项目里的下载缓存（`.npm-cache` 这类）；这轮的测试和真跑在临时目录（`$TMPDIR`、会话的临时文件夹）里留下的。
- **不清**：Peck 的 `src-tauri/target/debug`、`node_modules`（开发要用），`cli/`（装着的 CLI）。
- 别的会话在用的、不是这边留下的不动；清单外的先问站主。

## 边界

- 只在 `personal-cli-studio/` 里开发（例外见下面两条）；`~/Documents/GitHub/pomelo` 只读。
- 例外：Peck 用到的引擎（`src-tauri/Cargo.toml` 里依赖它，或当期版本正在接它；隔几层的也算，如 engine-pdf 用的 engine-core）在 `~/Documents/GitHub/personal-engine-studio/engine-*`，可以直接改、照那边的规矩提交和打 tag，不用另开会话；动之前读它的 `CLAUDE.md`、`HANDOFF.md`、`ROADMAP.md`。细则（改已有接口先问、版本号、开发时怎么指本机路径、push 先后）见引擎 `CLAUDE.md`「二」末尾「改用到的引擎」（总仓库 `docs/decisions/0009`）。没用到的引擎只读。
- **引擎的会话来改 Peck**（2026-12-01 站主定，总仓库 `docs/decisions/0017`）：Peck 用到的引擎（直接、间接用到的和当期正在接的）的会话可以直接改 Peck：改钉、跟着改调用的代码、优化接口，不用另开会话。必读本文件，照这里的规矩做（「开工前」第 5 条的自验、Git、清理、`HANDOFF.md`、正式版）。版本是「开工前」第 3 条的例外，不用先问程度：Peck 正在做某一版就算进那一版；没在做新版时算小幅优化（如 1.4.1 → 1.4.2），照「版本」做完自动更新正式版（钉的 tag 要已经推上 GitHub，没推先用 `[patch]` 指本机路径提交，正式版等推了、换回钉 tag 再装）。要给 Peck 加功能、改界面和站主看得见的行为，照旧先问。
- **统一钉最新版本**（同上）：Peck 引用的引擎都钉它最新的 tag，即使只用到其中一部分（engine-pdf 不开 `pdfium`）；开了哪些 feature、用哪些工具写在 `docs/architecture.md`。
- 例外：visual-atelier（`~/Documents/GitHub/visual-atelier`，Peck 的方案在 `schemes/peck/`）。**用到它就先读它的 `CLAUDE.md`**；在那边做事照它的规矩：版本、Git、提交信息（`v<Atelier 的版本>: …`）、自己打 tag、几个会话一起做，不照本文件的「版本」「Git」。这边的会话对它有全部权限（站主 2026-11-27）：Atelier 本体（`bench/`、共用的 `tooling/`、`skills/`、`docs/`、根目录的规则和配置）和 Peck 负责的那块（`schemes/peck/`、`canvases/peck-*/`）都能直接编辑、优化、更新、提交、打 tag，不用问、不用另开会话；用的时候发现 Atelier 不顺就回那边改，记进它的 `CHANGELOG.md`。只有两件先问站主：改别的项目的方案（Pomelo、Pith、Vermilion）；给 Atelier 加新功能（修小毛病、改顺手的直接做）。那边还有别的会话：别人没提交的改动别动、别还原，只提交自己改的。细则见 Atelier `CLAUDE.md`「几个会话怎么分」。
- `src/vendor/peck/` 是 Atelier 方案 `peck` 同步来的，不手改，要改回那边改；方案里的资产要站主批了才算定（Atelier 的「待批」到「已批准」）。
- 不接 Google 的 Antigravity（条款风险），以后也不加回来。
- CLI 保持原厂设置：不改它们的配置，不读、不复用任何 CLI 的登录凭据；Peck 只在外面编排。信任项目文件夹只在站主点了 TRUST 卡片以后，用各家官方的开关带上（见 `docs/architecture.md`「CLI 四家」），Peck 不直接写它们的文件。例外只有站主同意过的：Claude Code 每次带 `CLAUDE_CODE_ENABLE_TODO_TOOLS=1`（`-p` 默认不给清单工具，只对那一次进程）。
- 不碰 Keychain 里的 Key 内容；Key、账号、绝对路径、提示词不进文档和夹具。不新增付费服务；新加依赖写成 `^x.y.z`，在 HANDOFF 记一笔。
- 真跑（花 API 的钱、用 CLI 的订阅额度）只按 `docs/roadmap.md`「现行授权」。
- 没验过的不写「通过」。

## 插件

- 自带插件嵌在程序里（`src-tauri/defaults/plugins/`），插件库的源在 `src-tauri/defaults/library/`；系统级的插件和 Skill 只在开发 Peck 时新建、更新，改了就升它自己的 `version`。跑着的模型（`create_skill`）只写项目里的。
- 插件的命令一律带插件前缀：`/<插件名>:<命令>`（`/git-plan:plan`）。不带前缀的只有 Peck 自己的那几个。
- 装进项目的是项目自己的文件：Peck 不自己改，库里有新版只提示 UPDATE、点了才覆盖。
- 格式、放哪、怎么装进项目见 `docs/architecture.md`「插件」。

## 文档

文档用中文（专有名词保留英文），只写结论，不写过程和流水，不另建阶段总结、历史日志。规则按下表各放一处，别处要用就写「见 …」。

| 文件 | 放什么 |
| --- | --- |
| `CLAUDE.md` | 核心规则 |
| `README.md` | 是什么、模块、怎么装和用 |
| `HANDOFF.md` | 每轮做完更新：只留当前状态、没验的、已知问题、下一步，不追加历史 |
| `docs/roadmap.md` | 定位、当前版本、Phase 表、之后要做的、现行授权和账本 |
| `docs/architecture.md` | 选型、一个任务怎么跑、数据和迁移、Gateway 和 CLI、Peck Loop、插件、视觉同步和打包、代码位置 |
| `docs/design.md` | 界面的用词、默认取舍、布局、各处的样子 |
| `docs/testing.md` | 怎么测、更新正式版的步骤、原生和真跑的办法 |
