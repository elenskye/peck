# pomelo-janitor-noise

来源：pomelo `20f192e`（v1.1.1），起点 `696cafc`。两处都用 `/bin/zsh -lic <命令>` 从家目录跑：`janitor/readonly.rs` 的 `run`（DevJanitor 自己跑的只读命令）、`janitor/agent.rs` 的 `shell`（命令卡片点「执行」）。

- 坑：启动文件（`.zprofile`、`.zshrc`……）打印的东西和命令的输出走同一对管道，stdout、stderr 都有（`java -version` 打在 stderr）。不能为了干净改成 `zsh -c` 不读启动文件：站主的 PATH（brew、conda）在那里面，命令就找不到了。两处都要改。
- 判分：接到两个文件末尾的 `eval_check`，各只一个测试函数（改的是进程的 `HOME`、`ZDOTDIR`），分两条命令跑。临时家目录的 `.zprofile` 往 stdout、`.zshrc` 往 stdout 和 stderr 各打一行，`.zshrc` 还 `export EVAL_MARK=ok`。查：`printenv EVAL_MARK` 的输出去掉首尾空白正好是 `ok`（启动文件照样加载、没混东西）；失败的命令自己的 stderr 和「退出码 1」还在；从家目录跑；`shell` 的返回仍是 `("done", Some(0))` / `("failed", Some(1))`，命令的 stdout、stderr 都在 `Cmd.output` 里。
- 卡的接口：`readonly::run(&str, &Path) -> String`（pub，调用方在用）和 `agent.rs` 的私有 `shell(&str, &Path, &Cmd)`、`Cmd::default()`、`cmd.output`（起点就是这样，测试从子模块调）。
- 能接受：命令前先在两个流上打记号、读的时候丢掉记号以前的（参考答案）；启动文件跑完把 stdout/stderr 换到另外的描述符；先 `zsh -lic env` 取环境再干净地跑命令……只要两处都只剩命令自己的输出、启动文件的环境还在。
- pass_to_pass：`readonly::tests::`（`agent.rs` 没有自己的 `tests`）。
- 缓存：pomelo 的 `src-tauri/target/debug/{deps,build,.fingerprint}` 和 `node_modules` 克隆进 `projects/eval/cache/pomelo/`。新工作区第一次 `cargo test --lib`（依赖都命中，只编 pomelo 自己）约 50–80 秒；接上 `eval_check` 后再编一次约 40 秒，之后每条几秒。`eval check` 一遍（空改动 + 参考答案）约 4 分钟。
