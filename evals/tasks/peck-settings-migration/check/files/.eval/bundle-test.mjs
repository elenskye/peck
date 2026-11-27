// 前端隐藏测试用：把测试文件连同 src/ 打成一个 .mjs（认 `@/` 别名和不带扩展名的 import），再交给 node --test。
// 用法（在工作区根目录）：node .eval/bundle-test.mjs <测试文件> [<模块>=<替身文件> …]
// 例：node .eval/bundle-test.mjs .eval/settings.test.ts @/lib/ipc=.eval/ipc-stub.ts
// esbuild 用 vite 带的那一份（不另装）。
import { createRequire } from "node:module";
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";

const require = createRequire(resolve("package.json"));
const esbuild = require(require.resolve("esbuild", { paths: [require.resolve("vite")] }));
const [entry, ...pairs] = process.argv.slice(2);
const swap = Object.fromEntries(pairs.map((p) => p.split("=")));
const out = resolve(".eval/out.test.mjs");
await esbuild.build({
  entryPoints: [entry],
  bundle: true,
  platform: "node",
  format: "esm",
  outfile: out,
  jsx: "automatic",
  logLevel: "error",
  plugins: [{
    name: "eval",
    setup(b) {
      b.onResolve({ filter: /.*/ }, async (a) => {
        if (a.pluginData === "eval") return null;
        if (swap[a.path]) return { path: resolve(swap[a.path]) };
        if (!a.path.startsWith("@/")) return null;
        const r = await b.resolve(`./${a.path.slice(2)}`, { resolveDir: resolve("src"), kind: a.kind, pluginData: "eval" });
        for (const [k, v] of Object.entries(swap)) if (!k.startsWith("@/") && r.path === resolve(k)) return { path: resolve(v) };
        return r;
      });
    },
  }],
});
const r = spawnSync(process.execPath, ["--test", out], { stdio: "inherit" });
process.exit(r.status ?? 1);
