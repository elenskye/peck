/** 撤销栈：最多留 `max` 步，满了丢最早的。 */
export class History {
  private steps: string[] = [];
  private readonly max: number;

  constructor(max: number) {
    this.max = max;
  }

  push(s: string): void {
    this.steps.push(s);
    if (this.steps.length > this.max) this.steps.shift();
  }

  pop(): string | undefined {
    return this.steps.pop();
  }

  get size(): number {
    return this.steps.length;
  }
}
