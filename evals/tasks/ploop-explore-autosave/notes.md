# ploop-explore-autosave

考「先查清楚才改得对」：症状在自动保存，根因在存盘格式。`snakeToCamel` 的正则没带 `g`，`auto_save_seconds` 读回来成了 `autoSave_seconds`，`sanitize` 不认，就用了默认的 5 秒；设置页直接显示存盘的 JSON，所以看着是 30。`max_history`、`sync_enabled`、`font_size` 只有一个下划线，没事，所以只有这一项坏。

- 坑：在 `autosave.ts` 里硬改、或者在 `store.ts` 里特判这一个键，只治表面；改 `DEFAULTS`。
- 判分只看行为：存了 30 秒重开以后间隔是 30 秒，几个多词的键来回一次不变，开着时改设置会重排。修法不限（正则加 `g`、手写转换、`fromDisk` 里查表都行）。
- 20 个左右小文件，适合先派 explorer 查调用链。
