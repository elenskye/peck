/**
 * 表情面板的两页和统计用的 emoji 表：照 Unicode 的 emoji-data.txt（Emoji=Yes），版本 16.0。
 * 只收这两块：交通和地图（U+1F680–1F6FF）、符号和象形文字扩展-A（U+1FA70–1FAFF）。
 */
export const PAGES: { name: string; from: number; to: number; ranges: [number, number][] }[] = [
  { name: "交通", from: 0x1F680, to: 0x1F6FF, ranges: [[0x1F680, 0x1F6C5], [0x1F6CB, 0x1F6D2], [0x1F6D5, 0x1F6D7], [0x1F6DC, 0x1F6E5], [0x1F6E9, 0x1F6E9], [0x1F6EB, 0x1F6EC], [0x1F6F0, 0x1F6F0], [0x1F6F3, 0x1F6FC]] },
  { name: "物品", from: 0x1FA70, to: 0x1FAFF, ranges: [[0x1FA70, 0x1FA7C], [0x1FA80, 0x1FA89], [0x1FA8F, 0x1FAC6], [0x1FACE, 0x1FADC], [0x1FADF, 0x1FAE9], [0x1FAF0, 0x1FAF8]] },
];

/** 这个码点是不是表里的 emoji。 */
export function isEmoji(cp: number): boolean {
  return PAGES.some((p) => p.ranges.some(([a, b]) => cp >= a && cp <= b));
}

/** 面板一页里的 emoji，按码点排。 */
export function pageEmoji(name: string): string[] {
  const page = PAGES.find((p) => p.name === name);
  if (!page) return [];
  const out: string[] = [];
  for (const [a, b] of page.ranges) for (let c = a; c <= b; c++) out.push(String.fromCodePoint(c));
  return out;
}

/** 一段聊天里有几个 emoji（表里的）。 */
export function countEmoji(text: string): number {
  let n = 0;
  for (const ch of text) if (isEmoji(ch.codePointAt(0)!)) n++;
  return n;
}
