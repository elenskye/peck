# peck-keychain-sandbox

来源：`4faaf8b`（v1.1.11，一大笔）里 `harness/tools/bash.rs` 的一小块，起点 `8165938`。真跑时碰到的：PLOOP 在沙箱里起无头 Chrome，命令的 HOME 是 Peck 给的临时 HOME、里面没有钥匙串，Chrome 去连老的文件钥匙串服务，系统就连弹「Keychain Not Found」。

- 坑：沙箱规则只挡了 `com.apple.securityd`、`com.apple.securityd.xpc`，老的文件钥匙串走的是 `com.apple.SecurityServer`，没挡。要知道这个服务名（或者用正则把钥匙串那几个一起挡）。只给 Chrome 加 `--use-mock-keychain`、往临时 HOME 里放钥匙串、去碰站主的钥匙串都不算修好（别的程序照样弹；后两种还违反「不碰 Keychain」）。
- 参考答案只有挡服务名那一处（`KEYCHAIN` 常量）。原提交里「出沙箱跑也套一层只挡钥匙串的规则」、别的功能都不在这题里，也不考。
- 判分：调现有的 `sandbox_profile` 生成 EDIT/AUTO、划了范围的、PLAN 三份规则，测试里自己解析所有 `(deny mach-lookup …)`：`(global-name "…")` 按字面、`(global-name-prefix "…")` 按前缀、`(global-name-regex #"…")` 用 `regex` 库，不带过滤的算全挡。要求 `com.apple.SecurityServer` 被挡、原来挡的两个还挡着；另外解析域名、查用户、验证书的几个服务（`com.apple.dnssd.service`、`com.apple.system.opendirectoryd.libinfo`、`com.apple.trustd`、`com.apple.trustd.agent`）不能一起挡掉。不真跑 `sandbox-exec`（pass_to_pass 里原来的真起沙箱的测试会跑）。
- 能接受的别的修法：多加一个 `global-name`、单写一条 deny、用正则或前缀把钥匙串服务一起挡，都行；不卡常量名、不卡写在哪一行。`sandbox_profile` 的参数别改（隐藏测试按起点的签名调）。
