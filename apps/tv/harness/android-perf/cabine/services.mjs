// Ce qui reste allumé d'un passage à l'autre : l'émulateur, le faux serveur
// (nav-golden) et son relais d'images. Le faux serveur est celui du worktree
// qui passe : il ne redémarre que si ses fichiers ont changé.
import { execFileSync, spawn } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { latestSnapshot } from "../lib/benchSetup.mjs";
import { checkAvd, serialOf, startAvd } from "../lib/lite/avd.mjs";
import { AVD, BACKEND_PORT, PORT, ROOT, SDK, UI_BENCH_PORT } from "./paths.mjs";

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ADB = path.join(SDK, "platform-tools/adb");
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const pidFile = (name) => path.join(ROOT, `${name}.pid`);

export async function ensureEmulator() {
  const serial = serialOf(AVD);
  const booted = () => {
    try {
      return execFileSync(ADB, ["-s", serial, "shell", "getprop sys.boot_completed"], { encoding: "utf8", stdio: ["ignore", "pipe", "ignore"], timeout: 15_000 }).trim() === "1";
    } catch {
      return false;
    }
  };
  if (!booted()) {
    console.log("  l'émulateur démarre…");
    await startAvd(AVD, { log: path.join(ROOT, "emulateur.log") });
    console.log(`  émulateur prêt : ${JSON.stringify(checkAvd(AVD))}`);
  }
  return serial;
}

/** Arrête un service que NOUS avons lancé (son PID, écrit au lancement). */
export function stopService(name) {
  const file = pidFile(name);
  if (!fs.existsSync(file)) return;
  try {
    process.kill(Number(fs.readFileSync(file, "utf8").split(" ")[0]));
  } catch {
    // déjà parti
  }
  fs.rmSync(file, { force: true });
}

function startService(name, stamp, script, env) {
  stopService(name);
  const log = fs.openSync(path.join(ROOT, `${name}.log`), "w");
  const child = spawn(process.execPath, [script], { env: { ...process.env, ...env }, detached: true, stdio: ["ignore", log, log] });
  child.unref();
  fs.writeFileSync(pidFile(name), `${child.pid} ${stamp}`);
}

async function answers(url, tries = 40) {
  for (let i = 0; i < tries; i++) {
    const ok = await fetch(url, { signal: AbortSignal.timeout(3000) }).then((res) => res.ok).catch(() => false);
    if (ok) return true;
    await sleep(250);
  }
  return false;
}

const sameService = (name, stamp) => fs.existsSync(pidFile(name)) && fs.readFileSync(pidFile(name), "utf8").split(" ")[1] === stamp;

export async function ensureBackend(worktree) {
  const golden = path.join(worktree, "apps/tv/harness/nav-golden");
  const hash = crypto.createHash("sha256");
  for (const dir of ["server", "scenarios"]) {
    for (const file of fs.readdirSync(path.join(golden, dir), { recursive: true }).sort()) {
      if (file.endsWith(".mjs")) hash.update(file).update(fs.readFileSync(path.join(golden, dir, file)));
    }
  }
  const stamp = hash.digest("hex").slice(0, 12);
  if (!sameService("serveur", stamp) || !(await answers(`http://127.0.0.1:${BACKEND_PORT}/__peek`, 2))) {
    startService("serveur", stamp, path.join(golden, "server/fakeServer.mjs"), { PORT: String(BACKEND_PORT), SNAPSHOT_DIR: latestSnapshot() });
    if (!(await answers(`http://127.0.0.1:${BACKEND_PORT}/__peek`))) throw new Error(`le faux serveur ne répond pas — ${path.join(ROOT, "serveur.log")}`);
  }
  if (!sameService("relais", "1") || !(await answers(`http://127.0.0.1:${PORT}/__peek`, 2))) {
    startService("relais", "1", path.join(HERE, "imageRelay.mjs"), { PERF_PORT: String(PORT), PERF_BACKEND_PORT: String(BACKEND_PORT) });
    if (!(await answers(`http://127.0.0.1:${PORT}/__peek`))) throw new Error(`le relais d'images ne répond pas — ${path.join(ROOT, "relais.log")}`);
  }
}

/** Le relais du banc UI du worktree (les scènes) : le temps du passage. */
export async function startUiBench(worktree, main) {
  const child = spawn(process.execPath, [path.join(worktree, "apps/tv/harness/ui-bench/relay.mjs")], {
    env: {
      ...process.env,
      BENCH_PORT: String(UI_BENCH_PORT),
      METRO_PORT: "1",
      BENCH_SNAPSHOT_DIR: path.join(main, "apps/tv/harness/ui-bench/snapshot"),
      BENCH_DEMO_DIR: path.join(main, ".claude/mue-tv"),
    },
    stdio: "ignore",
  });
  process.on("exit", () => child.kill());
  if (!(await answers(`http://127.0.0.1:${UI_BENCH_PORT}/bench/state`))) throw new Error("le relais du banc UI ne répond pas");
  return child;
}
