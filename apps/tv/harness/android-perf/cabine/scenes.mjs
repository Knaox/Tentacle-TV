// Les scènes du banc UI du worktree, sur Android, en Release : chaque vue
// posée seule, sur ses données de démonstration (comme `cabine.sh` sur tvOS).
import fs from "node:fs";
import path from "node:path";
import { UI_BENCH_PORT } from "./paths.mjs";
import { startUiBench } from "./services.mjs";

const RELAY = `http://127.0.0.1:${UI_BENCH_PORT}`;
const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));
const json = (url, options) => fetch(url, { signal: AbortSignal.timeout(30_000), ...options }).then((res) => res.json());
const safe = (text) => text.replace(/[^a-z0-9]+/gi, "-");

export async function shootScenes({ worktree, main, device, out, options, at }, prefixes) {
  const relay = await startUiBench(worktree, main);
  try {
    device.forceStop();
    device.clearLog();
    device.launch();
    let scenes = [];
    for (let i = 0; i < 60 && !scenes.length; i++) {
      scenes = await json(`${RELAY}/bench/scenes`).catch(() => []);
      if (!scenes.length) await sleep(500);
    }
    if (!scenes.length) {
      device.screencap(path.join(out, "_demarrage.png"));
      throw new Error(`l'app n'a publié aucune scène — ${path.join(out, "_demarrage.png")}`);
    }
    if (prefixes.includes("liste")) for (const s of scenes) console.log(`scene:${s.id.padEnd(38)} ${s.group} · ${s.label}${s.focusKeys.length ? ` [${s.focusKeys.join(" ")}]` : ""}`);
    const wanted = scenes.filter((s) => prefixes.some((p) => (p.startsWith("=") ? s.id === p.slice(1) : s.id.startsWith(p))));
    fs.mkdirSync(path.join(out, "scenes"), { recursive: true });
    for (const scene of wanted) {
      const key = options.focus === "none" ? null : typeof options.focus === "string" ? options.focus : (scene.focusKeys[0] ?? null);
      const state = await json(`${RELAY}/bench/control`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ scene: scene.id, focus: key, lang: options.lang ?? "fr", glass: true, nativeGlass: true }) });
      const ready = await json(`${RELAY}/bench/ready?rev=${state.rev}&timeout=20000`).catch(() => ({ readyRev: -1 }));
      const file = path.join(out, "scenes", `${safe(scene.id)}.png`);
      device.screencap(file);
      console.log(`${ready.readyRev >= state.rev ? "✓" : "✗ PAS PRÊTE"} ${file}`);
      if (!device.pid()) {
        console.log("  ✗ l'app a quitté : relancée");
        device.launch();
        await sleep(3000);
      }
    }
    console.log(`  ${wanted.length} scène(s) (${at()})`);
  } finally {
    relay.kill();
  }
}
