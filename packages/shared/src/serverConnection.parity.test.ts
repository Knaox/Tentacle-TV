/**
 * Parité de `normalizeServerUrl` avec le cœur Rust
 * (`core/crates/tentacle-core/src/session/verify.rs`) : la même adresse
 * tapée, la même adresse nettoyée — cas communs `core/parity/session/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { normalizeServerUrl } from "./serverConnection";

const RAW: Array<[string, string]> = [
  ["adresse simple", "https://tentacle.test"],
  ["blancs autour", "  https://tentacle.test  "],
  ["blancs de JavaScript (insécable, BOM)", " ﻿https://tentacle.test "],
  ["une barre finale", "https://tentacle.test/"],
  ["plusieurs barres finales", "https://tentacle.test///"],
  ["un chemin garde ses barres du milieu", "https://tentacle.test/base//chemin/"],
  ["port 443 en HTTPS", "https://tentacle.test:443"],
  ["port 443 en HTTPS, puis un chemin", "https://tentacle.test:443/base"],
  ["port 443 en HTTPS, puis une barre finale", "https://tentacle.test:443/"],
  ["port 80 en HTTP", "http://192.168.1.10:80"],
  ["port 80 en HTTPS : il reste", "https://tentacle.test:80"],
  ["port 443 en HTTP : il reste", "http://tentacle.test:443"],
  ["un port qui commence pareil", "https://tentacle.test:4430"],
  ["un port 8080", "http://tentacle.test:8080"],
  ["un port suivi d'une lettre", "https://tentacle.test:443abc"],
  ["un port suivi d'un tiret bas", "https://tentacle.test:443_x"],
  ["un port suivi de paramètres", "https://tentacle.test:443?x=1"],
  ["un port suivi d'une ancre", "https://tentacle.test:443#haut"],
  ["un port suivi d'une lettre accentuée", "https://tentacle.test:443é"],
  ["protocole en majuscules : rien n'est retiré", "HTTPS://tentacle.test:443"],
  ["sans protocole : le port reste", "tentacle.test:443"],
  ["adresse IPv6", "https://[::1]:443"],
  ["identifiants dans l'adresse", "https://user:secret@tentacle.test:443"],
  ["rien", ""],
  ["des blancs seulement", "   "],
  ["des barres seulement", "///"],
  ["protocole seul", "https://"],
  ["protocole et port seuls", "https://:443"],
];

const INPUTS: ParityInput<string>[] = RAW.map(([name, input]) => ({ name, input }));

describe("adresse du serveur — parité", () => {
  parityCases("session/normalize_server_url.cases.json", INPUTS, (raw) => normalizeServerUrl(raw));
});
