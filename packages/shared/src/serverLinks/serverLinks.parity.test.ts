/**
 * Parité du verdict des liens du serveur avec le cœur Rust
 * (`core/crates/tentacle-core/src/admin/links.rs`) — cas communs
 * `core/parity/admin/serverLinks.cases.json`. Le cœur lit l'hôte sans le
 * `URL` de WHATWG : pas de forme exotique ici (IPv4 en hexadécimal, IDNA).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { LinkProbe, ServerLinksReport } from "./serverLinksContract";
import { evaluateServerLinks, linkHostKind } from "./serverLinksVerdict";

const URLS = [
  "https://tv.example.com", "http://tv.example.com/", " https://TV.Example.COM:8443/x ", "http://localhost:3000", "http://app.localhost",
  "http://127.0.0.1", "http://0.0.0.0:80", "http://[::1]:8096", "http://[fd00::12]", "http://[FE80::1]", "http://[2001:db8::1]",
  "http://192.168.1.20:8096", "http://10.0.0.5", "http://172.16.0.1", "http://172.32.0.1", "http://169.254.1.1", "http://100.64.1.2",
  "http://100.200.1.2", "http://8.8.8.8", "http://999.1.1.1", "http://jellyfin:8096", "http://nas.local", "http://box.home.arpa",
  "http://media.lan", "http://user:pass@tv.example.com", "ftp://tv.example.com", "tv.example.com", "", "http://", "https://a.b?x=1#y",
];
const probe = (result: LinkProbe["result"], cors: boolean | null = true): LinkProbe => ({ result, httpStatus: 200, version: "1.40.0", cors, detail: null });
function report(over: { url?: string | null; source?: "config" | "env" | null; tprobe?: LinkProbe | null; enabled?: boolean; pub?: string | null; priv?: string | null; pprobe?: LinkProbe | null; vprobe?: LinkProbe | null; legacy?: boolean | null }): ServerLinksReport {
  return {
    checkedAt: "2026-11-13T00:00:00.000Z",
    tentacle: { url: over.url ?? null, source: over.source ?? null, probe: over.tprobe ?? null },
    direct: { enabled: over.enabled ?? false, publicUrl: over.pub ?? null, privateUrl: over.priv ?? null, publicProbe: over.pprobe ?? null, privateProbe: over.vprobe ?? null },
    legacyClientsRelayed: over.legacy ?? null, jellyfinUrl: null,
  };
}
const REPORTS: Array<[string, ServerLinksReport]> = [
  ["rien de réglé", report({})],
  ["lien public sûr et sondé", report({ url: "https://tv.example.com", tprobe: probe("ok") })],
  ["lien public pas sondé", report({ url: "https://tv.example.com" })],
  ["lien public en HTTP", report({ url: "http://tv.example.com", tprobe: probe("ok") })],
  ["lien du réseau local", report({ url: "http://192.168.1.20:3000", tprobe: probe("ok"), source: "env" })],
  ["lien interne", report({ url: "http://tentacle:3000", tprobe: probe("timeout") })],
  ["lien vers un autre serveur", report({ url: "https://tv.example.com", tprobe: probe("other-server") })],
  ["lien vide", report({ url: "" })],
  ["lecture directe coupée", report({ url: "https://tv.example.com", enabled: false, priv: "http://192.168.1.20:8096" })],
  ["lecture directe sans adresse privée", report({ enabled: true, pub: "https://jf.example.com" })],
  ["lecture directe à la maison", report({ enabled: true, priv: "http://192.168.1.20:8096", vprobe: probe("ok"), legacy: true })],
  ["lecture directe interne", report({ enabled: true, priv: "http://jellyfin:8096", vprobe: probe("ok") })],
  ["lecture directe publique en HTTP sous une page HTTPS", report({ url: "https://tv.example.com", enabled: true, pub: "http://jf.example.com", priv: "http://10.0.0.2:8096", pprobe: probe("ok"), vprobe: probe("ok") })],
  ["lecture directe publique sans CORS", report({ enabled: true, pub: "https://jf.example.com", priv: "http://10.0.0.2:8096", pprobe: probe("ok", false), vprobe: probe("unreachable") })],
  ["lecture directe publique privée", report({ enabled: true, pub: "http://192.168.1.2:8096", priv: "http://10.0.0.2:8096" })],
  ["lecture directe publique vide", report({ enabled: true, pub: "", priv: "http://10.0.0.2:8096", vprobe: probe("http-error") })],
];

describe("liens du serveur — parité", () => {
  parityCases("admin/linkHostKind.cases.json", URLS.map((url) => ({ name: url || "(vide)", input: { url } })), ({ url }) => linkHostKind(url));
  parityCases("admin/serverLinks.cases.json", REPORTS.map(([name, input]): ParityInput<ServerLinksReport> => ({ name, input })), (input) => evaluateServerLinks(input));
});
