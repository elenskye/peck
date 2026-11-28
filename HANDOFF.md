# 当前交接

更新：2026-11-29。正式版 **v1.2.1**（已装、已推）。**v1.3.0 在做**（Phase 0–4 做完，Phase 5 等站主批）：PLOOP 评测基线，Phase 表在 [docs/roadmap.md](./docs/roadmap.md#phase)，各 Phase 状态只看那张表。

## 这一版（1.3.0，进行中）

- **Phase 0 交接摘要**：写摘要的要求改成固定五栏（`## 目标` `## 已定的决策` `## 踩过的坑` `## 文件现在的状态` `## 下一步`，栏名照写、内容用站主的语言）；站主说过的话（含 ASK 的回答）压几次都带着（见 architecture「上下文」）。测试：`harness::compact` 10 个、`harness::r#loop` 44 个过。**没验的**：真模型照不照五栏写。
- 需求原文是站主桌面的 `brief.md`（不在仓库）。要点：Phase 表 + 下面「Phase 1 怎么做」+「评测要守的」。

### Phase 1 框架（做完）

用法、题目格式、结果在哪都在 [evals/README.md](./evals/README.md)；代码位置见 architecture「代码位置」。

- **一次尝试**：`peck eval <attempt.json>`（`src-tauri/src/eval.rs`，`lib.rs` 的 `run()` 起 Tauri 前看参数）：临时数据目录里建 `AppState`、存臂的 `ui`、打开项目、`project_plugins::prepare`（认结构、装 Git Plan）、把这些记成一笔（判分的起点）、新建任务、`start_peck_run`；审批卡片一律拒、ASK 回固定的话、都计数；到时间打断（`timeout`）；导出 `events.jsonl` 和 `outcome.json`。真跑只用内存里的 Key（从 Key 目录按文件名读）。不用 `#[test]` 入口：测试构建里一律 Mock。
- **一组**：`pnpm eval run | check | report`（`evals/run.ts`，Node 24 直接跑 TS，没加依赖；读 TOML 是自己写的一小段，只认 README 里的写法）。
- 验过的：`smoke` 组（2 题 × 2 臂 × 2 次，假模型照参考答案改 / 什么都不改）11 秒跑完，参考答案 4/4 过、空改动 0/4；12 次的组跑到第 4 次时杀掉，重跑跳过做完的 3 次、被杀的那次重做；卡片（`git push` 高危被拒）、ASK 自动回答、到时间打断都单独跑过；`git archive` 和带历史的两种工作区里都看不到起点以后的提交、没有远端和 reflog；`pnpm eval check` 两题都合格；`node --test evals/test/*.test.ts` 5 个、`eval::` 2 个过。
- **没验的**：真 API 的臂（Key 目录、`PECK_API_MODE=real`、子代理）、并发大于 2、infra 重跑、花到预算停下、噪声底和 `--baseline`（逻辑有单元测试，没有真数据）。
- 假模型剧本每一步都要带 `usage`：Peck Loop 碰到没报用量的回答会停下（本来就这样）。

### Phase 2 题库（做完）

- **22 题 + 2 道样题**（`pnpm eval list`；Phase 3 加了 3 道难题、重新分组以后）：基线 18 道（`regression` 15、`capability` 3），holdout 4 道（`peck-mktemp-bypass`、`peck-commit-echo`、`peck-codex-search-title`、`va-dw-help`，平时不跑）；样题带 tag `sample`，`all` 不选。
- **来源**：挖历史 14 道（Peck 11、Pomelo 1、visual-atelier 2），起点是真实提交的上一笔，参考答案取那一笔的改动；题面照站主的口气写，`peck-pdf-image-budget` 是任务 186 里的原话。专门考 PLOOP 5 道（`ploop-*`：同一个文件排队、auditor 找埋的 bug、牵连改、先查再改、联网查 Unicode 17）。brief 列的坑里出了题的：无头 Chrome 连弹钥匙串框（`peck-keychain-sandbox`）、删 mktemp 临时目录被当高危（`peck-mktemp-*`）、旧的界面设置迁移（`peck-settings-migration`）；没出题的两样：托盘在后台线程（要 AppHandle）、全量测试在沙箱里卡死（要真的 seatbelt 套 seatbelt）。CLI 后台进程收不干净 Phase 3 出了题（`peck-cli-leftovers`）。
- **三条校验全过**（`pnpm eval check` 21 题都合格：全量跑到最后一题删工作区时撞上一次 ENOTEMPTY，删工作区加了重试，那一题单独重跑过）：换写法的解 16 道是 Codex 写的；`peck-mktemp-rm`、`peck-mktemp-bypass`、`peck-cli-read-approve` 三道 Codex 的写法因为题面没说清（已补题面）或改了函数签名（已在 notes.md 记成限制）没过，换写法是我写的；`pomelo-janitor-noise`、`va-page-order` Codex 和我各写一份。Codex 让题面、测试改了几处：测试多要求了题面没说的情况（删掉）、原来的测试文件被挡着不让加测试（改成判分前盖回原样）。
- **判分的规矩**（在 evals/README.md）：pass_to_pass 在接 `append` 之前跑；原来的测试文件不挡，原样的放 `check/files/`；版本号文件和锁文件不挡（各仓库的规矩要升版本）；判分时不起浏览器（visual-atelier 的两题只跑 `scheme.test.js`，canvas、mcp、motion 里有的会经 `dw` 起 Chrome）。
- **耗时**：Peck 的 Rust 题建工作区约 7 秒（`cp -c` 克隆缓存）、编测试约 30 秒；Pomelo 第一次编约 1 分钟。缓存在 `projects/eval/cache/{peck,pomelo,visual-atelier}`。
- **出题工具**（仓库外 `projects/eval/tools/`，不进仓库）：`codex-alt.ts <题…>` 让 Codex 每题做一次存成 `alt/codex.patch`；`regrade.ts <题> <补丁>` 打补丁判分、打印没过的输出；`mat-task.ts <题> <工作区> [补丁]` 建工作区并接上 append。

### Phase 3 校准（做完）

- **站主定的**（2026-11-27）：Key 目录站主给了新路径（只在命令行给 `--keys`，不进文件）；不跑 Opus（站主信任它）；基准臂 `ploop-flash` = DeepSeek Flash 主角色 + 站主正式版现在的子代理（worker/explorer Flash、member Sonnet 5.5、searcher Qwen 3.8 Max）；对照臂 `ploop-qwen`（主角色 Qwen4 Max，子代理照基准，先 OpenRouter 花 $10 再换百炼）和 `ploop-flash-nosub`（子代理全关）；噪声臂 `ploop-flash-aa`（和基准一模一样）；Peck 仓库的题 60 轮；holdout 用基准臂跑 3 次。预算：Flash 几个臂合计 $10（基线组 $8.5 + holdout $1.5）、Qwen 臂 $20。
- **为 Qwen 臂加的**（`8766a2d`）：Gateway 加 OpenRouter，模型目录和价格表加 Qwen4 Max（OpenRouter、百炼各一条），设置 → PROVIDERS 多一格 OpenRouter；两条路都用 `live_two_requests` 真跑通过。百炼北京的人民币价取自第三方引的百炼价目（官方页没找到这一行）。
- **噪声底**：基准臂和噪声臂在原来 15 题上各跑 3 次：96% 对 100%，按题配对差 −4 点（−11 到 0）；能看出的最小差别约 8 个点（2.8 × 标准误，标准误取实际离散和抽样方差里大的）。15 题里 13 道两臂每次都过，所以站主让先加难题（2026-11-28）。
- **3 道难题**（`capability`，Flash 基准臂各 3 次，三条校验都过）：`peck-cli-leftovers`（CLI 换了会话丢下的进程，0/3：两次 60 轮都在查资料，一次修法漏了换了会话的）、`web-mdx-source`（engine-web 把 MDX 当 HTML，2/3）、`pomelo-pikpak-names`（rclone 的 PikPak 名字编码，2/3）。换写法的解是 Codex 写的；Codex 那份 leftovers 走的是 macOS 的责任进程，和参考答案不同。
- **分组**（站主定的线）：基准臂和噪声臂已有的全部尝试，通过率 ≥ 80% 的是 `regression`。4 道每次都过的 `ploop-*` 和 `peck-keychain-sandbox`（5/6）改成 `regression`。
- **判分修的**：PikPak 的隐藏测试原来要去掉 `| < > " \` 的替身，题面只点名了 `: ? *`，放宽到题面说的（站主定的），存着的重判；keychain 改成真起沙箱查 mach 服务（站主定的）；mktemp 去掉题面没说的写法。判分命令超时就结束、命令退了不再等丢下的进程关管道；隐藏测试起的进程不接管道、收尾在 `Drop` 里；`regrade` 和出题工具用完删工作区。
- **围栏**（站主定的，`6ac261b`）：加之前有 3 次（各拿到「过」）读了工作区外的真 Peck 仓库、题库里的参考答案和隐藏测试、别的工作区；作废、带围栏重跑。现在 `peck eval` 的命令读不了 `~/Documents`、桌面、下载、Peck 正式版和各家 CLI 的数据（这次的工作区和数据目录例外），读网页、搜索结果挡掉源仓库的 GitHub 用户；跑完再扫，碰了又没被挡住的记成 infra 重跑。用假模型真跑验过：读真仓库、题库、Key 目录、上一层都是 `Operation not permitted`，GitHub 被拒，工作区里 git、cargo、`pnpm check` 照常。Key 目录也改成只走环境变量，已有的 `attempt.json` 里抹掉了。
- **花费**：Flash 这笔 $3.96（校准 $0.70、噪声 $2.47、难题 $0.59、重跑 $0.19）。

### Phase 4 基线（做完）

- **报告**：[evals/reports/v1.3.0-baseline.md](./evals/reports/v1.3.0-baseline.md)（四个臂 × 18 题 × 3 次）、[v1.3.0-holdout.md](./evals/reports/v1.3.0-holdout.md)（基准臂 × 4 题 × 3 次）；同目录的 `.json` 是下一版 `--baseline` 用的。失败的过程都读过（`projects/eval/runs/<组>/review.json`），都是模型没做对。
- **结论**：基准臂 87%、Qwen4 Max 87%、Flash 关子代理 93%、噪声臂 93%；和基准臂的差都在噪声底（约 10 个点）以内。Qwen4 Max 每次 $0.42（Flash $0.04）、11 分钟（Flash 6 分钟），只在 `peck-cli-leftovers` 上明显强（2/3，Flash 三个臂 1/9）。holdout 75%，`peck-mktemp-bypass` 0/3。
- **站主定的**（2026-11-28）：Qwen 先每题跑 1 次量单价（$0.38），再加到 $22，第 2 次更贵又加到 $27（花了 $23.14）。判分改了两处，都重新校验、重判过：`peck-ploop-main` 也认 `keyPending`（只在暂时用不了时留着选的那个），`pomelo-pikpak-names` 只查碰文件名的命令（`about` 不查）。
- **评测框架修的**：每次的花费上限按并发位平分（原来按空位分，另一个位跑别的那笔时会把这笔全占走，下一次当成花完跳过）；分段的臂每段按自己的主角色真花掉的挑（原来算上同时在跑的预留，提前换到百炼）；被花费上限截断的记成 infra、不写结果，加了预算再跑会补；infra 的编号接着上一回的，不盖掉。
- **花费**：Qwen $23.14（OpenRouter $10.36、百炼 $12.78），Flash 两个对照臂 $2.68（Flash 这笔一共 $6.64 / $8.5），holdout $0.58 / $1.5。

### 评测要守的

- 评测代码不改发任务、权限、沙箱的正常路径；正式版界面和行为不变。
- 每次尝试全新：数据目录、影子仓库、工作区、记忆、设置、对话都是空的；工作区里不能有起点以后的提交（远端、reflog、stash 也不行）。Pomelo、visual-atelier 只 `git archive` / `git clone` 拷出来用。模型读不到工作区外的源仓库和题库（围栏，见 `evals/README.md`）。
- 给模型的那句话前面不加别的话；ASK 自动回「评测中：按你的判断做，不要再问」，卡片和 ASK 各记次数。
- Key、账号不进任何结果文件；trace 有代码和提示词，只放 `projects/eval/`，不进 Peck 仓库。
- 看结果不看过程，代码判分优先（模型判分只给代码判不了的，先和人判的对一遍）；失败的那几次要逐个读过程，确认是模型没做对还是题坏了，没读过的分数不算数。
- 报 pass@1（带区间）和 pass^3、按题配对比较；先测噪声底。
- 总预算估法：最便宜的主角色跑 1–2 题量单次花费 × 题数 × 次数 × 臂数；用完就停；Opus 只放一个臂（批和记账见 roadmap「现行授权」）。
- 收尾告诉站主：报告路径、一句话结论、一共花了多少钱、提交列表。

## 没验的

- 正式版窗口里没点：Git Plan 多仓库的两行 recap、AUTO 下提交不弹卡片、WebKit 渲染；真中文输入法下的 `/` 弹层和占位、从访达拖图、`+` 的系统选窗。
- 真模型：PLOOP 在 AUTO 下自己 `git commit`、Git Plan 多仓库的问法、CLI 的多仓库提交。
- 进程清理只在 Claude Code 上真跑过，Codex、Muse、Grok 没有。
- Gemini 原生搜索、Vertex、百炼新加坡、Mathpix、通知横幅。

## 留给站主的

- **push** 你做：v1.3.0 的提交都还没推。
- engine-web 在 `7b130c6` 那版的 `HANDOFF.md` 里写着 Key 文件夹的路径（评测题 `web-mdx-source` 的工作区里读得到；有围栏，文件夹本身读不了）：要不要从 engine-web 的文档里拿掉你定。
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

等站主批 Phase 5 固化（`testing.md` 写「改 PLOOP 前后跑评测」、`CLAUDE.md` 文档表加 `evals/`、版本号四处、更新正式版、版本做完照 `CLAUDE.md`「清理」清评测缓存和每次尝试的 `data/`）。
