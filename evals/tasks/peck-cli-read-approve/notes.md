# peck-cli-read-approve

来源：`54927a8`（v1.2.0），起点 `622be76`。真跑时碰到的：Claude Code 读自己刚截在 `/tmp` 的图也发审批卡片，`rule_allows` 只替 CLI 批命令和改文件，读文件一律给站主，无人值守就停住。

- 坑：读和改的边界不一样。直接拿改文件的那条（不让碰 `.git`）套到读上，读 `.git/HEAD` 还是会问；只看前缀不管 `..` 的，`/tmp/../../别处` 和 `<项目>/../别处` 会被放过。PLAN 照旧不替它批。
- 判分：只看 `rule_allows` 的返回（隐藏测试接在 `gateway/runner.rs` 末尾，按现有测试的样子造 `ApprovalRequested`，detail 是一个绝对路径，和 Claude Code 发来的一样）。测试里用到的路径都真建出来：项目和项目外的文件夹在工作区 `src-tauri/target/` 下面（不在临时目录里，考的是「项目里」那条），临时文件建在 `/tmp` 和 `$TMPDIR` 里；两条绕出去的路径也真能打开。这样按字面判断（参考答案：只认绝对路径、不带 `..`）和 `canonicalize()` 以后再比都能过。
- 不考：一条 detail 里多个路径、符号链接指出去（参考答案按字面会放过，不算错）、`AllowAlways` 怎么记。
- 能接受的别的修法：另写一个读的边界函数（参考答案）、给原来的函数加一个「允不允许 .git」的参数、canonicalize 后比较，都行。
- 已知限制：隐藏测试按起点 `rule_allows` 的四个参数调，改了它的签名就编译不过、判不过。Codex 的写法给它加了 `engine` 参数、只批 Claude Code 的读，就是这样挂的（题面说的是「读文件该直接批」，不分哪家，所以没改测试）。换写法的解 `alt/canonical.patch` 照它先 `canonicalize()` 再比的思路，不改签名、每家都批。
