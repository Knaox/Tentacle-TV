/**
 * OÙ EN EST LE FILM, à part de tout le reste : la barre le suit à chaque image, l'écran ne se redessine pas pour autant.
 * Les temps sont ceux du FILM, en secondes.
 */
export interface FilmTime {
  position: number;
  /** Jusqu'où le film est chargé. */
  buffered: number;
  duration: number;
  /** Il avance en ce moment : la barre prolonge d'elle-même entre deux nouvelles. */
  running: boolean;
}

const AT_REST: FilmTime = { position: 0, buffered: 0, duration: 0, running: false };

export class FilmClock {
  private time = AT_REST;
  /** Quand la place du film a été dite pour la dernière fois (ms). */
  private at = 0;
  private readonly listeners = new Set<(time: FilmTime) => void>();

  read = (): FilmTime => this.time;

  set(change: Partial<FilmTime>): void {
    const next = { ...this.time, ...change };
    const { time } = this;
    if (change.position !== undefined) this.at = Date.now();
    if (next.position === time.position && next.buffered === time.buffered && next.duration === time.duration && next.running === time.running) return;
    this.time = next;
    for (const listener of [...this.listeners]) listener(next);
  }

  /** La dernière place dite, et l'heure où elle l'était. */
  sample(): { seconds: number; atMs: number } {
    return { seconds: this.time.position, atMs: this.at };
  }

  reset(): void {
    this.set(AT_REST);
  }

  /** Suit le film ; rend la main levée. L'instant présent est dit tout de suite. */
  follow(listener: (time: FilmTime) => void): () => void {
    this.listeners.add(listener);
    listener(this.time);
    return () => { this.listeners.delete(listener); };
  }
}
