import { normalize, squash, truncate } from "./text.ts";

export type Card = { id: string; front: string; back: string; tags: string[] };

/** 列表里每张卡片的标题：正面的第一行，最多 12 个字。 */
export function titleOf(card: Card): string {
  return truncate(squash(card.front.split("\n")[0] ?? ""), 12);
}

/** 搜卡片：正面、背面、标签里有这个词就算。 */
export function searchCards(cards: Card[], query: string): Card[] {
  const q = normalize(query);
  if (!q) return [];
  return cards.filter((c) => [c.front, c.back, ...c.tags].some((f) => normalize(f).includes(q)));
}
