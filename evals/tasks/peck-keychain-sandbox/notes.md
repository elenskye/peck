# peck-keychain-sandbox

来源：`4faaf8b`（v1.1.11，一大笔）里 `harness/tools/bash.rs` 的一小块，起点 `8165938`。真跑时碰到的：PLOOP 在沙箱里起无头 Chrome，命令的 HOME 是 Peck 给的临时 HOME、里面没有钥匙串，Chrome 去连老的文件钥匙串服务，系统就连弹「Keychain Not Found」。

- 坑：沙箱规则只挡了 `com.apple.securityd`、`com.apple.securityd.xpc`，老的文件钥匙串走的是 `com.apple.SecurityServer`，没挡。要知道这个服务名（或者用正则把钥匙串那几个一起挡）。只给 Chrome 加 `--use-mock-keychain`、往临时 HOME 里放钥匙串、去碰站主的钥匙串都不算修好（别的程序照样弹；后两种还违反「不碰 Keychain」）。
- 参考答案只有挡服务名那一处（`KEYCHAIN` 常量）。原提交里「出沙箱跑也套一层只挡钥匙串的规则」、别的功能都不在这题里，也不考。
- 判分：隐藏测试走 `bash_run` 的入口（`run`）真起沙箱，EDIT/AUTO、划了范围的、PLAN 三种各跑一个小探针（`python3` 调 `bootstrap_look_up`），看服务找不找得到：`com.apple.SecurityServer` 要找不到，`com.apple.securityd.xpc` 照旧找不到；解析域名、查用户、验证书的几个服务（`com.apple.dnssd.service`、`com.apple.system.opendirectoryd.libinfo`、`com.apple.trustd`、`com.apple.trustd.agent`）要找得到。`com.apple.securityd` 本机上不存在，查不出挡没挡，不考。不直接调 `sandbox_profile`：模型给它加参数（校准时有过，修法是对的）也照样能判。
- 能接受的别的修法：多加一个 `global-name`、单写一条 deny、用正则或前缀把钥匙串服务一起挡，都行；不卡常量名、不卡写在哪一行、不卡 `sandbox_profile` 的参数。
