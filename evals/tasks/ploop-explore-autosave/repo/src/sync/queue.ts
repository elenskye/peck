/** 同步队列：同一篇连着改几次只留最后一次，失败的放回队尾、最多重试 3 次。 */
export type Job = { id: string; text: string; tries: number };

export class SyncQueue {
  private jobs: Job[] = [];

  enqueue(id: string, text: string): void {
    this.jobs = this.jobs.filter((j) => j.id !== id);
    this.jobs.push({ id, text, tries: 0 });
  }

  async flush(send: (j: Job) => Promise<void>): Promise<string[]> {
    const failed: string[] = [];
    const batch = this.jobs;
    this.jobs = [];
    for (const j of batch) {
      try {
        await send(j);
      } catch {
        if (j.tries + 1 < 3) this.jobs.push({ ...j, tries: j.tries + 1 });
        else failed.push(j.id);
      }
    }
    return failed;
  }

  get length(): number {
    return this.jobs.length;
  }
}
