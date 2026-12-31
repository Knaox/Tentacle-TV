// Jouer sur l'émulateur : installer l'app du passage, les gestes mesurés
// (scénarios du banc), les gestes en clair avec leurs photos, la mémoire.
import fs from "node:fs";
import path from "node:path";
import { sleep } from "../lib/device.mjs";
import { attachedNow } from "../lib/lite/screenViews.mjs";
import { createCapture } from "../lib/lite/capture.mjs";
import { describeLite } from "../lib/lite/liteReport.mjs";
import { createPlayer } from "../lib/play.mjs";
import { summarizeScenario } from "../lib/report.mjs";
import { playMemory } from "./memory.mjs";
import { describeTrace, readTrace } from "./moduleTrace.mjs";
import { BACKEND_PORT, DEVICE_DEV_PORT, PORT, ROOT, UI_BENCH_PORT } from "./paths.mjs";

/** L'app installée, en une ligne : même paquet que le passage d'avant, rien à refaire. */
const stampFile = path.join(ROOT, "installee.json");
/** Change quand ce que la session du banc contient change : une session d'avant est refaite. */
const SESSION = 5;
const installed = () => {
  try {
    return JSON.parse(fs.readFileSync(stampFile, "utf8"));
  } catch {
    return {};
  }
};

/** Une commande libre (`--avec`) a pu changer l'app et sa session (nav-golden y met les siennes) : tout se refera. */
export const forgetInstalled = () => fs.rmSync(stampFile, { force: true });

/**
 * Le tunnel vers le faux serveur, éprouvé DEPUIS l'émulateur. Il peut se rompre en restant dans la liste
 * d'`adb reverse` (vu le 31/12 à 5 h 10 : trois passages sur « Le serveur Tentacle ne répond pas ») : on le refait
 * et on vérifie, sinon le passage s'arrête au lieu de mesurer une page de panne.
 */
function openTunnel(device) {
  const answers = () => {
    try {
      return device.shell(`(printf 'GET /__peek HTTP/1.0\\r\\n\\r\\n'; sleep 2) | timeout 8 nc 127.0.0.1 ${PORT} | head -c 15`).includes("200");
    } catch {
      return false;
    }
  };
  for (let attempt = 0; attempt < 3; attempt++) {
    try {
      device.adb(["reverse", "--remove", `tcp:${PORT}`], { stdio: "pipe" });
    } catch {
      // pas encore ouvert
    }
    device.adb(["reverse", `tcp:${PORT}`, `tcp:${PORT}`]);
    if (answers()) return;
  }
  throw new Error(`l'émulateur ne joint pas le faux serveur sur ${PORT} : ${path.join(ROOT, "relais.log")}, puis \`android.sh --eteindre\` et un nouvel essai`);
}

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
  openTunnel(device);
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
async function openHome(device, images = false) {
  device.setPerf(true);
  // `--images` : l'app relève aussi, à chaque repos, la taille décodée de ses images (`perf/ImageAudit.kt`).
  if (images) device.shell("setprop debug.tentacle.perf 2");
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

/** La vue NATIVE qui porte le focus : sa classe et sa place à l'écran (`dumpsys activity top`). Un cadre blanc absent
 *  de la photo se lit ici : le focus est ailleurs, ou nulle part. */
function focusedView({ device, pkg }) {
  const text = device.adb(["shell", "dumpsys", "activity", "top"]);
  const lines = text.slice(text.lastIndexOf(`ACTIVITY ${pkg}/`)).split("\n");
  const origins = [];
  let found = "aucun focus";
  for (const line of lines) {
    const m = line.match(/^(\s*)([\w.$]+)\{[0-9a-f]+ \S+ (\S+) (-?\d+),(-?\d+)-(-?\d+),(-?\d+)/);
    if (!m) continue;
    const depth = m[1].length;
    while (origins.length && origins.at(-1).depth >= depth) origins.pop();
    const base = origins.at(-1) ?? { x: 0, y: 0 };
    const at = { depth, x: base.x + Number(m[4]), y: base.y + Number(m[5]) };
    origins.push(at);
    if (/^.?F/.test(m[3])) found = `${m[2].split(".").pop()} ${at.x},${at.y} ${m[6] - m[4]}×${m[7] - m[5]}`;
  }
  return found;
}

function shoot(context, name) {
  const file = path.join(context.out, `${name}.png`);
  context.device.screencap(file);
  console.log(`✓ ${file} · focus : ${focusedView(context)}`);
  if (context.options.images) describeImages(context.device);
}

/** Le dernier relevé des images montées : leur poids, et celles qui dépassent leur cadre de plus d'un dixième. */
function describeImages(device) {
  const log = device.adb(["logcat", "-d", "-v", "raw", "-s", "TentaclePerf:I"]).split("[perf-img] ").slice(1).map((l) => l.trim());
  const from = log.findLastIndex((l) => l.startsWith("début"));
  if (from < 0) return console.log("  images : aucun relevé (app native sans `perf/ImageAudit`, ou page encore en mouvement)");
  const [, count, kb] = log[from].split(" ");
  const rows = log.slice(from + 1).filter((l) => /^\d/.test(l)).map((l) => {
    const [frame, decoded, config, where, uri] = l.split(" ");
    const [fw, fh] = frame.split("x").map(Number);
    const [dw, dh] = decoded.split("x").map(Number);
    return { frame, decoded, config, where, uri, over: Math.min(dw / Math.max(1, fw), dh / Math.max(1, fh)) };
  });
  console.log(`  images : ${count} montées, ${(Number(kb) / 1024).toFixed(1)} Mo décodés`);
  for (const r of rows.filter((r) => r.over > 1.1)) console.log(`    trop grande × ${r.over.toFixed(2)} : cadre ${r.frame}, décodée ${r.decoded} ${r.config} (${r.where}) ${String(r.uri).replace(/https?:\/\/[^/]+/, "").slice(0, 110)}`);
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
    else if (gesture.kind === "memory") results.push(await playMemory(context, { player, capture, openHome }));
    else if (gesture.kind === "modules") results.push(await playModules(context));
    else {
      player.applyFixtures(jeux ?? ["base/vigie-off"]);
      const { launchMs, readyMs } = await openHome(device, Boolean(options.images));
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
