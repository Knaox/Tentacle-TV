/**
 * La tranche verticale, vue d'une PAGE WEB : le cœur en WebAssembly dans un
 * Worker, par l'habit web du paquet — règle pure, base SQLite PERSISTANTE
 * (OPFS), appel HTTP depuis le Worker, évènement, 200 cartes.
 *
 *   core/tools/probe/web/build.sh   puis servir le dossier indiqué, en http://localhost
 *
 * Chaque rechargement ajoute une ligne à la base : `rows` qui monte prouve que
 * la base survit à la page. `?jellyfin=<adresse>` essaie en plus un Jellyfin
 * réel (il doit accepter l'origine de la page : CORS).
 */
import { ask, createCoreDoor } from "../../../../packages/core/src/door";
import { webCoreHabit } from "../../../../packages/core/src/web/webHabit";

const worker = new Worker(new URL("./coreWorker.js", import.meta.url), { type: "module" });
const door = createCoreDoor(
  webCoreHabit({
    worker,
    glueUrl: new URL("./wasm/tentacle_core.js", import.meta.url).href,
    wasmUrl: new URL("./wasm/tentacle_core_bg.wasm", import.meta.url).href,
  }),
);

async function probe(): Promise<Record<string, unknown>> {
  const report: Record<string, unknown> = {};
  const before = performance.now();
  report.start = await door.start({ databasePath: "core.db", databaseVfs: "opfs" });
  report.startMs = Math.round(performance.now() - before);
  const events: string[] = [];
  door.subscribe((event) => events.push(event.type));

  const rule = await ask(door, { domain: "capabilities", type: "resolve", source: { version: "1.30.0" } });
  report.rule = rule.ok ? rule.data.newestMissingSince : rule.code;

  const storage = await ask(door, { domain: "probe", type: "storage", key: `visite-${Date.now()}`, value: "42" });
  report.storage = storage.ok ? storage.data : storage.code;

  // Un faux Jellyfin servi par la même origine : `fetch` depuis le Worker.
  const local = await ask(door, { domain: "session", type: "serverInfo", baseUrl: location.origin });
  report.fetchSameOrigin = local.ok ? { version: local.data.version, ready: local.data.ready } : local.code;
  report.events = events;

  const jellyfin = new URLSearchParams(location.search).get("jellyfin");
  if (jellyfin) {
    const info = await ask(door, { domain: "session", type: "serverInfo", baseUrl: jellyfin });
    report.jellyfin = info.ok ? { version: info.data.version, ready: info.data.ready } : info.code;
  }

  const durations: number[] = [];
  for (let i = 0; i < 60; i++) {
    const start = performance.now();
    const cards = await ask(door, { domain: "probe", type: "cards", count: 200 });
    durations.push(performance.now() - start);
    if (!cards.ok) throw new Error("cartes refusées");
  }
  durations.sort((a, b) => a - b);
  report.cards200 = { medianMs: +durations[30]!.toFixed(2), p95Ms: +durations[57]!.toFixed(2) };
  return report;
}

const target = document.getElementById("report")!;
probe().then(
  (report) => {
    target.textContent = JSON.stringify(report, null, 2);
  },
  (error: unknown) => {
    target.textContent = `échec : ${String(error)}`;
  },
);
