import { tokenize } from "./tokenize.ts";
import type { Note } from "../storage/disk.ts";

/** 搜索：每个词都要出现，标题里出现的排前面。 */
export function searchNotes(notes: Note[], query: string): Note[] {
  const words = tokenize(query);
  if (!words.length) return [];
  const hits = notes.filter((n) => {
    const all = new Set(tokenize(`${n.title} ${n.body}`));
    return words.every((w) => all.has(w));
  });
  const inTitle = (n: Note) => words.filter((w) => tokenize(n.title).includes(w)).length;
  return hits.sort((a, b) => inTitle(b) - inTitle(a) || b.updatedAt - a.updatedAt);
}
