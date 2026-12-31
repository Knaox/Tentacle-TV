// La mémoire dans la durée, sans relancer l'app : au repos, après des tours de
// navigation, après des films ouverts et fermés, pendant un film. Chaque étape
// dit l'écran où elle doit finir : une dérive arrête tout, jamais une touche à
// l'aveugle.
import path from "node:path";
import { sleep } from "../lib/device.mjs";
import { attachedNow } from "../lib/lite/screenViews.mjs";
import { hostLoad } from "../lib/lite/throttle.mjs";
import { parseSentence } from "./steps.mjs";

/** Un tour : les rangées, une fiche, la page Films ; il part de l'accueil et y revient. */
const TOUR = [
  { id: "rangées", through: "Home", end: "Home", say: "bas attends:900 droitex5@450 attends:700 gauchex5@450 attends:700 basx4@600 attends:900 hautx7@450 attends:1500" },
  { id: "fiche", through: "MediaDetail", end: "Home", say: "bas attends:1200 ok attends:3500 basx2@800 attends:900 hautx2@600 attends:700 retour attends:2500 hautx3@450 attends:1200" },
  { id: "films", through: "Library", end: "Home", say: "gauche attends:1200 basx5@450 attends:900 ok attends:4500 basx4@600 attends:900 hautx4@450 attends:900 gauche attends:1200 hautx5@450 attends:900 ok attends:3500" },
];
/** Un film : OK sur la première reprise, sept secondes, Retour. */
const PLAY = "ok attends:7000";
const LEAVE = "retour attends:3000";

export async function playMemory({ device, options, pkg, out }, { player, capture, openHome }) {
  player.applyFixtures(["base/vigie-off", "lecteur/flux-mp4"]);
  await openHome(device);
  await sleep(10_000);
  const samples = [];
  const sample = (label) => {
    const app = capture.meminfo();
    const attached = attachedNow(device, pkg);
    const system = capture.system();
    samples.push({ label, hostLoad: hostLoad(), app, attached, system });
    console.log(`  ${label.padEnd(16)} ${app.totalPss} Mo (Java ${app.javaHeap}, natif ${app.nativeHeap}, autre ${app.privateOther}, code ${app.code}, graphique ${app.graphics}) · vues ${app.views} dont attachées ${attached.views} · libre ${system.availableMb} Mo`);
  };
  const say = (sentence) => {
    for (const part of parseSentence(sentence)) device.keys(...part.keys);
  };
  /** Rend une phrase si l'app a dérivé ou n'est plus là, sinon null. */
  const step = async ({ id, through, end, say: sentence }) => {
    let screen = device.screens().at(-1) ?? "Home";
    device.clearLog();
    try {
      say(sentence);
    } catch (error) {
      if (device.pid()) throw error;
    }
    if (!device.pid()) return `l'app a été TUÉE pendant « ${id} » : ${capture.lmkKills().slice(-2).join(" | ")}`;
    await device.waitQuiet(1000, 4000);
    const visited = device.screens();
    screen = visited.at(-1) ?? screen;
    if (through !== end && !visited.includes(through)) return `« ${id} » n'est pas passé par ${through} (${visited.join(" → ") || "aucun écran"})`;
    return screen === end ? null : `« ${id} » finit sur ${screen}, attendu ${end}`;
  };
  const run = async (steps, label) => {
    for (const each of steps) {
      const drift = await step(each);
      if (drift) {
        const file = path.join(out, `memoire-derive-${each.id}.png`);
        if (device.pid()) device.screencap(file);
        console.log(`  ✗ ${label} : ${drift} — ${file}`);
        return false;
      }
    }
    sample(label);
    return true;
  };

  sample("repos");
  let ok = true;
  for (let tour = 1; ok && tour <= Number(options.fois ?? 3); tour++) ok = await run(TOUR, `tour ${tour}`);
  const films = Number(options.films ?? 10);
  for (let film = 1; ok && film <= films; film++) {
    ok = !(await step({ id: `film ${film}`, through: "Player", end: "Player", say: PLAY }));
    if (!ok) {
      console.log(`  ✗ le film ${film} ne s'est pas ouvert`);
      break;
    }
    if (film === 1) sample("pendant un film");
    ok = await step({ id: `sortie ${film}`, through: "Home", end: "Home", say: LEAVE }).then((drift) => {
      if (drift) console.log(`  ✗ ${drift}`);
      return !drift;
    });
    if (ok && (film === 1 || film === films)) sample(`après ${film} film${film > 1 ? "s" : ""}`);
  }
  if (device.pid()) {
    for (const level of ["RUNNING_CRITICAL"]) {
      device.shell(`am send-trim-memory ${pkg} ${level}`);
      await sleep(4000);
      sample("après pression");
    }
  }
  return { id: "memoire", samples };
}
