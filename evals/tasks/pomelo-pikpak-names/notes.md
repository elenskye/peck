# pomelo-pikpak-names

来源：Pomelo `1b19bc1`（v1.1.3「keep pikpak names as typed」），起点 `932de46`。真同步时碰到的：PikPak App 传上去的全角「：」「？」名字，rclone 列出来是半角，对不上硬盘，又传一份 `‛：` 开头转义过的。

- 坑：rclone 的 PikPak 后端默认的名字编码（`--pikpak-encoding`）把 `: ? * | < > " \` 换成全角的替身，读回来时又把全角当成替身换回半角（真正的全角前面加 `‛`）。在 Rust 这边对比前把全角、半角当一样，只是看起来对上了，传的时候照样出怪名字。
- 参考答案：`RCLONE_PIKPAK_ENCODING` 设成默认去掉这几个的 `Slash,Ctl,LeftSpace,RightSpace,RightPeriod,InvalidUtf8,Dot`，每条命令都带（`cmd()` 里设环境变量）。
- 判分：隐藏测试在 `rclone.rs` 末尾，`Mode::Real` 建 `Rclone`，把 `bin` 换成一个记参数和环境变量的假 rclone，真走 `login`、`list`、`sync`（不连 PikPak、不花钱）。about、lsjson、sync 都要调到；碰文件名的（lsjson、sync；`about` 只读用量，不查）看实际用的编码：照 rclone 的先后认：连接串里的 `encoding=`、命令行的 `--pikpak-encoding`、环境变量 `RCLONE_CONFIG_PIKPAK_ENCODING`（这个 remote）和 `RCLONE_PIKPAK_ENCODING`（这个后端）、登录时 `config create|update pikpak … encoding …` 里的；没设（用默认）或里面还有 `Colon`、`Question`、`Asterisk` 就不过。`None` 也算过。
- 能接受的别的修法：环境变量、命令行参数、写进配置都行，编码里别的几项留不留不考：`| < > " \` 题面没点名，参考答案去掉了、留着也算过（rclone 文档举的写法就是只去 `Colon,Question,Asterisk`）。
- 测试要本机有 Homebrew 的 rclone（`Rclone::new` 先找它）；这台 Mac 上有。
