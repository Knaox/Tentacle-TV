// Outils communs de la recette du bureau (session `recette`, vague 2) : le paquet AGENT et la garde du
// premier plan. Une app lancée par une commande qui descend de l'app de Claude reçoit le premier plan de
// macOS, même en `--background` ; un clone du paquet marqué `LSUIElement` n'est jamais activé (même règle que
// `ui/bench/desktop/drivers/dioxus.mjs`, recopiée ici pour ne pas dépendre d'un pilote du banc).
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, rmSync, statSync } from "node:fs";

const AGENTS = `${process.env.HOME}/.cache/tentacle-coeur/recette/agents`;

/** L'exécutable à lancer : le même chemin dans un clone AGENT du paquet ; un binaire nu tel quel. */
export function agentExecutable(source) {
  const bundle = /^(.*\.app)\/Contents\/MacOS\/[^/]+$/.exec(source)?.[1] ?? null;
  if (!bundle) return source;
  const stamp = statSync(source);
  const name = createHash("sha1").update(source).digest("hex").slice(0, 10);
  const agent = `${AGENTS}/${name}-${Math.floor(stamp.mtimeMs)}-${stamp.size}.app`;
  if (!existsSync(agent)) {
    mkdirSync(AGENTS, { recursive: true, mode: 0o700 });
    // Les clones d'avant de CE paquet (reconstruit depuis) partent.
    for (const old of readdirSync(AGENTS)) if (old.startsWith(`${name}-`)) rmSync(`${AGENTS}/${old}`, { recursive: true, force: true });
    execFileSync("cp", ["-Rc", bundle, agent]);
    execFileSync("plutil", ["-replace", "LSUIElement", "-bool", "true", `${agent}/Contents/Info.plist`]);
  }
  return `${agent}${source.slice(bundle.length)}`;
}

/** Le nom de l'app au premier plan (`lsappinfo front`) — jamais une app de banc. */
export function frontName() {
  try {
    const asn = execFileSync("lsappinfo", ["front"], { encoding: "utf8" }).trim();
    return execFileSync("lsappinfo", ["info", "-only", "name", asn], { encoding: "utf8" }).trim().replace(/^.*?=\s*/, "").replace(/"/g, "");
  } catch {
    return "?";
  }
}

/** Le PID de l'app au premier plan (0 si illisible) : la garde vise NOTRE processus — Damien peut avoir sa propre
 * app Tentacle ouverte, au même nom. */
export function frontPid() {
  try {
    const asn = execFileSync("lsappinfo", ["front"], { encoding: "utf8" }).trim();
    return Number(execFileSync("lsappinfo", ["info", "-only", "pid", asn], { encoding: "utf8" }).replace(/\D+/g, "")) || 0;
  } catch {
    return 0;
  }
}

/** Écran verrouillé : rien ne se dessine, rien ne se juge. */
export function screenLocked() {
  try {
    return execFileSync("sh", ["-c", "ioreg -n Root -d1 | grep -c CGSSessionScreenIsLocked || true"], { encoding: "utf8" }).trim() !== "0";
  } catch {
    return false;
  }
}

/** Capture la fenêtre d'un processus (rangée derrière) ; faux si rien n'a pu être pris. */
export function captureWindow(pid, file) {
  const windowId = `${process.env.HOME}/.cache/tentacle-coeur/perf/bin/window-id`;
  try {
    const [id] = execFileSync(windowId, [String(pid)], { encoding: "utf8" }).split(" ");
    execFileSync("screencapture", ["-l", id, "-o", "-x", file]);
    return true;
  } catch {
    return false;
  }
}
