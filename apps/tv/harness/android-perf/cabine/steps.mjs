// Les gestes écrits en clair : « bas x5@400 gauche ok attends:2000 photo:films ».
import { KEY } from "../lib/device.mjs";

const NAMES = { haut: "up", bas: "down", gauche: "left", droite: "right", ok: "ok", retour: "back", lecture: "playPause", avance: "fastForward" };

/** Un pas en clair → un pas de l'injecteur (`tap:20x5@400`, `hold:20:3000`, `wait:500`) ou `{ photo }`. */
export function parseStep(word) {
  const photo = word.match(/^photo:([\w-]+)$/);
  if (photo) return { photo: photo[1] };
  const wait = word.match(/^attends:(\d+)$/);
  if (wait) return `wait:${wait[1]}`;
  const held = word.match(/^([a-z]+):(\d+)$/);
  if (held && NAMES[held[1]]) return `hold:${KEY[NAMES[held[1]]]}:${held[2]}`;
  const tapped = word.match(/^([a-z]+)(?:x(\d+)(?:@(\d+))?)?$/);
  if (tapped && NAMES[tapped[1]]) return `tap:${KEY[NAMES[tapped[1]]]}${tapped[2] ? `x${tapped[2]}@${tapped[3] ?? 400}` : ""}`;
  if (/^(tap|hold|wait):/.test(word)) return word;
  throw new Error(`geste illisible : « ${word} » (haut bas gauche droite ok retour lecture avance, x5@400, bas:3000 pour tenir, attends:800, photo:nom)`);
}

/** Une phrase → des tronçons : les touches jusqu'à la photo suivante. */
export function parseSentence(sentence) {
  const parts = [{ keys: [], photo: null }];
  for (const word of sentence.trim().split(/\s+/).filter(Boolean)) {
    const step = parseStep(word);
    if (typeof step === "string") parts.at(-1).keys.push(step);
    else {
      parts.at(-1).photo = step.photo;
      parts.push({ keys: [], photo: null });
    }
  }
  return parts.filter((part) => part.keys.length || part.photo);
}
