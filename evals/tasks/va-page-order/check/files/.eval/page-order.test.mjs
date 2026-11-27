// 隐藏测试：重跑一页的生成器，canvas.json 里这一页的画板、便签留在原来的位置。只比键的先后，不比字节。
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, writeFileSync, readFileSync, existsSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { writePage } from '../canvases/_lib/page.mjs';

const html = (t) => `<!doctype html><title>${t}</title>`;
const board = (title, x) => ({ x, y: 0, w: 400, h: 300, title });

// 键的先后不合任何一种排法：不按名字、不按页、也不是生成器给的先后。
function project({ shared = false } = {}) {
  const dir = mkdtempSync(path.join(tmpdir(), 'va-page-order-'));
  const A = shared ? 'Notes-a' : 'A-';
  const B = shared ? 'Notes-b' : 'B-';
  const boards = {
    [`${A}2.dc.html`]: { ...board('A2', 400), page: 'a' },
    [`${B}1.dc.html`]: { ...board('B1', 0), page: 'b' },
    [`${A}1.dc.html`]: { ...board('A1', 0), page: 'a' },
    [`${A}3.dc.html`]: { ...board('A3', 800), page: 'a' },
  };
  const notes = {
    'b-hi': { x: 10, y: 10, text: 'B 的便签', page: 'b' },
    'a-todo': { x: 20, y: 20, text: '要改', page: 'a' },
    'b-later': { x: 30, y: 30, text: '以后', page: 'b' },
    'a-done': { x: 40, y: 40, text: '好了', page: 'a' },
  };
  const canvas = {
    title: 'Demo',
    pages: [{ id: 'a', name: '第一页' }, { id: 'b', name: '第二页' }],
    current: 'b',
    boards,
    notes,
    order: [`${A}2.dc.html`, `${A}1.dc.html`, `${A}3.dc.html`, `${B}1.dc.html`],
  };
  for (const [f, b] of Object.entries(boards)) writeFileSync(path.join(dir, f), html(b.title));
  writeFileSync(path.join(dir, 'canvas.json'), JSON.stringify(canvas, null, 2) + '\n');
  return { dir, canvas, A, B };
}

const read = (dir) => JSON.parse(readFileSync(path.join(dir, 'canvas.json'), 'utf8'));
// 生成器给的先后和 canvas.json 里的不一样
const pageA = (A) => [
  { file: `${A}1.dc.html`, html: html('A1'), ...board('A1', 0) },
  { file: `${A}2.dc.html`, html: html('A2'), ...board('A2', 400) },
  { file: `${A}3.dc.html`, html: html('A3'), ...board('A3', 800) },
];
const notesA = { done: { x: 40, y: 40, text: '好了' }, todo: { x: 20, y: 20, text: '要改' } };

test('内容没变地重跑一页：画板、便签的先后都不动', (t) => {
  const { dir, canvas, A } = project();
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  writePage(dir, { id: 'a', name: '第一页', prefix: A, boards: pageA(A), notes: notesA });
  const after = read(dir);
  assert.deepEqual(Object.keys(after.boards), Object.keys(canvas.boards));
  assert.deepEqual(Object.keys(after.notes), Object.keys(canvas.notes));
  assert.deepEqual(after, canvas, '内容也一点没变');
});

test('重跑两遍也不动', (t) => {
  const { dir, canvas, A } = project();
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  writePage(dir, { id: 'a', name: '第一页', prefix: A, boards: pageA(A), notes: notesA });
  writePage(dir, { id: 'a', name: '第一页', prefix: A, boards: pageA(A), notes: notesA });
  const after = read(dir);
  assert.deepEqual(Object.keys(after.boards), Object.keys(canvas.boards));
  assert.deepEqual(Object.keys(after.notes), Object.keys(canvas.notes));
});

test('这次少了一块板、一张便签：去掉它们，别的留在原来的位置', (t) => {
  const { dir, canvas, A } = project();
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const boards = pageA(A).filter((b) => b.file !== `${A}1.dc.html`);
  writePage(dir, { id: 'a', name: '第一页', prefix: A, boards, notes: { todo: notesA.todo } });
  const after = read(dir);
  assert.deepEqual(Object.keys(after.boards), Object.keys(canvas.boards).filter((k) => k !== `${A}1.dc.html`));
  assert.deepEqual(Object.keys(after.notes), Object.keys(canvas.notes).filter((k) => k !== 'a-done'));
  assert.ok(!existsSync(path.join(dir, `${A}1.dc.html`)), '少了的板文件删掉');
  assert.ok(!after.order.includes(`${A}1.dc.html`));
  assert.deepEqual(after.boards[`${A}2.dc.html`], canvas.boards[`${A}2.dc.html`]);
});

test('改了一块板的位置：值换成新的，先后不动', (t) => {
  const { dir, canvas, A } = project();
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const boards = pageA(A).map((b) => (b.file === `${A}2.dc.html` ? { ...b, x: 1200 } : b));
  writePage(dir, { id: 'a', name: '第一页', prefix: A, boards, notes: notesA });
  const after = read(dir);
  assert.deepEqual(Object.keys(after.boards), Object.keys(canvas.boards));
  assert.equal(after.boards[`${A}2.dc.html`].x, 1200);
  assert.equal(after.boards[`${A}2.dc.html`].page, 'a');
});

test('多了一块新板、一张新便签：加进来，原来的先后不动（新的放哪不管）', (t) => {
  const { dir, canvas, A } = project();
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const boards = [...pageA(A), { file: `${A}4.dc.html`, html: html('A4'), ...board('A4', 1200) }];
  writePage(dir, { id: 'a', name: '第一页', prefix: A, boards, notes: { ...notesA, extra: { x: 0, y: 0, text: '新的' } } });
  const after = read(dir);
  assert.equal(after.boards[`${A}4.dc.html`]?.page, 'a');
  assert.equal(after.notes['a-extra']?.page, 'a');
  assert.deepEqual(Object.keys(after.boards).filter((k) => k !== `${A}4.dc.html`), Object.keys(canvas.boards));
  assert.deepEqual(Object.keys(after.notes).filter((k) => k !== 'a-extra'), Object.keys(canvas.notes));
  assert.ok(existsSync(path.join(dir, `${A}4.dc.html`)));
});

test('别的页的画板（同一个前缀）还是不许拿来用', (t) => {
  const { dir, B } = project({ shared: true });
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const boards = [...pageA('Notes-a'), { file: `${B}1.dc.html`, html: html('抢'), ...board('抢', 0) }];
  assert.throws(() => writePage(dir, { id: 'a', name: '第一页', prefix: 'Notes-', boards, notes: notesA }));
  assert.equal(read(dir).boards[`${B}1.dc.html`].page, 'b');
});
