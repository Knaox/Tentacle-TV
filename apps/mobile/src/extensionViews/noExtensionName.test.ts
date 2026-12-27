/**
 * RIEN D'UNE EXTENSION dans l'app (Damien, 27/12) : ni son nom, ni son identifiant, ni une règle écrite pour elle. L'app
 * offre des emplacements et des pièces ; une extension se lit sur ce qu'elle DÉCLARE, et son nom vient de son manifeste, à
 * l'exécution. Le moteur et le bureau ont la même garde (`apps/desktop/tools/extension-traces-check.mjs`).
 */
import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { describe, expect, it } from "vitest";

const ROOT = join(__dirname, "../..");
const NAMES = ["vigie", "seerr", "sillon", "lidarr", "radarr", "sonarr", "prowlarr"];
/** Chaque forme écrite, à la casse près : « favoritesOnArrival » ne nomme personne. */
const forms = (name: string) => [name, name[0].toUpperCase() + name.slice(1), name.toUpperCase()].join("|");
const TRACE = new RegExp(`${NAMES.map(forms).join("|")}|\\b[Ss]eer(?![a-z])`, "g");

/** Des noms qui TRAVERSENT : une clé i18n, un champ du serveur. Les renommer casserait l'exécution en silence. */
const WIRE = [
  /\breco:heroOpenVigie\b/g,
  /\b(includeVigie|vigieAvailable|isVigieRecoAvailable|persoRecoVigie|persoRecoVigieHint)\b/g,
  /\bseerAvailable(Title|Desc)?\b/g,
];

function* sources(dir: string): Generator<string> {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) yield* sources(path);
    else if (/\.tsx?$/.test(name) && !/\.test\.tsx?$/.test(name)) yield path;
  }
}

function tracesOf(path: string): string[] {
  return readFileSync(path, "utf8").split("\n").flatMap((line, at) => {
    const rest = WIRE.reduce((text, name) => text.replace(name, ""), line);
    return (rest.match(TRACE) ?? []).map((name) => `${relative(ROOT, path)}:${at + 1} ${name}`);
  });
}

const files = [join(ROOT, "src"), join(ROOT, "app")].flatMap((dir) => [...sources(dir)]);

describe("aucune extension n'est nommée dans l'app", () => {
  it("ni dans le code, ni dans un commentaire", () => {
    const found = files.flatMap(tracesOf);
    expect(found).toEqual([]);
  });
});
