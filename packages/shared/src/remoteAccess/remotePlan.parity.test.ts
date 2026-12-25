/**
 * Parité du plan de l'accès à distance avec le cœur Rust
 * (`core/crates/tentacle-core/src/admin/remote/plan.rs`) — cas communs
 * `core/parity/admin/remotePlan.cases.json`.
 */
import { describe } from "vitest";
import { parityCases } from "@tentacle-tv/core/parity";
import { directPlayIssues, portCheckable, reachabilityOf, suggestedPublicUrls } from "./exposurePlan";
import { planPorts } from "./portPlan";
import type { RemoteCheckReport, ReverseProxyKind } from "./remoteAccessContract";

const item = (verdict: string, scheme = "https", service = "tentacle") => ({
  service, scheme, port: 443, host: "tv.example.com", family: 4, verdict, httpStatus: null, certificateExpires: null,
});
const report = (outcome: string, items: unknown[] = []): RemoteCheckReport =>
  ({ checkedAt: "2026-11-13T00:00:00.000Z", outcome, publicIp: { v4: "203.0.113.5", v6: null }, items }) as RemoteCheckReport;

const CASES = [
  ...(["none", "caddy", "traefik", "other"] as ReverseProxyKind[]).flatMap((proxy) => [null, 8096, 0].flatMap((jellyfinHostPort) => [false, true].map((directPlayPublic) => ({
    name: `ports ${proxy} ${jellyfinHostPort} ${directPlayPublic}`, input: { kind: "ports", proxy, hostPort: 3000, jellyfinHostPort, directPlayPublic },
  })))),
  ...[
    [null, true, undefined], [null, false, undefined], [null, true, false], [report("done", [item("open")]), true, false],
    [report("service_unavailable"), true, true], [report("rate_limited"), true, true], [report("done", []), true, true],
    [report("done", [item("open", "http")]), true, true], [report("done", [item("timeout")]), true, true],
    [report("done", [item("tls_expired")]), true, undefined],
  ].map(([r, enabled, online], index) => ({ name: `joignabilité ${index}`, input: { kind: "reach", report: r, enabled, online } })),
  ...[["none", "203.0.113.5", 8096], ["none", "2001:db8::1", null], ["caddy", "203.0.113.5", 8096], ["none", null, 8096], ["none", "", 0]].map(
    ([proxy, publicIp, jellyfinPort], index) => ({ name: `adresses ${index}`, input: { kind: "urls", proxy, publicIp, hostPort: 3000, jellyfinPort } }),
  ),
  ...[[true, "", false, ""], [true, " ", true, ""], [true, "http://x", true, "https://y"], [false, "", true, ""], [true, "x", true, "  "]].map(
    ([enabled, privateUrl, publicEnabled, publicUrl], index) => ({ name: `lecture directe ${index}`, input: { kind: "direct", enabled, privateUrl, publicEnabled, publicUrl } }),
  ),
  ...[80, 443, 3000, 1023, 1024, 49151, 49152, 8096, 3000.5, 65535].map((port) => ({ name: `port ${port}`, input: { kind: "port", port } })),
];

describe("plan de l'accès à distance — parité", () => {
  parityCases("admin/remotePlan.cases.json", CASES, (input: Record<string, unknown>) => {
    switch (input.kind) {
      case "ports": return planPorts(input as never);
      case "reach": return reachabilityOf(input.report as RemoteCheckReport | null, input.enabled as boolean, input.online as boolean | undefined);
      case "urls": return suggestedPublicUrls(input as never);
      case "direct": return directPlayIssues(input as never);
      default: return portCheckable(input.port as number);
    }
  });
});
