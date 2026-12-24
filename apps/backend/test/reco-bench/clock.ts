/**
 * L'horloge du banc : elle DÉMARRE au jour du banc et avance normalement. Les
 * requêtes TMDB portent la date du jour (« sorti au plus tard… ») : sans elle, la
 * bande enregistrée hier ne se relirait plus aujourd'hui, et deux passages ne se
 * compareraient pas.
 */
export function installBenchClock(startMs: number): void {
  const RealDate = Date;
  const offset = startMs - RealDate.now();
  class BenchDate extends RealDate {
    constructor(...args: unknown[]) {
      if (args.length === 0) super(RealDate.now() + offset);
      else super(...(args as [number]));
    }
    static override now(): number {
      return RealDate.now() + offset;
    }
  }
  globalThis.Date = BenchDate as DateConstructor;
}
