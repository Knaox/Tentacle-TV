// Un seul émulateur pour toutes les sessions : premier arrivé, premier servi.
// Un ticket par demande (`file/<heure>-<pid>`), un verrou pris par `mkdir` ;
// ticket ou verrou d'un processus mort : levé tout seul.
import fs from "node:fs";
import path from "node:path";
import { ROOT } from "./paths.mjs";

const FILE = path.join(ROOT, "file");
const LOCK = path.join(ROOT, "verrou");
const alive = (pid) => {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return error.code === "EPERM";
  }
};
const read = (file) => {
  try {
    return fs.readFileSync(file, "utf8");
  } catch {
    return "";
  }
};

/** Les tickets vivants, du plus ancien au plus récent. */
function waiting() {
  const out = [];
  for (const name of fs.readdirSync(FILE).sort((a, b) => Number(a.split("-")[0]) - Number(b.split("-")[0]))) {
    if (alive(Number(name.split("-")[1]))) out.push(name);
    else fs.rmSync(path.join(FILE, name), { force: true });
  }
  return out;
}

function tryLock(who) {
  try {
    fs.mkdirSync(LOCK);
  } catch {
    const pid = Number(read(path.join(LOCK, "pid")));
    // Sans PID, il vient d'être pris : on lui laisse dix secondes pour s'écrire.
    const young = !pid && Date.now() - (fs.statSync(LOCK, { throwIfNoEntry: false })?.mtimeMs ?? 0) < 10_000;
    if ((pid && alive(pid)) || young) return false;
    fs.rmSync(LOCK, { recursive: true, force: true });
    return false;
  }
  fs.writeFileSync(path.join(LOCK, "pid"), String(process.pid));
  fs.writeFileSync(path.join(LOCK, "qui"), who);
  return true;
}

export async function takeEmulator(who) {
  fs.mkdirSync(FILE, { recursive: true });
  const ticket = `${Date.now()}-${process.pid}`;
  fs.writeFileSync(path.join(FILE, ticket), who);
  const release = () => {
    fs.rmSync(path.join(FILE, ticket), { force: true });
    if (read(path.join(LOCK, "pid")) === String(process.pid)) fs.rmSync(LOCK, { recursive: true, force: true });
  };
  process.on("exit", release);
  // Un passage interrompu rend sa place aussitôt.
  for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) process.on(signal, () => process.exit(130));
  let said = false;
  while (!(waiting()[0] === ticket && tryLock(who))) {
    if (!said) console.log(`… émulateur pris par « ${read(path.join(LOCK, "qui")) || "?"} », ${waiting().length} dans la file (dont vous) : attente`);
    said = true;
    await new Promise((resolve) => setTimeout(resolve, 1000));
  }
  fs.rmSync(path.join(FILE, ticket), { force: true });
}

export const queueLength = () => (fs.existsSync(FILE) ? waiting().length : 0);
