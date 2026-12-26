/**
 * Parité de la PREUVE d'un QR code lu avec le moteur (`core/…/session/rapid/invite_link.rs`) : le téléphone
 * signe en Rust, le serveur vérifie en Node — cas communs `core/parity/session/rapid_invite_proof.cases.json`.
 * Les témoins et les clés d'ici sont factices.
 */
import { describe, expect, it } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { joinProof, joinProofHolds } from "./inviteProof";

const PASS = "temoin-factice-abcdef0";
const VERIFIER = "e".repeat(43);
const KEY = "k".repeat(43);
const input = (over: Partial<{ pass: string; code: string; verifier: string; key: string }> = {}) => ({ pass: PASS, code: "482913", verifier: VERIFIER, key: KEY, ...over });

const INPUTS: ParityInput<unknown>[] = [
  { name: "témoin, code, empreinte et clé", input: input() },
  { name: "sans clé (un hôte qui ne sait pas sceller)", input: { pass: PASS, code: "482913", verifier: VERIFIER } },
  { name: "un autre code", input: input({ code: "000000" }) },
  { name: "un autre témoin", input: input({ pass: "autre-temoin-factice-0" }) },
  { name: "un témoin plus long qu'un bloc de SHA-256", input: input({ pass: "x".repeat(80) }) },
];

describe("connexion rapide — parité de la preuve d'invitation", () => {
  parityCases("session/rapid_invite_proof.cases.json", INPUTS, (given) => {
    const { pass, ...join } = given as { pass: string; code: string; verifier: string; key?: string };
    return { proof: joinProof(pass, join) };
  });

  it("ne tient que pour cette demande et ce témoin", () => {
    const join = { code: "482913", verifier: VERIFIER, key: KEY };
    const proof = joinProof(PASS, join);
    expect(joinProofHolds(PASS, join, proof)).toBe(true);
    expect(joinProofHolds(PASS, { ...join, key: undefined }, proof)).toBe(false);
    expect(joinProofHolds(PASS, { ...join, code: "482914" }, proof)).toBe(false);
    expect(joinProofHolds("un-autre", join, proof)).toBe(false);
    expect(joinProofHolds(PASS, join, "")).toBe(false);
  });
});
