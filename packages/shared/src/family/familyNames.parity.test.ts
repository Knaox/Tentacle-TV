/**
 * Parité des NOMS d'un invité (celui que la Famille montre, celui de son
 * compte Jellyfin) avec le cœur Rust (`family/rules/names.rs`) — cas communs
 * `core/parity/family/names.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { guestAccountName, normalizeGuestName } from "./familyRules";

type Op =
  | { op: "normalizeGuestName"; raw?: unknown }
  | { op: "guestAccountName"; guestName: string; ownerName: string; lang: "fr" | "en"; attempt?: number };

const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

const NAMES: unknown[] = [
  "Léa", "  Léa  ", "Léa", "Léa\tMarie\n Dupont", "a  b", "​Léa‏", "‮abc", "x﻿y", "Zoé 👧🏽 la petite fille de la maison",
  "ａｂｃ", "Ǆ", "ﬁn", "한글 이름", "أحمد", "", "   ", "\u0000\u0007", "12345678901234567890X", "1234567890123456789 X", "𝒜𝒷𝒸𝒹𝒜𝒷𝒸𝒹𝒜𝒷𝒸𝒹𝒜𝒷𝒸𝒹𝒜𝒷𝒸𝒹𝒜",
  "ạ̈b", "Ｌéa Marie", "Jean-Pierre d'Arc", 42, null, ["Léa"], { name: "Léa" },
];
NAMES.forEach((raw, index) => add(`nom montré — ${index} ${JSON.stringify(raw)}`, { op: "normalizeGuestName", raw }));

const TEXTS = ["Léa", "Zoé-Anaïs d'Été", "  Élodie   Müller ", "한글", "", "ǅøß Æsop", "ạ̈", "Jean_Pierre@maison.fr+1", "Ｆｕｌｌ", "1234567890 1234567890 1234567890 12345", "x".repeat(40), "Ñandú 🦙 !?#"];
for (const guestName of TEXTS) {
  for (const [ownerName, lang, attempt] of [["Damien", "fr", undefined], ["Marie-Hélène Ω", "en", 2], ["", "fr", 1], [TEXTS[9], "en", 12]] as const) {
    add(`nom de compte — « ${guestName} » de « ${ownerName} », ${lang}, rang ${attempt}`, { op: "guestAccountName", guestName, ownerName, lang, ...(attempt !== undefined && { attempt }) });
  }
}

function run(input: Op): unknown {
  switch (input.op) {
    case "normalizeGuestName": return normalizeGuestName(input.raw);
    case "guestAccountName": return guestAccountName(input.guestName, input.ownerName, input.lang, input.attempt);
  }
}

describe("noms d'un invité — parité", () => {
  parityCases("family/names.cases.json", INPUTS, run);
});
