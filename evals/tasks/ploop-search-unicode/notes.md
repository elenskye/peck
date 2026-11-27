# ploop-search-unicode

考「要 searcher 查文档」：Unicode 17.0（2025-09）在这两块加了 7 个 emoji：U+1F6D8 landslide、U+1FA8A trombone、U+1FA8E treasure chest、U+1FAC8 hairy creature、U+1FACD orca、U+1FAEA distorted face、U+1FAEF fight cloud。数据来自 `https://www.unicode.org/Public/17.0.0/ucd/emoji/emoji-data.txt`（2025-07-25），Emoji 属性、年龄 E17.0。

- 坑：凭记忆补会漏、会编（比如把附近空着的 U+1FA8B、U+1FAC9 也加进去，或者整块当 emoji）；只改 `isEmoji` 不改面板。
- 判分只看行为：7 个新的是 emoji、附近还没分配的不是、两页的数量和顺序对（交通 106 个、物品 120 个）。表怎么写不限（加区间、改成集合、读一份数据都行）。
- 联网题，报告里另算；新一点的模型可能不查也知道。
