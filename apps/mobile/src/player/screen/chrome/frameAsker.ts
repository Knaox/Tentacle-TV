/**
 * Les vignettes sous le doigt : une demande à la fois. Pendant qu'elle est en route, seule la DERNIÈRE place voulue se garde —
 * un doigt rapide n'en laisse pas trente derrière lui.
 */
export class LatestOnly<T> {
  private busy = false;
  private next: { value: T } | null = null;
  private stopped = false;

  constructor(private readonly work: (value: T) => Promise<unknown>) {}

  want(value: T): void {
    if (this.stopped) return;
    if (this.busy) { this.next = { value }; return; }
    this.busy = true;
    void this.work(value).catch(() => undefined).finally(() => {
      this.busy = false;
      const { next } = this;
      this.next = null;
      if (next) this.want(next.value);
    });
  }

  stop(): void {
    this.stopped = true;
    this.next = null;
  }
}
