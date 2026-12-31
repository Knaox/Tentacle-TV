// Jouer sur l'émulateur : installer l'app du passage, les gestes mesurés
// (scénarios du banc), les gestes en clair avec leurs photos, la mémoire.
import fs from "node:fs";
import path from "node:path";
import { sleep } from "../lib/device.mjs";
import { attachedNow } from "../lib/lite/screenViews.mjs";
import { createCapture } from "../lib/lite/capture.mjs";
import { describeLite } from "../lib/lite/liteReport.mjs";
import { playEndurance } from "../lib/lite/route.mjs";
import { hostLoad } from "../lib/lite/throttle.mjs";
import { createPlayer } from "../lib/play.mjs";
import { summarizeScenario } from "../lib/report.mjs";
import { describeTrace, readTrace } from "./moduleTrace.mjs";
import { BACKEND_PORT, DEVICE_DEV_PORT, PORT, ROOT, UI_BENCH_PORT } from "./paths.mjs";

/** L'app installée, en une ligne : même paquet que le passage d'avant, rien à refaire. */
const stampFile = path.join(ROOT, "installee.json");
/** Change quand ce que la session du banc contient change : une session d'avant est refaite. */
const SESSION = 2;
const installed = () => {
  try {
    return JSON.parse(fs.readFileSync(stampFile, "utf8"));
  } catch {
    return {};
  }
};

export async function installApp({ device, options, at }, app, { compile }) {
  const present = device.shell("pm list packages com.tentacletv.mobile.perf").includes(".perf");
  let state = present ? installed() : {};
  if (options["sans-session"]) {
    if (present) device.shell("pm clear com.tentacletv.mobile.perf");
    state = { ...state, session: null };
  } else if (state.session !== SESSION || options.neuf) {
    await device.writeSession({ debugApk: app.debugApk, port: PORT });
    state = { session: SESSION };
  }
  device.adb(["reverse", `tcp:${PORT}`, `tcp:${PORT}`]);
  device.adb(["reverse", `tcp:${DEVICE_DEV_PORT}`, `tcp:${UI_BENCH_PORT}`]);
  if (state.stamp !== app.stamp) {
    device.install(app.apk);
    state = { ...state, stamp: app.stamp, compiled: false };
  }
  if (compile && !state.compiled) {
    device.compileProfile();
    state.compiled = true;
  }
  fs.writeFileSync(stampFile, JSON.stringify(state));
  console.log(`  app installée (${at()})`);
}

/** Lance l'app et attend l'accueil. Rend ce que le mode de mesure en dit. */
async function openHome(device) {
  device.setPerf(true);
  device.forceStop();
  device.clearLog();
  const launchMs = device.launch();
  const ready = await device.waitReady("accueil", 45_000);
  return { launchMs, readyMs: ready?.sinceProcessMs ?? null };
}

/** Les plantages de l'app depuis le dernier effacement du journal, pour ne jamais photographier un écran mort sans le dire. */
function crashes(device) {
  const out = device.adb(["logcat", "-d", "-s", "AndroidRuntime:E", "ReactNativeJS:E", "libc:F", "DEBUG:F"]);
  return out.split("\n").filter((line) => /FATAL|Error|signal|Invariant/.test(line)).map((line) => line.slice(0, 260)).slice(0, 6);
}

function shoot(context, name) {
  const file = path.join(context.out, `${name}.png`);
  context.device.screencap(file);
  console.log(`✓ ${file}`);
}

export async function playGestures(context, gestures) {
  if (!gestures.length) return;
  const { device, options, serial, pkg, out } = context;
  const capture = createCapture(serial, pkg);
  const player = createPlayer({ device, backendPort: BACKEND_PORT, host: { measuring: (fn) => fn() } });
  const jeux = options.jeux ? options.jeux.split(",") : null;
  const results = [];
  for (const gesture of gestures) {
    if (gesture.kind === "scenario") results.push(await playMeasured(context, { ...gesture.scenario, ...(jeux ? { fixtures: jeux } : {}) }, player, capture));
    else if (gesture.kind === "memory") results.push(await playMemory(context, player, capture));
    else if (gesture.kind === "modules") results.push(await playModules(context));
    else {
      player.applyFixtures(jeux ?? ["base/vigie-off"]);
      const { launchMs, readyMs } = await openHome(device);
      console.log(readyMs ? `  accueil prêt en ${Math.round(readyMs)} ms (première image ${launchMs} ms)` : "  l'accueil ne s'est pas dit prêt (normal sans session) : on joue quand même");
      for (const part of gesture.parts) {
        if (part.keys.length) device.keys(...part.keys);
        if (part.photo) shoot(context, part.photo);
      }
    }
    for (const line of crashes(device)) console.log(`  ⚠ journal : ${line}`);
  }
  const measured = results.filter(Boolean);
  if (measured.length) fs.writeFileSync(path.join(out, "mesures.json"), JSON.stringify({ date: new Date().toISOString(), niveau: options.niveau ?? "auto", results: measured }, null, 1));
}

async function playMeasured({ device, options, pkg, out }, scenario, player, capture) {
  device.setPerf(true);
  const played = [];
  for (let i = 0; i < Number(options.fois ?? 2); i++) {
    const round = await player.playChecked(scenario, i === 0 ? { shotFile: path.join(out, `${scenario.id}-avant.png`) } : {});
    if (scenario.cold) console.log(`  démarrage ${i + 1} : première image ${round.launchMs} ms · accueil prêt ${Math.round(round.readyMs)} ms · charge du Mac ${round.hostLoad.join(" → ")}`);
    played.push({ ...round, gfxFull: capture.gfx(), memory: capture.meminfo(), attached: attachedNow(device, pkg) });
  }
  device.screencap(path.join(out, `${scenario.id}-apres.png`));
  const summary = summarizeScenario(scenario, played);
  const screen = { ...summary, gfxFull: played.map((r) => r.gfxFull), memory: played.map((r) => r.memory), attached: played.map((r) => r.attached) };
  console.log(describeLite(screen));
  return { ...screen, rounds: played.map(({ records: _records, ...round }) => round) };
}

/** `memoire` : au repos, puis après `--fois` tours de navigation (rangées, fiche, films). */
async function playMemory({ device, options, pkg }, player, capture) {
  player.applyFixtures(["base/vigie-off"]);
  await openHome(device);
  await sleep(10_000);
  const samples = [];
  const sample = (label) => {
    const app = capture.meminfo();
    const views = attachedNow(device, pkg);
    samples.push({ label, hostLoad: hostLoad(), app, attached: views, system: capture.system() });
    console.log(`  ${label} : ${app.totalPss} Mo (Java ${app.javaHeap}, natif ${app.nativeHeap}, autre ${app.privateOther}, code ${app.code}) · vues ${app.views} dont attachées ${views.views} · libre ${samples.at(-1).system.availableMb} Mo`);
  };
  sample("repos");
  for (let loop = 1; loop <= Number(options.fois ?? 3); loop++) {
    const drift = await playEndurance(device);
    if (!device.pid()) {
      console.log(`  ✗ l'app a été tuée au tour ${loop}`);
      break;
    }
    if (drift) {
      console.log(`  ✗ dérive au tour ${loop} : ${drift}`);
      break;
    }
    sample(`tour ${loop}`);
  }
  return { id: "memoire", samples };
}

/** `modules` : ce que le JavaScript évalue au lancement (`moduleTrace.mjs`). */
async function playModules({ device, app, out }) {
  await openHome(device);
  await sleep(14_000);
  const log = device.adb(["logcat", "-d", "-v", "raw", "-s", "ReactNativeJS:V"]);
  const trace = readTrace(log, JSON.parse(fs.readFileSync(path.join(path.dirname(app.apk), "modules.json"), "utf8")));
  if (!trace) throw new Error("l'app n'a pas écrit sa liste de modules");
  console.log(describeTrace(trace));
  fs.writeFileSync(path.join(out, "modules.json"), JSON.stringify(trace));
  return { id: "modules", entryMs: trace.entryMs, modules: trace.modules, atEntry: trace.atEntry, groups: trace.groups };
}
