import { History } from "./history.ts";

/** 正在编辑的一篇：改了就记一步，能撤销；`dirty` 表示有没存的改动。 */
export class Buffer {
  text: string;
  dirty = false;
  readonly history: History;

  constructor(text: string, maxHistory = 200) {
    this.text = text;
    this.history = new History(maxHistory);
  }

  edit(next: string): void {
    if (next === this.text) return;
    this.history.push(this.text);
    this.text = next;
    this.dirty = true;
  }

  undo(): boolean {
    const prev = this.history.pop();
    if (prev === undefined) return false;
    this.text = prev;
    this.dirty = true;
    return true;
  }

  markSaved(): void {
    this.dirty = false;
  }
}
