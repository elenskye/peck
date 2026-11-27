# va-dw-help

来源：visual-atelier `579fa7f`（v1.0.2，那一笔还改了很多别的，只切了 `bench/bin/dw.js` 的 `helpFor()` 和 `main()` 里认 `--help` / `-h` / `help <命令>` 的那几行），起点 `1ad98e7`。

- 坑：起点的 `main()` 只认第一个参数是 `help` / `--help` / `-h`；`dw frames --help` 把 `--help` 当成参数交给命令（报缺参数），`-h` 不是 `--` 开头，还会被当成画布名；`dw help frames` 不看第二个参数，打整页。只按「以 `dw frames` 开头的行」去 grep 会丢掉下面缩进的续行（`pull` 的 `--from`、`publish` 的 `--blob-map`、`target` 的说明续行）。
- 判分：隐藏测试（`bench/test/eval_check.test.js`）用 `spawnSync` 跑 `node bench/bin/dw.js …`（`DW_CANVASES` 指临时目录、20 秒超时），只用不起服务、不联网、不等输入的命令：`list frames pull publish rename target review db`。每条的 `--help`、`-h`、`help <命令>`：退出码 0；第一行 `dw <词>` 开头的是这条命令；没有别的命令的 `dw <词>` 行；整页帮助（`dw help`，测试时现读）里这条命令的每一行和续行都在（空白折叠后比）。另查 `dw help` 还是整页、`dw help nope` 和不带参数的 `dw frames` 退出码不是 0。
- 能接受的别的修法：标题行写什么、加不加「用法：」、带不带分组的注（`（以上都可加 --target …）`）、`--json` 那一行、缩进怎么排都行；帮助文字也可以顺手改（期望的行从改后的整页帮助里读）。把每条命令的帮助拆成单独的表、整页从表拼出来也行，只要整页里还是 `  dw <命令> …` 加缩进续行的样子。
- pass_to_pass：仓库原来的四个测试文件（判分时不起浏览器，只跑 `scheme.test.js`：canvas、mcp、motion 里有的测试会经 `dw` 起 Chrome，无人值守时不跑）；原样的拷在 `check/files/bench/test/`，判分前覆盖回去，所以不挡这些文件。
- 不挡 `package.json` / `package-lock.json`：Atelier 的 CLAUDE.md 要求改 bench 也升仓库版本号。
