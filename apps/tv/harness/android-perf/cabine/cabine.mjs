#!/usr/bin/env node
// La cabine Android : l'app d'un worktree, en Release, sur l'émulateur Android
// TV 2 Go partagé par toutes les sessions — photos et mesures. Mode d'emploi :
// ~/.cache/tentacle-test/tv-vagues/android.md
import { spawn } from "node:child_process";
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";
import { forgetNative, storeNative, nativeHash, worktreeApk } from "./build.mjs";
import { AVD, BACKEND_PORT, PHOTOS, PORT, ROOT } from "./paths.mjs";
import { queueLength, takeEmulator } from "./queue.mjs";
import { ensureBackend, ensureEmulator, stopService } from "./services.mjs";

const VALUED = new Set(["films", "natif-de", "niveau", "fois", "jeux", "gestes", "tag"]);
const words = process.argv.slice(2);
const after = words.indexOf("--avec");
const command = after >= 0 ? words.splice(after).slice(1) : null;
const options = {};
const asked = [];
for (const word of words) {
  const option = word.match(/^--([\w-]+)(?:=(.*))?$/);
  if (!option) asked.push(word);
  else if (VALUED.has(option[1]) && option[2] === undefined) throw new Error(`--${option[1]}=<valeur>`);
  else options[option[1]] = option[2] ?? true;
}
const started = Date.now();
const at = () => `${Math.round((Date.now() - started) / 1000)} s`;

async function main() {
  const [first, ...gestures] = asked;
  fs.mkdirSync(ROOT, { recursive: true });
  if (options.eteindre) {
    await takeEmulator("extinction");
    if (queueLength()) return console.log("d'autres attendent : l'émulateur reste allumé");
    const { stopAvd } = await import("../lib/lite/avd.mjs");
    stopAvd(AVD);
    for (const name of ["serveur", "relais"]) stopService(name);
    return console.log("émulateur et faux serveur éteints");
  }
  const worktree = first && fs.existsSync(first) ? fs.realpathSync(first) : null;
  if (!worktree || !fs.existsSync(path.join(worktree, "apps/tv/index.js"))) throw new Error("premier argument : le chemin d'un worktree");
  if (options.ranger) return console.log(storeNative(nativeHash(worktree), ...["release/app-release.apk", "debug/app-debug.apk"].map((f) => path.join(worktree, "apps/tv/android/app/build/outputs/apk", f)), worktree));
  const { chosen, scenarios } = await readGestures(gestures);
  if (options.natif) forgetNative(worktree);
  const name = path.basename(worktree);
  const main = path.dirname(execFileSync("git", ["-C", worktree, "rev-parse", "--path-format=absolute", "--git-common-dir"], { encoding: "utf8" }).trim());
  const needsApp = command || chosen.some((g) => g.kind !== "scenes");
  const scenes = chosen.filter((g) => g.kind === "scenes");

  // Construire se fait AVANT de prendre l'émulateur : personne n'attend un paquet.
  const app = needsApp ? await worktreeApk(worktree, { trace: Boolean(options.modules), borrowed: options["natif-de"] ?? null }) : null;
  const bench = scenes.length ? await worktreeApk(worktree, { bench: true, borrowed: options["natif-de"] ?? null }) : null;

  await takeEmulator(name);
  const serial = await ensureEmulator();
  process.env.ANDROID_SERIAL = serial;
  process.env.PERF_PORT = String(PORT);
  process.env.PERF_BACKEND_PORT = String(BACKEND_PORT);
  const { createDevice, PACKAGE } = await import("../lib/device.mjs");
  const { keysDex } = await import("../lib/benchSetup.mjs");
  const device = createDevice(serial);
  // Une séquence de touches laissée en route par le passage d'avant : arrêtée, elle jouerait dans le nôtre.
  const silence = () => device.shell("pkill -f 'perf-key[s].dex' || true");
  silence();
  device.pushKeys(keysDex());
  const out = path.join(PHOTOS, options.tag ? `${name}-${options.tag}` : name);
  fs.mkdirSync(out, { recursive: true });
  console.log(`▶ ${name} · ${device.describe()} · 2 Go · niveau ${options.niveau ?? "auto"} (${at()})`);
  const context = { worktree, main, app, device, serial, out, options, scenarios, pkg: PACKAGE, at };
  const { forgetInstalled, installApp, playGestures } = await import("./play.mjs");
  device.setTier(options.niveau ?? "auto");
  try {
    if (app) {
      await ensureBackend(worktree);
      await installApp(context, app, { compile: Boolean(command) || chosen.some((g) => g.measured) });
      if (command) {
        forgetInstalled();
        await hold(command, silence);
      }
      await playGestures(context, chosen.filter((g) => g.kind !== "scenes"));
    }
    if (bench) {
      await installApp(context, bench, { compile: false });
      const { shootScenes } = await import("./scenes.mjs");
      await shootScenes(context, scenes.map((g) => g.value));
    }
  } finally {
    device.setTier("auto");
    device.setPerf(false);
    device.forceStop();
  }
  console.log(`■ ${out} (${at()})`);
}

/** `--avec <commande…>` : la commande de la session, l'émulateur tenu pour elle (dix minutes au plus). */
async function hold(argv, silence) {
  // Son propre groupe : passé le temps, tout ce qu'elle a lancé s'arrête avec elle.
  const child = spawn(argv[0], argv.slice(1), { stdio: "inherit", env: process.env, detached: true });
  const limit = setTimeout(() => {
    console.log("✗ dix minutes passées : l'émulateur est rendu aux autres");
    process.kill(-child.pid);
  }, 600_000);
  const code = await new Promise((resolve, reject) => {
    child.on("error", reject);
    child.on("close", resolve);
  });
  clearTimeout(limit);
  silence();
  if (code) process.exitCode = code;
}

async function readGestures(gestures) {
  const { SCENARIOS } = await import("../lib/scenarios.mjs");
  const { PAGES } = await import("./pages.mjs");
  const { parseSentence } = await import("./steps.mjs");
  // `--gestes=<fichier.mjs>` : les vôtres (`export const SCENARIOS = [...]`), au format de lib/scenarios.mjs.
  const own = options.gestes ? (await import(pathToFileURL(path.resolve(options.gestes)))).SCENARIOS : [];
  const scenarios = [...own, ...SCENARIOS];
  if (options.list || (!gestures.length && !command)) {
    for (const s of scenarios) console.log(`${s.id.padEnd(22)} ${s.title}`);
    for (const [id, sentence] of Object.entries(PAGES)) console.log(`page:${id.padEnd(17)} ${sentence}`);
    process.exit(0);
  }
  const chosen = gestures.flatMap((g) => (g.includes(" ") ? [g] : g.split(","))).map((g) => {
    if (g.startsWith("scene:")) return { kind: "scenes", value: g.slice(6) };
    if (g.startsWith("page:")) {
      if (!PAGES[g.slice(5)]) throw new Error(`page inconnue : ${g.slice(5)} (--list)`);
      return { kind: "sentence", id: g.slice(5), parts: parseSentence(PAGES[g.slice(5)]) };
    }
    if (g === "modules") return (options.modules = true) && { kind: "modules", measured: true };
    if (g === "memoire") return { kind: "memory", measured: true };
    const scenario = scenarios.find((s) => s.id === g);
    if (scenario) return { kind: "scenario", scenario, measured: true };
    return { kind: "sentence", id: "geste", parts: parseSentence(g) };
  });
  return { chosen, scenarios };
}

main().then(
  () => process.exit(process.exitCode ?? 0),
  (error) => {
    console.error(`✗ ${error.name === "ForegroundError" ? "GARDE : " : ""}${error.message}`);
    process.exit(1);
  },
);
