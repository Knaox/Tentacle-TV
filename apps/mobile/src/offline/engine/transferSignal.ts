/** Les bascules d'un transfert en vol : le pilote s'y abonne, un flux figé ne rend pas la main tout seul. */
export class TransferSignal {
  pause = false;
  cancel = false;
  private readonly listeners = new Set<() => void>();

  set(flags: { pause: boolean; cancel: boolean }): void {
    this.pause = flags.pause;
    this.cancel = flags.cancel;
    for (const listener of [...this.listeners]) listener();
  }

  subscribe(listener: () => void): () => void {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  }
}
