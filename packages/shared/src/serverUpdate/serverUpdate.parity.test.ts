/**
 * Parité de la carte « Serveur Tentacle » avec le cœur Rust
 * (`core/crates/tentacle-core/src/admin/server_update/`) — cas communs
 * `core/parity/admin/serverUpdate*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { compareServerVersions, parseServerVersion, type ServerInstall } from "./serverUpdateContract";
import { resolveServerUpdate, type ServerUpdateInput } from "./serverUpdateStatus";
import { buildUpdateCommands } from "./updateCommands";

const VERSIONS = [
  "1.22.3", " v1.22.10 ", "1.22", "1.22.3-beta", "1.40.0+preview.fab15c3", "1.40.0-preview", "1.40.0+", "V1.2.3", "01.002.0003",
  "12345.1.1", "1.1.1.1", "1.40.0+a.b-c", "1.40.0+.a", "1.40.0+a+b", `1.0.0+${"a".repeat(64)}`, `1.0.0+${"a".repeat(65)}`, "", "v", " 1.2.3 ",
];

const VERSION_PAIRS: ParityInput<{ a: string; b: string }>[] = [
  ...VERSIONS.map((a) => ({ name: `lire « ${a} »`, input: { a, b: "1.22.3" } })),
  { name: "n'importe face à une version", input: { a: "n'importe", b: "0.0.1" } },
  { name: "deux illisibles", input: { a: "x", b: "y" } },
  { name: "dizaines", input: { a: "1.22.10", b: "1.22.9" } },
];

const base = { current: "1.22.3", latest: "1.22.3", requiredByClients: "1.22.1", clientMinimum: "1.22.1" };
const UPDATES: ParityInput<ServerUpdateInput>[] = [
  { name: "à jour", input: base },
  { name: "conseillée", input: { ...base, latest: "1.22.4" } },
  { name: "en avance", input: { ...base, current: "1.40.0+preview.abc" } },
  { name: "dernière inconnue", input: { ...base, latest: null } },
  { name: "dernière illisible", input: { ...base, latest: "latest" } },
  { name: "exigence publiée", input: { ...base, latest: "1.23.0", requiredByClients: "1.23.0" } },
  { name: "exigence pas encore publiée", input: { ...base, latest: "1.22.4", requiredByClients: "1.23.0" } },
  { name: "exigence sans dernière connue", input: { ...base, latest: null, requiredByClients: "1.23.0" } },
  { name: "exigence de ce client", input: { ...base, clientMinimum: "1.24.0" } },
  { name: "deux exigences, la plus haute", input: { ...base, latest: "1.30.0", requiredByClients: "1.25.0", clientMinimum: "1.24.0" } },
  { name: "deux exigences égales", input: { ...base, latest: "1.30.0", requiredByClients: "v1.25.0", clientMinimum: "1.25.0" } },
  { name: "Store", input: { ...base, latest: "1.30.0", channel: "microsoft-store" } },
  { name: "Store, exigence", input: { ...base, clientMinimum: "1.30.0", channel: "microsoft-store" } },
  { name: "exigences illisibles", input: { ...base, requiredByClients: "x", clientMinimum: "" } },
  { name: "version en service illisible", input: { ...base, current: "dev", latest: "1.0.0", clientMinimum: "1.0.0" } },
];

const docker = (tag: string | null, repository = "ghcr.io/knaox/tentacle-tv"): ServerInstall => ({ runtime: "docker", repository, tag });
const COMMANDS: ParityInput<{ install: ServerInstall; latest: string | null }>[] = [
  { name: "sans étiquette", input: { install: docker(null), latest: "1.23.0" } },
  { name: "latest déclarée", input: { install: docker("latest"), latest: "1.23.0" } },
  { name: "figée en v", input: { install: docker("v1.22.3"), latest: "1.23.0" } },
  { name: "figée sans v", input: { install: docker("1.22.3"), latest: "1.23.0" } },
  { name: "figée, dernière inconnue", input: { install: docker("v1.22.3"), latest: null } },
  { name: "figée, dernière vide", input: { install: docker("v1.22.3"), latest: "" } },
  { name: "étiquette webOS", input: { install: docker("v1.22.2-webos-1.0.1"), latest: "1.23.0" } },
  { name: "étiquette dev", input: { install: docker("dev"), latest: "1.23.0" } },
  { name: "étiquette blanche", input: { install: docker("  "), latest: "1.23.0" } },
  { name: "dépôt vide", input: { install: docker(null, " "), latest: null } },
  { name: "dépôt à soi", input: { install: docker(" v1.2.3 ", "registry.local/tv"), latest: "2.0.0" } },
  { name: "podman", input: { install: { runtime: "podman", repository: "ghcr.io/knaox/tentacle-tv", tag: null }, latest: "1.23.0" } },
  { name: "hors conteneur", input: { install: { runtime: "none", repository: "", tag: null }, latest: "1.23.0" } },
  { name: "Store", input: { install: { runtime: "none", repository: "", tag: null, channel: "microsoft-store" }, latest: "1.23.0" } },
  { name: "Store dans un conteneur", input: { install: { ...docker(null), channel: "microsoft-store" }, latest: "1.23.0" } },
];

describe("carte « Serveur Tentacle » — parité", () => {
  parityCases("admin/serverVersions.cases.json", VERSION_PAIRS, ({ a, b }) => ({
    parsed: parseServerVersion(a),
    order: Math.sign(compareServerVersions(a, b)),
  }));
  parityCases("admin/serverUpdate.cases.json", UPDATES, (input) => resolveServerUpdate(input));
  parityCases("admin/updateCommands.cases.json", COMMANDS, ({ install, latest }) => buildUpdateCommands(install, latest));
});
