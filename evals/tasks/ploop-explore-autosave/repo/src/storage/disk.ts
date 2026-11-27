/** 笔记存成「标题\n\n正文」；读的时候第一段是标题。 */
export type Note = { id: string; title: string; body: string; updatedAt: number };

export function serialize(n: Note): string {
  return `${n.title.trim()}\n\n${n.body}`;
}

export function parse(id: string, text: string, updatedAt: number): Note {
  const i = text.indexOf("\n\n");
  if (i < 0) return { id, title: text.trim(), body: "", updatedAt };
  return { id, title: text.slice(0, i).trim(), body: text.slice(i + 2), updatedAt };
}
