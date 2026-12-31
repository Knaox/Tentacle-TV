#!/usr/bin/env node
// Où passe le temps du fil JavaScript pendant un geste, en RELEASE, sur
// l'appareil (`perf/JsProfiler.kt`, app de mesure). À jouer par la cabine :
//
//   ~/.cache/tentacle-test/tv-vagues/android.sh "<worktree>" --avec node apps/tv/harness/android-burst/jsHot.mjs v-rangee [--sortie=<fichier.json>]
//
// Le geste est celui de `gestes.mjs`. Deux tables : le temps PROPRE par
// fonction, et le temps TOTAL des fonctions du code de l'app. Un profil déjà
// tiré se relit : `node jsHot.mjs --lire=<fichier.json>`.
import { execFileSync } from "node:child_process";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { SCENARIOS } from "./gestes.mjs";

const args = process.argv.slice(2);
const option = (name) => args.find((a) => a.startsWith(`--${name}=`))?.slice(name.length + 3);
const PACKAGE = "com.tentacletv.mobile.perf";
const ACTION = "com.tentacletv.perf.JS_PROFILE";
const REMOTE = `/sdcard/Android/data/${PACKAGE}/files/js.cpuprofile`;

async function record(id, file) {
  const scenario = SCENARIOS.find((s) => s.id === id);
  if (!scenario) throw new Error(`geste inconnu : ${id}`);
  const lib = path.join(os.homedir(), ".cache/tentacle-test/tv-vagues/android/pilote/android-perf/lib");
  const { createDevice, sleep } = await import(path.join(lib, "device.mjs"));
  const device = createDevice(process.env.ANDROID_SERIAL);
  const sets = JSON.stringify({ sets: scenario.fixtures ?? ["base/vigie-off"] });
  execFileSync("curl", ["-s", "-X", "POST", `http://127.0.0.1:${process.env.PERF_BACKEND_PORT}/__fixtures`, "-d", sets], { stdio: "ignore" });
  device.setPerf(true);
  device.forceStop();
  device.clearLog();
  device.launch();
  if (!(await device.waitReady("accueil", 45_000))) throw new Error("l'accueil ne s'est pas dit prêt");
  await sleep(2500);
  device.keys(...(scenario.setup ?? []));
  await sleep(1500);
  const send = (what) => device.shell(`am broadcast -a ${ACTION} --es do ${what} -p ${PACKAGE}`);
  send("start");
  await sleep(300);
  device.keys(...scenario.gesture);
  await sleep(600);
  send("stop");
  await sleep(2500);
  device.adb(["pull", REMOTE, file], { stdio: "ignore" });
}

function read(file) {
  const trace = JSON.parse(fs.readFileSync(file, "utf8"));
  const frames = trace.stackFrames;
  const samples = trace.samples;
  const stamps = samples.map((s) => Number(s.ts));
  const span = (Math.max(...stamps) - Math.min(...stamps)) / 1000;
  const each = span / Math.max(1, samples.length);
  const label = (frame) => String(frame.name).replace(/\(.*\)$/, "") || "(anonyme)";
  const own = new Map();
  const total = new Map();
  let busy = 0;
  for (const sample of samples) {
    let frame = frames[sample.sf];
    if (!frame || /^\[root\]|idle/i.test(frame.name)) continue;
    busy++;
    own.set(label(frame), (own.get(label(frame)) ?? 0) + 1);
    const seen = new Set();
    while (frame) {
      seen.add(label(frame));
      frame = frames[frame.parent];
    }
    for (const name of seen) total.set(name, (total.get(name) ?? 0) + 1);
  }
  const table = (map, n) => [...map].sort((a, b) => b[1] - a[1]).slice(0, n).map(([name, count]) => `${(count * each).toFixed(0).padStart(7)} ms ${((100 * count) / busy).toFixed(1).padStart(5)} %  ${name}`).join("\n");
  console.log(`${samples.length} relevés sur ${(span / 1000).toFixed(1)} s, un toutes les ${each.toFixed(1)} ms · occupé ${(busy * each).toFixed(0)} ms (${((100 * busy) / samples.length).toFixed(0)} %)`);
  console.log(`\nTemps PROPRE\n${table(own, 32)}\n\nTemps TOTAL\n${table(total, 70)}`);
}

const given = option("lire");
if (given) read(given);
else {
  const file = option("sortie") ?? path.join(os.tmpdir(), `js-${args[0]}.json`);
  await record(args[0], file);
  console.log(`▶ ${args[0]} — ${file}`);
  read(file);
}
