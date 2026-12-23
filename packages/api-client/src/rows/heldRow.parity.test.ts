/**
 * Parité de la rangée TENUE avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/cards/held_row.rs`) : chaque cas est l'intention
 * `library.heldRow` telle que la porte la reçoit — les CLÉS des cartes —, et la réponse dit, pour
 * chaque carte rendue, d'où vient sa version (`latest`, `lastSeen`, `frozen`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { heldRowView } from "./heldRow";

interface Ask {
  items: string[];
  frozen: string[] | null;
  held: boolean;
  dropped: string[];
  lastSeen: string[];
}

type Source = "latest" | "lastSeen" | "frozen";
interface Card { key: string; source: Source }

const cards = (keys: readonly string[], source: Source): Card[] => keys.map((key) => ({ key, source }));

const view = ({ items, frozen, held, dropped, lastSeen }: Ask) => {
  const seen = new Map(cards(lastSeen, "lastSeen").map((card) => [card.key, card]));
  return heldRowView(
    cards(items, "latest"),
    frozen ? cards(frozen, "frozen") : null,
    held,
    (card) => card.key,
    (card) => dropped.includes(card.key),
    seen,
  );
};

const ask = (items: string[], frozen: string[] | null, held: boolean, dropped: string[] = [], lastSeen: string[] = []): Ask =>
  ({ items, frozen, held, dropped, lastSeen });

const INPUTS: ParityInput<Ask>[] = [
  { name: "non tenue : la liste telle quelle", input: ask(["a", "c"], null, false) },
  { name: "non tenue, une photographie qui traîne : ignorée", input: ask(["a", "c"], ["a", "b", "c"], false) },
  { name: "tenue sans photographie : la liste", input: ask(["a", "b"], null, true) },
  { name: "« vu » dans Reprendre : la carte perdue reste", input: ask(["a", "c"], ["a", "b", "c"], true, [], ["b"]) },
  { name: "perdue sans dernière vue : la photographie", input: ask(["a", "c"], ["a", "b", "c"], true) },
  { name: "ce qui arrive pendant le survol attend", input: ask(["n", "a", "b"], ["a", "b"], true) },
  { name: "« Ne plus me proposer » part tout de suite", input: ask(["a", "b", "c"], ["a", "b", "c"], true, ["b"]) },
  { name: "l'ordre de la photographie tient, la liste a bougé", input: ask(["c", "a", "b"], ["a", "b", "c"], true) },
  { name: "tout perdu", input: ask([], ["a", "b"], true, [], ["a"]) },
];

describe("rangée tenue — parité", () => {
  parityCases("library/held-row.cases.json", INPUTS, view);
});
