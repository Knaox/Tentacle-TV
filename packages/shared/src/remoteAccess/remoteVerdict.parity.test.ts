/**
 * Parité du verdict d'accès à distance avec le cœur Rust
 * (`core/crates/tentacle-core/src/admin/remote/`) — cas communs
 * `core/parity/admin/remoteVerdict.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { RemoteCheckItem, RemoteCheckReport } from "./remoteAccessContract";
import { remoteVerdict } from "./remoteVerdict";

function item(over: Partial<RemoteCheckItem>): RemoteCheckItem {
  return {
    service: "tentacle", scheme: "https", port: 443, host: "tv.example.com", family: 4, verdict: "open", httpStatus: 200,
    certificateExpires: "2027-01-01T00:00:00.000Z", ...over,
  };
}
function report(items: RemoteCheckItem[], v4: string | null = "203.0.113.5", outcome: RemoteCheckReport["outcome"] = "done"): RemoteCheckReport {
  return { checkedAt: "2026-10-06T00:00:00.000Z", outcome, publicIp: { v4, v6: null }, items };
}
const http80 = (verdict: RemoteCheckItem["verdict"], extra: Partial<RemoteCheckItem> = {}) =>
  item({ scheme: "http", port: 80, verdict, httpStatus: null, ...extra });
const timeout = item({ scheme: "http", port: 3000, host: null, verdict: "timeout", httpStatus: null });

type Input = { report: RemoteCheckReport | null; routerWanIp: string | null };
const cases: Array<[string, RemoteCheckReport | null, string | null]> = [
  ["sûr, port 80 qui redirige", report([item({}), http80("redirect", { httpStatus: 308 })]), null],
  ["HTTP clair ouvert", report([item({}), http80("open", { httpStatus: 200 })]), null],
  ["rien ne répond", report([timeout]), null],
  ["port 80 fermé, HTTPS ouvert", report([item({}), http80("timeout")]), null],
  ["refusé", report([item({ verdict: "refused", httpStatus: null })]), null],
  ["injoignable", report([item({ verdict: "unreachable", httpStatus: null })]), null],
  ["mandataire 502", report([item({ verdict: "http_error", httpStatus: 502 })]), null],
  ["erreur 500", report([item({ verdict: "http_error", httpStatus: 500 })]), null],
  ["erreur sans statut", report([item({ verdict: "http_error", httpStatus: null })]), null],
  ["autre service", report([item({ verdict: "wrong_service" })]), null],
  ["auto-signé", report([item({ verdict: "tls_self_signed", httpStatus: null, certificateExpires: null })]), null],
  ["expiré", report([item({ verdict: "tls_expired", httpStatus: null })]), null],
  ["DNS ailleurs", report([item({ verdict: "dns_mismatch", httpStatus: null })]), null],
  ["DNS absent", report([item({ verdict: "dns_error", httpStatus: null })]), null],
  ["IPv6 muet", report([item({}), item({ family: 6, verdict: "timeout", httpStatus: null })]), null],
  ["IPv6 non testable", report([item({}), item({ family: 6, verdict: "not_testable", httpStatus: null })]), null],
  ["rien de testable", report([item({ verdict: "not_testable", httpStatus: null })]), null],
  ["Jellyfin avec cible", report([item({}), item({ service: "jellyfin", port: 8920, verdict: "timeout", httpStatus: null })]), null],
  ["Jellyfin ouvert en HTTP", report([item({ service: "jellyfin", scheme: "http", port: 8096, verdict: "open" })]), null],
  ["CGNAT : box en 100.64", report([timeout]), "100.72.1.2"],
  ["CGNAT : WAN différente", report([timeout]), "198.51.100.7"],
  ["double NAT", report([timeout]), "192.168.1.10"],
  ["box qui dit la même adresse", report([timeout]), "203.0.113.5"],
  ["box en 100.200 (hors plage)", report([timeout]), "100.200.1.2"],
  ["WAN blanche", report([timeout]), "  "],
  ["WAN sans adresse publique connue", report([timeout], null), "198.51.100.7"],
  ["CGNAT mais tout ouvert", report([item({})]), "100.72.1.2"],
  ["service coupé", report([], null, "service_disabled"), "100.72.1.2"],
  ["pas de test", null, null],
  ["pas de test, box en 10.x", null, "10.0.0.1"],
  ["adresse privée mal formée", report([timeout]), "192.168.1"],
  ["octet trop grand", report([timeout]), "192.168.1.300"],
  ["plusieurs causes mêlées", report([
    item({ verdict: "tls_self_signed", httpStatus: null }), http80("timeout"), item({ family: 6, verdict: "timeout", httpStatus: null }),
    item({ service: "jellyfin", verdict: "refused", httpStatus: null }), item({ service: "jellyfin", verdict: "refused", port: 8920, httpStatus: null }),
  ]), "100.64.0.1"],
];
const INPUTS: ParityInput<Input>[] = cases.map(([name, r, routerWanIp]) => ({ name, input: { report: r, routerWanIp } }));

describe("accès à distance — parité", () => {
  parityCases("admin/remoteVerdict.cases.json", INPUTS, ({ report: r, routerWanIp }) => remoteVerdict(r, routerWanIp));
});
