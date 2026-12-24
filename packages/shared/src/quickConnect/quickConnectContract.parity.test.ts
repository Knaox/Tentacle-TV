/**
 * Parité des codes de la connexion rapide avec le cœur Rust
 * (`core/crates/tentacle-core/src/session/rapid/codes.rs`) : les mêmes saisies,
 * les mêmes liens, les mêmes réponses — cas communs `core/parity/session/`.
 *
 * LIRE un lien est la règle de `quickConnectScan.ts` (`parseQuickConnectLink` du contrat ne connaît que l'ancien
 * site). BÂTIR un lien n'a pas d'équivalent TypeScript : seul le bureau affiche le QR, depuis la décision I-14 à
 * l'adresse du serveur. Ces cas-là portent leur attendu ici, et c'est le Rust qui les prouve.
 */
import { createHash } from "node:crypto";
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { buildQuickConnectLink, parseQuickConnectCode, quickConnectRelayCheckChar } from "./quickConnectContract";
import { readQuickConnectLink } from "./quickConnectScan";

const relay = (body: string) => body + quickConnectRelayCheckChar(body);
const KEY = "AbCdEfGhIjKlMnOpQrStUvWxYz0123456789-_AbCdE";

const TYPED = [
  "482913", "482 913", " 482913 ", "48291", "4829133", "000000", "48-29-13", "", "   ", "abcdef",
  relay("K7QF2M9"), relay("K7QF2M9").toLowerCase(), `${relay("K7QF2M9").slice(0, 4)}-${relay("K7QF2M9").slice(4)}`, relay("ABCDEFG"),
  relay("2345678"), relay("ZZZZZZZ"), "K7QF2M9A", "K7QF2M9", "K7QF2M9AA", "O7QF2M9A", "1LI0O0OO", "ÉÉÉÉÉÉÉÉ", "482913A1", "4829-13",
];
const LINKS = [
  buildQuickConnectLink({ code: "482913" }),
  buildQuickConnectLink({ code: "482913", key: KEY }),
  buildQuickConnectLink({ code: relay("K7QF2M9"), key: KEY, serverId: "0123456789abcdef0123456789abcdef" }),
  `tentacle://quick-connect#v=1&c=482913&k=${KEY}`,
  "https://tentacletv.app/c#v=1&c=482913&s=abc&inconnu=1",
  "https://tentacletv.app/c/#v=1&c=482913",
  "https://tentacletv.app/c#v=2&c=482913",
  "https://tentacletv.app/c#c=482913",
  "https://tentacletv.app/c#v=1&c=48291",
  "https://tentacletv.app/c#v=1&c=482913&k=",
  "https://tentacletv.app/c#v=1&c=482913&k=%E0%A4%A",
  "https://tentacletv.app/c?v=1&c=482913",
  "https://tentacletv.app/c",
  "https://exemple.test/c#v=1&c=482913",
  "482913",
  "",
];

/** Les liens que lit un téléphone depuis I-14 : l'adresse du serveur, et ce qui n'en est pas une. */
const SERVER_LINKS = [
  "http://192.168.1.20:3000/c#v=1&c=482913&s=serveur-1",
  `https://exemple.test/tentacle/c/#v=1&c=${relay("K7QF2M9")}`,
  "https://exemple.test/autre#v=1&c=482913",
  "ftp://exemple.test/c#v=1&c=482913",
  "https:///c#v=1&c=482913",
  "https://exemple.test/c?x=1/c#v=1&c=482913",
];

/** Le lien bâti par le moteur seul : ce qu'on lui donne, ce qu'il doit rendre. */
const BUILT: { name: string; build: Record<string, string>; built: string }[] = [
  { name: "code seul, sans serveur (schéma de l'app)", build: { code: "482913" }, built: "tentacle://quick-connect#v=1&c=482913" },
  { name: "code, clé, identifiant, sans adresse (schéma de l'app)", build: { code: relay("ABCDEFG"), key: KEY, serverId: "serveur-1" }, built: `tentacle://quick-connect#v=1&c=${relay("ABCDEFG")}&k=${KEY}&s=serveur-1` },
  { name: "à l'adresse du serveur", build: { serverUrl: "https://tentacle.exemple.test", code: "482913", key: KEY, serverId: "serveur-1" }, built: `https://tentacle.exemple.test/c#v=1&c=482913&k=${KEY}&s=serveur-1` },
  { name: "adresse locale, port et barre finale", build: { serverUrl: "http://192.168.1.20:3000/", code: "482913" }, built: "http://192.168.1.20:3000/c#v=1&c=482913" },
  { name: "serveur sous un chemin", build: { serverUrl: "https://exemple.test/tentacle", code: "482913" }, built: "https://exemple.test/tentacle/c#v=1&c=482913" },
  { name: "une adresse qui n'est pas http(s) → schéma de l'app", build: { serverUrl: "ftp://exemple.test", code: "482913" }, built: "tentacle://quick-connect#v=1&c=482913" },
];

const linkCase = (link: string) => ({ name: `lien « ${link} »`, input: { link } });
const INPUTS: ParityInput<unknown>[] = [
  ...TYPED.map((typed) => ({ name: `saisie « ${typed} »`, input: { typed } })),
  ...LINKS.map(linkCase),
  ...["abc", "", "un secret de retrait", "é"].map((secret) => ({ name: `empreinte de « ${secret} »`, input: { secret } })),
  ...BUILT.map(({ name, build }) => ({ name: `lien bâti : ${name}`, input: { build } })),
  ...SERVER_LINKS.map(linkCase),
];

describe("connexion rapide — parité des codes", () => {
  parityCases("session/rapid_codes.cases.json", INPUTS, (input) => {
    const given = input as { typed?: string; link?: string; secret?: string; build?: Record<string, string> };
    if (given.typed !== undefined) return { code: parseQuickConnectCode(given.typed) };
    if (given.link !== undefined) return { link: readQuickConnectLink(given.link) };
    if (given.secret !== undefined) return { verifier: createHash("sha256").update(given.secret, "utf8").digest("base64url") };
    return { built: BUILT.find(({ build }) => build === given.build)!.built };
  });
});
