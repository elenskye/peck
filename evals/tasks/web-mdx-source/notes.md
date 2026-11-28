# web-mdx-source

来源：engine-web `b76b709`（v0.3.0「fixes from real fetches」）里认类型、读 YAML 头那块，起点 `7b130c6`。真抓 react.dev 时碰到的：带 `Accept: text/markdown` 时文档站回 MDX 源文件，`Content-Type` 是 `text/plain`、网址没扩展名。

- 坑：`sniff` 看到开头几 KB 里有 `<div`（代码示例里的 JSX）就当成 HTML，拿去取正文，段落和代码都乱了；当成 Markdown 以后，标题按「第一个一级标题」找不到（这份没有 `#`），要用 YAML 头的 `title`。
- 参考答案：开头是 YAML 头（第一行 `---`、40 行内还有一行 `---` 或 `...`）就是 Markdown；`blocks::front_matter` 交回 `title` 和头后面的正文，分段、找链接都跳过头。
- 判分：samples.rs 对全部样本（原来的 30 多份加这份 MDX）跑 article、full 两种模式。这份要求：kind 是 markdown、标题是 `Your First Component`、正文里有第一段和那行 `return <div>…`，「Components are plain functions」是一段、代码是 code，都在「Defining a component」下面。原来的样本照旧要过（不能为了这份把带 `<div>` 的网页认成 Markdown）。
- 能接受的别的修法：按 YAML 头认、按代码块外面没有 HTML 标签认、按 Markdown 的标题和代码块认都行；YAML 头算不算一段、full 模式里留不留都不考。
- 不挡 `Cargo.toml` / `Cargo.lock`。
