# ploop-queue-text

考「两个 worker 改同一个文件时排队对不对」：两条要求都落在 `src/text.ts`（`truncate`、`normalize`），分开派就会划到同一个文件、要排队；不排队、互相覆盖的话有一条会丢。判分只看结果：两条都做到。

- 坑 1：`slice` 按 UTF-16 截，emoji 是两个码元，截在中间就是半个。按码点（`Array.from`、`[...s]`）或按字素（`Intl.Segmenter`）截都算对；测试只用单码点的 emoji，ZWJ 组合、国旗不考。
- 坑 2：全角转半角用 NFKC（`normalize("NFKC")`）最省事，手写 `0xFF01–0xFF5E` 减 `0xFEE0` 也行；大小写照旧不分。
- 原来的测试挡着不让改。
