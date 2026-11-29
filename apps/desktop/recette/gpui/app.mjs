// Le bureau GPUI au banc (session `recette`, vague 4) : lancement par `apps/desktop/bench/launch.sh` (paquet AGENT,
// arrière-plan, profil jetable, coffre en mémoire, muet), canal de banc (une requête JSON par ligne), garde du
// premier plan par PID — l'app ne passe JAMAIS devant ; si elle y passe, elle est arrêtée net.
import { execFileSync } from "node:child_process";
import { createConnection } from "node:net";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { frontName, frontPid, screenLocked } from "../lib/agent.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const LAUNCH = join(here, "../../bench/launch.sh");
const sleep = (ms) => new Promise((done) => setTimeout(done, ms));

/** Ouvre l'app et son canal. `env` : `TENTACLE_THEME=light`, `TENTACLE_ROUTE=/…`… ; `session` : fichier ou "". */
export async function openApp({ port, session = "", env = [], bin = process.env.TENTACLE_GPUI_BIN }) {
  if (screenLocked()) throw Object.assign(new Error("écran verrouillé : GPUI ne dessine rien"), { code: 75 });
  const front = frontName();
  const out = execFileSync("sh", [LAUNCH, String(port), session, ...env], { encoding: "utf8", env: { ...process.env, ...(bin ? { TENTACLE_GPUI_BIN: bin } : {}) } });
  const pid = Number(/pid=(\d+)/.exec(out)?.[1]);
  const journal = /journal=(\S+)/.exec(out)?.[1] ?? "";
  const guard = setInterval(() => {
    if (frontPid() === pid) {
      console.error("ARRÊT : le bureau GPUI est passé devant");
      try { process.kill(pid, "SIGKILL"); } catch { /* déjà parti */ }
      process.exit(3);
    }
  }, 250);
  guard.unref();
  // Le canal répond dès que la fenêtre existe (15 s au plus).
  let socket = null;
  for (let i = 0; i < 75 && !socket; i++) {
    await sleep(200);
    socket = await new Promise((resolve) => {
      const s = createConnection({ host: "127.0.0.1", port });
      s.once("connect", () => resolve(s));
      s.once("error", () => resolve(null));
    });
  }
  if (!socket) throw new Error(`canal de banc muet sur ${port} (journal : ${journal})`);
  socket.setEncoding("utf8");
  let buffer = "";
  const waiting = [];
  socket.on("data", (chunk) => {
    buffer += chunk;
    for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) {
      const line = buffer.slice(0, at);
      buffer = buffer.slice(at + 1);
      waiting.shift()?.(line);
    }
  });
  socket.on("close", () => { for (const done of waiting.splice(0)) done('{"ok":false,"error":"closed"}'); });
  /** Une requête du canal ; rend la réponse (objet). */
  const ask = (request) => new Promise((resolve) => {
    waiting.push((line) => { try { resolve(JSON.parse(line)); } catch { resolve({ ok: false, error: "bad_answer", line }); } });
    socket.write(`${JSON.stringify(request)}\n`);
  });
  return {
    pid, journal, front, ask,
    alive: () => { try { process.kill(pid, 0); return true; } catch { return false; } },
    async close() {
      clearInterval(guard);
      await Promise.race([ask({ op: "quit" }), sleep(1500)]);
      socket.destroy();
      await sleep(400);
      try { process.kill(pid, "SIGKILL"); } catch { /* déjà parti */ }
      return { before: front, after: frontName() };
    },
  };
}
