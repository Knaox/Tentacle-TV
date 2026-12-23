/**
 * Le HARNAIS DE PARITÉ — la preuve qu'une règle portée en Rust rend ce que
 * rend le TypeScript.
 *
 * Un test de parité donne des ENTRÉES et la règle TypeScript ; le harnais en
 * tire un fichier de cas communs, `core/parity/<domaine>/<règle>.cases.json`
 * (entrée + ce que le TypeScript en rend). Le test Rust de la même règle relit
 * ce fichier (`tentacle_core::parity::load`) et doit rendre la même chose.
 *
 *   PARITY_WRITE=1 pnpm --filter <paquet> test   # (ré)écrit les cas
 *   pnpm --filter <paquet> test                  # refuse un fichier en retard
 *
 * Le fichier est écrit SANS indentation, un cas par ligne (`caseFileText`) :
 * ne pas le reformater à la main — le poids des cas en dépend.
 *
 * Seul ce qui tient en JSON traverse : c'est aussi tout ce qui traverse la
 * porte du cœur. Une règle qui rend un `Set` ou une `Map` le met à plat dans
 * `run` (tableau, dans l'ordre).
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { expect, it } from "vitest";

/**
 * `core/parity/`, à la racine du dépôt — trouvée en remontant depuis le
 * dossier d'où vitest est lancé (celui d'un paquet, ou la racine). Pas de
 * `import.meta` ici : le harnais est typé par CHAQUE paquet qui l'importe, et
 * le backend compile en CommonJS, où `import.meta` est refusé.
 */
function findParityRoot(): string {
  let directory = process.cwd();
  for (;;) {
    if (existsSync(resolve(directory, "pnpm-workspace.yaml"))) return resolve(directory, "core/parity");
    const parent = dirname(directory);
    if (parent === directory) throw new Error("racine du dépôt introuvable (pnpm-workspace.yaml) : lancer vitest depuis le dépôt");
    directory = parent;
  }
}

const PARITY_ROOT = findParityRoot();

/**
 * Le TEXTE d'un fichier de cas : du JSON SANS indentation, un cas par ligne.
 * Indentés, les cas du dépôt pesaient 37 Mo (une entrée riche s'étale sur des
 * centaines de lignes de deux mots) ; un cas par ligne garde un diff lisible
 * — un cas ajouté ou retouché, une ligne — pour presque le poids du compact.
 */
export function caseFileText(cases: ReadonlyArray<unknown>): string {
  return `{"cases":[\n${cases.map((entry) => JSON.stringify(entry)).join(",\n")}\n]}\n`;
}

export interface ParityInput<I> {
  /** Ce que le cas éprouve, en une phrase : c'est lui qu'un échec nomme. */
  name: string;
  input: I;
}

/**
 * Déclare le test de parité d'une règle. `file` est relatif à `core/parity/`.
 * Hors `PARITY_WRITE=1`, le fichier doit exister et valoir ce que la règle
 * rend aujourd'hui : un TypeScript retouché sans ses cas échoue ici, un Rust
 * en retard échoue de son côté.
 */
export function parityCases<I, O>(file: string, inputs: ReadonlyArray<ParityInput<I>>, run: (input: I) => O): void {
  const path = resolve(PARITY_ROOT, file);
  it(`parité avec le cœur Rust — ${file}`, () => {
    const fresh = caseFileText(inputs.map(({ name, input }) => ({ name, input, expected: run(input) })));
    if (process.env.PARITY_WRITE === "1") {
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, fresh);
      return;
    }
    expect(existsSync(path), `cas de parité absents : PARITY_WRITE=1 pour les écrire (${file})`).toBe(true);
    const written = readFileSync(path, "utf8").replace(/\r\n/g, "\n");
    expect(JSON.parse(written), `cas de parité en retard : PARITY_WRITE=1 (${file})`).toEqual(JSON.parse(fresh));
    // Mêmes cas, autre texte : un fichier indenté (écrit par un harnais d'avant) ou retouché à la main.
    expect(written === fresh, `cas de parité à réécrire sans indentation : PARITY_WRITE=1 (${file})`).toBe(true);
  });
}
