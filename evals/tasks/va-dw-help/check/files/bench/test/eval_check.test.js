// 评测的隐藏测试：dw <命令> --help / -h / dw help <命令> 只给这一条命令的帮助。
// 只跑不起服务、不联网、不等输入的命令；画布都在临时目录（DW_CANVASES）。
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const DW = path.join(ROOT, 'bench/bin/dw.js');
const canvases = fs.mkdtempSync(path.join(os.tmpdir(), 'dw-eval-help-'));
after(() => fs.rmSync(canvases, { recursive: true, force: true }));

function dw(...args) {
  const r = spawnSync(process.execPath, [DW, ...args], {
    cwd: ROOT,
    env: { ...process.env, DW_CANVASES: canvases },
    encoding: 'utf8',
    timeout: 20000,
    input: ''
  });
  assert.ok(!r.error, `dw ${args.join(' ')} 没跑完：${r.error?.message}`);
  return { code: r.status, out: r.stdout ?? '', err: r.stderr ?? '' };
}

const norm = (s) => s.replace(/\s+/g, ' ').trim();
const USAGE = /^(\s+)dw ([a-z][\w-]*)/;

/** 整页帮助里每条命令的行：`  dw <命令> …` 和它下面缩进更深的续行。 */
function sections(full) {
  const map = new Map();
  let cur = null;
  let indent = 0;
  for (const line of full.split('\n')) {
    const m = line.match(USAGE);
    if (m) {
      cur = m[2];
      indent = m[1].length;
      if (!map.has(cur)) map.set(cur, []);
      map.get(cur).push(norm(line));
      continue;
    }
    const ind = line.match(/^\s*/)[0].length;
    if (cur && line.trim() && ind > indent) map.get(cur).push(norm(line));
    else cur = null;
  }
  return map;
}

const full = dw('help');
const all = sections(full.out);
const SAFE = ['list', 'frames', 'pull', 'publish', 'rename', 'target', 'review', 'db'];

test('dw help still prints every command', () => {
  assert.equal(full.code, 0);
  assert.ok(all.size >= 20, `整页帮助里该有全部命令：${[...all.keys()].join(' ')}`);
  for (const c of SAFE) assert.ok(all.has(c), `整页帮助里没有 dw ${c}`);
});

function onlyThisOne(c, args) {
  const r = dw(...args);
  const what = `dw ${args.join(' ')}`;
  assert.equal(r.code, 0, `${what} 要正常退出：${r.err}`);
  const lines = r.out.split('\n').map((l) => l.trim()).filter(Boolean);
  const first = lines.map((l) => l.match(/^dw ([a-z][\w-]*)/)).find(Boolean);
  assert.equal(first?.[1], c, `${what} 一开头该是 dw ${c} 的用法：\n${r.out}`);
  const others = lines.filter((l) => {
    const m = l.match(/^dw ([a-z][\w-]*)/);
    return m && m[1] !== c && all.has(m[1]);
  });
  assert.deepEqual(others, [], `${what} 不该有别的命令的用法：\n${r.out}`);
  const out = norm(r.out);
  for (const want of all.get(c)) assert.ok(out.includes(want), `${what} 少了这一行：${want}\n${r.out}`);
  return r.out;
}

for (const c of SAFE) {
  test(`dw ${c} --help, -h and dw help ${c} give only that command`, () => {
    onlyThisOne(c, [c, '--help']);
    onlyThisOne(c, [c, '-h']);
    onlyThisOne(c, ['help', c]);
  });
}

test('indented lines under a command stay with it', () => {
  const pull = norm(onlyThisOne('pull', ['pull', '--help']));
  assert.ok(pull.includes('--from <下载的文件或目录>') && pull.includes('--assets <list_assets.json>'), pull);
  const publish = norm(onlyThisOne('publish', ['help', 'publish']));
  assert.ok(publish.includes('--blob-map <file>') && publish.includes('--record --listing'), publish);
  const target = norm(onlyThisOne('target', ['target', '-h']));
  assert.ok(target.includes('--same-ids：'), target);
});

test('an unknown command is an error; a command without its arguments still is', () => {
  assert.notEqual(dw('help', 'nope').code, 0);
  assert.notEqual(dw('frames').code, 0);
});
