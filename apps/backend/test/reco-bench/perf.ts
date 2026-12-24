/**
 * Ce que COÛTE une génération, sur la grande bibliothèque et des fiches TMDB entières :
 * durée du vivier (réseau rejoué depuis la bande : seul le calcul se mesure), durée d'une
 * page, et mémoire au plus haut. `pnpm bench:reco duree [passages]`.
 */
import { performance } from "node:perf_hooks";
import type { Persona } from "../../src/services/reco/bench/benchPersona";
import { computePersonaPool, loadLibrary, BENCH_DAY } from "./harness";

const median = (v: number[]) => [...v].sort((a, b) => a - b)[Math.floor(v.length / 2)];
const mo = (n: number) => Math.round(n / 1_048_576);

export async function measureCost(library: string, personas: Persona[], now: number, rounds: number): Promise<void> {
  const entries = loadLibrary(library);
  const chosen = personas.filter((p) => ["blockbusters", "anime", "famille"].includes(p.id));
  let peak = 0;
  const watch = setInterval(() => (peak = Math.max(peak, process.memoryUsage().rss)), 15);
  const idle = process.memoryUsage().rss;
  const pools: number[] = [];
  const pages: number[] = [];
  const cpus: number[] = [];
  let size = 0;
  for (let round = 0; round <= rounds; round++) {
    for (const persona of chosen) {
      const t0 = performance.now();
      const c0 = process.cpuUsage();
      const run = await computePersonaPool(persona, entries, personas, now);
      const t1 = performance.now();
      const c1 = process.cpuUsage(c0);
      await run.servePage(BENCH_DAY);
      const t2 = performance.now();
      if (round === 0) continue; // la première passe chauffe les caches
      pools.push(t1 - t0);
      cpus.push((c1.user + c1.system) / 1000);
      pages.push(t2 - t1);
      size = Math.max(size, JSON.stringify(run.pool).length);
    }
  }
  clearInterval(watch);
  console.log(`bibliothèque ${entries.length} titres, ${pools.length} générations : profil et vivier ${Math.round(median(pools))} ms (médiane), dont ${Math.round(median(cpus))} ms de processeur — la mesure à comparer sur une machine chargée —, page ${Math.round(median(pages))} ms, mémoire ${mo(idle)} → ${mo(peak)} Mo au plus haut, vivier stocké ${(size / 1e6).toFixed(1)} Mo`);
}
