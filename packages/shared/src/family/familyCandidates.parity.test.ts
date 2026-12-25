/**
 * Parité de `familyCandidates` (les comptes qu'un propriétaire peut chercher
 * pour inviter) avec le cœur Rust (`family/candidates.rs`) — cas communs
 * `core/parity/family/candidates.cases.json`.
 *
 * Le tri par nom est `localeCompare` : dans le cœur, c'est l'hôte qui compare.
 * Les noms d'ici se départagent par leurs LETTRES (jamais par la seule casse
 * ni le seul accent) : tout collateur les range pareil.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { familyCandidates, type FamilyCandidateOptions, type FamilyCandidateSource } from "./familyRights";

interface Input {
  users: FamilyCandidateSource[];
  options: FamilyCandidateOptions;
}

const id = (n: number) => `${String(n).padStart(8, "0")}-0000-4000-8000-000000000000`;
const user = (n: number, name: string, extra: Partial<FamilyCandidateSource> = {}): FamilyCandidateSource => ({
  id: id(n), name, isDisabled: false, imageTag: null, ...extra,
});
const USERS: FamilyCandidateSource[] = [
  user(1, "Zoé"),
  user(2, "alice", { imageTag: "photo-a" }),
  user(3, "Élodie"),
  user(4, "Bob"),
  user(5, "Désactivé", { isDisabled: true }),
  user(6, "Marc-Antoine"),
  user(7, "noël"),
  user(8, "Camille", { imageTag: "photo-c" }),
];
const options = (extra: Partial<FamilyCandidateOptions> = {}): FamilyCandidateOptions => ({
  query: "", exclude: [], inFamily: [], invited: [], limit: 50, ...extra,
});

const INPUTS: ParityInput<Input>[] = [];
const add = (name: string, opts: Partial<FamilyCandidateOptions>, users = USERS) =>
  INPUTS.push({ name, input: { users, options: options(opts) } });

add("tous, par nom", {});
add("aucun compte", {}, []);
for (const query of ["a", "EL", "élo", "elodie", "  zoe ", "marc antoine", "marc-ant", "Noel", "x", "é", "des"]) {
  add(`saisie « ${query} »`, { query });
}
add("soi-même exclu, identifiant sans tirets et en majuscules", { exclude: [id(2).replace(/-/g, "").toUpperCase()] });
add("plusieurs exclus", { exclude: [id(1), id(4), id(8)] });
add("déjà dans une famille : marqués, après les invitables", { inFamily: [id(2), id(4).toUpperCase()] });
add("une invitation les attend", { invited: [id(1), id(3)] });
add("dans une famille ET invité : la famille l'emporte", { inFamily: [id(7)], invited: [id(7), id(8)] });
add("marqués et saisie", { query: "e", inFamily: [id(3)], invited: [id(8)] });
add("exclu et marqué : exclu", { exclude: [id(6)], inFamily: [id(6)] });
for (const limit of [0, 1, 3, 7, 50]) {
  add(`limite ${limit}`, { limit, inFamily: [id(2)], invited: [id(6)] });
}
add("tous pris", { inFamily: USERS.map((entry) => entry.id) });

describe("family/candidates", () => {
  parityCases<Input, unknown>("family/candidates.cases.json", INPUTS, ({ users, options: opts }) => familyCandidates(users, opts));
});
