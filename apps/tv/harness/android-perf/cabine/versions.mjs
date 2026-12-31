#!/usr/bin/env node
// Plusieurs versions de l'app en ALTERNANCE, dans un seul passage sur
// l'émulateur : la seule comparaison de temps qui vaille sur un Mac partagé.
// À lancer sous la cabine :
//
//   android.sh "<worktree>" --tag=versions --avec node <ce fichier> nom=<apk> nom=<apk>… [--tours=2] [--froids=3]
//
// Par version et par tour : l'app installée et compilée par son profil, un
// lancement perdu (caches), puis `froids` lancements mesurés, et la mémoire dix
// secondes après le dernier. Le tableau final prend les médianes.
import { execFileSync } from "node:child_process";
import os from "node:os";
import path from "node:path";
import { createDevice, PACKAGE, sleep } from "../lib/device.mjs";
import { createCapture } from "../lib/lite/capture.mjs";
import { attachedNow } from "../lib/lite/screenViews.mjs";
import { applyThrottle, hostLoad, qemuPidOf } from "../lib/lite/throttle.mjs";
import { cpuDelta } from "../lib/report.mjs";

const args = process.argv.slice(2);
const option = (name, fallback) => Number(args.find((a) => a.startsWith(`--${name}=`))?.split("=")[1] ?? fallback);
const apps = args.filter((a) => !a.startsWith("--")).map((a) => {
  // `nom=<apk>#<effet>` : la même app, un effet coupé (`debug.tentacle.fx`, app de mesure seulement).
  const [apk, off = ""] = a.slice(a.indexOf("=") + 1).split("#");
  return { name: a.slice(0, a.indexOf("=")), apk, off: off.split(",").filter(Boolean), cold: [], rest: [] };
});
const device = createDevice();
const capture = createCapture(device.serial, PACKAGE);
/** Ce qu'un téléviseur reçoit : l'APK sans les bibliothèques des autres architectures (le Play Store les retire). */
const delivered = (apk) => {
  const rows = execFileSync("unzip", ["-v", apk], { encoding: "utf8", maxBuffer: 64 << 20 }).split("\n").map((l) => l.trim().split(/\s+/)).filter((c) => c.length === 8 && /^\d+$/.test(c[0]));
  return rows.filter(([, , , , , , , name]) => !name.startsWith("lib/") || name.startsWith("lib/arm64-v8a/")).reduce((n, [, , size]) => n + Number(size), 0) / 1048576;
};
const median = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];

/** Un lancement ; s'il n'atteint pas l'accueil en une minute, la photo de l'écran où il s'est arrêté, et on continue. */
async function launch(name) {
  device.forceStop();
  device.clearLog();
  const first = device.launch();
  const ready = await device.waitReady("accueil", 60_000);
  if (!ready) {
    const file = path.join(os.homedir(), `.cache/tentacle-test/tv-vagues/photos-android/versions-${name}-bloque-${Date.now()}.png`);
    device.screencap(file);
    console.log(`  ✗ ${name} : l'accueil ne s'est pas dit prêt en une minute (processus ${device.pid() ? "vivant" : "mort"}) — ${file}`);
    return null;
  }
  return { first, ready: Math.round(ready.sinceProcessMs), load: hostLoad() };
}

device.setPerf(true);
// Pendant les lancements mesurés, l'émulateur ne tourne que sur les cœurs ÉCONOMES du Mac : les mêmes pour toutes les
// versions (sans quoi le même lancement va du simple au quintuple), et trois fois plus lents, donc plus près d'une petite box.
const onSlowCores = async (work) => {
  const lift = applyThrottle(qemuPidOf(device.serial), "ecoe");
  try {
    return await work();
  } finally {
    lift();
  }
};
for (let tour = 0; tour < option("tours", 2); tour++) {
  // Un tour dans un sens, le suivant dans l'autre : une dérive du Mac touche les deux bouts à parts égales.
  for (const app of tour % 2 ? [...apps].reverse() : apps) {
    device.install(app.apk);
    device.setFx(app.off);
    device.compileProfile();
    await launch(app.name);
    const cpu = await onSlowCores(async () => {
      for (let i = 0; i < option("froids", 3); i++) {
        const cold = await launch(app.name);
        if (cold) app.cold.push(cold);
        else app.stuck = (app.stuck ?? 0) + 1;
      }
      // Le temps processeur des fils depuis la naissance du processus.
      await sleep(5000);
      return cpuDelta({}, device.threadCpu());
    });
    await sleep(7000);
    app.rest.push({ ...capture.meminfo(), attached: attachedNow(device, PACKAGE).views, cpu, chromium: device.adb(["logcat", "-d", `--pid=${device.pid()}`]).includes("WebViewFactory") });
    const last = app.cold.at(-1) ?? { first: NaN, ready: NaN, load: hostLoad() };
    const rest = app.rest.at(-1);
    console.log(`  ${app.name.padEnd(10)} prêt ${last.ready} ms (première image ${last.first}) · UI ${Math.round(cpu.ui)} ms, JS ${Math.round(cpu.js)} ms · ${rest.totalPss} Mo, ${rest.attached} vues · charge ${last.load}`);
  }
}
device.setFx([]);
const line = (label, pick) => `| ${label} | ${apps.map((app) => pick(app)).join(" | ")} |`;
const mid = (app, key) => median(app.rest.map((r) => r[key]));
const table = [
  `| | ${apps.map((app) => app.name).join(" | ")} |`,
  `|---|${apps.map(() => "---").join("|")}|`,
  line("App livrée à un téléviseur (Mo)", (app) => delivered(app.apk).toFixed(1)),
  line("Lancements restés sans accueil", (app) => app.stuck ?? 0),
  line("Première image (ms)", (app) => median(app.cold.map((c) => c.first))),
  line("Accueil prêt (ms)", (app) => median(app.cold.map((c) => c.ready))),
  line("Fil d'interface au démarrage (ms de processeur)", (app) => Math.round(median(app.rest.map((r) => r.cpu.ui)))),
  line("JavaScript au démarrage (ms de processeur)", (app) => Math.round(median(app.rest.map((r) => r.cpu.js)))),
  line("Tout le processus (ms de processeur)", (app) => Math.round(median(app.rest.map((r) => Object.values(r.cpu).reduce((a, b) => a + b, 0))))),
  line("Mémoire au repos (Mo)", (app) => mid(app, "totalPss")),
  line("— tas Java", (app) => mid(app, "javaHeap")),
  line("— tas natif", (app) => mid(app, "nativeHeap")),
  line("— code", (app) => mid(app, "code")),
  line("— autre (JavaScript)", (app) => mid(app, "privateOther")),
  line("Chromium chargé au démarrage", (app) => (app.rest.some((r) => r.chromium) ? "oui" : "non")),
  line("Vues montées", (app) => mid(app, "attached")),
].join("\n");
console.log(`\n${table}`);
