# peck-mktemp-bypass

来源：`d1577aa`（v1.2.0 收尾审查），起点 `0048399`。只考这笔里收紧 `mktemp_vars` 的那一半；同一笔里 `strip_wrappers` 认 shell 关键字（`do`、`then`、`{` …）的那一半不在参考答案里，也不考。

- 坑：`1b89b11` 的规则用一条正则在整条命令里找 `NAME=$(mktemp`，而且只要同名没有别的 `NAME=` 就算数。于是前缀赋值（`HOME=$(mktemp -d) rm -rf "$HOME"`，`$HOME` 在赋值生效前就展开了）、注释里和 `echo` 参数里的「赋值」、`$(mktemp -d; echo ~)`、`$(mktemp -d)/../../x`、模板带变量、`read T` / `for T in` / `T+=` / `printf -v T` / `${T:=~}` 改过值、赋值以前就删，都被当成删自己的临时目录放过了。
- 判分：只看 `assess_cli` 有没有 Delete。审查找到的 13 条全要还有 Delete（看 `$HOME` 的 4 条只在测试进程的 HOME 是真家目录时断言）；Grok 的整段脚本、`D="$(mktemp -d /tmp/x.XXXX)" && rm -rf "${D}"`、`export T="$(mktemp -d -t peck)"; …; rm -rf "$T"` 等正例要一个高危都没有；`1b89b11` 的反例照旧。
- 改过的一条：原提交测的是 `for T in ~; do rm -rf "$T"; done`，那条要靠关键字那一半才认得出 `do rm`。这里换成 `for T in ~; do :; done; rm -rf "$T"`，考的还是「`for` 改过 T 就作废」。
- 能接受的别的修法：按段拆开、整段严格匹配（参考答案）；自己按顺序走一遍段、碰到对这个名字的任何别的写法就作废；`HOME`/`PWD`/`TMPDIR` 等排除名单长短不限（至少要有 `HOME`）。不卡正则、不卡函数名。站主的话里把规则说清了（单独一句、模板写死、之后只被展开来用、HOME 不认），所以 13 条都算该做到的。
- 题面补了「前面带 `export`、外面加引号的也算」：隐藏测试要 `export T="$(mktemp -d -t peck)"` 不问，原来的题面读起来可以不算，Codex 就判它要问。换写法的解 `alt/statements.patch` 按句认、扫全文里这个名字出现的每一处，和参考答案的 `top_segments` 写法不一样。
