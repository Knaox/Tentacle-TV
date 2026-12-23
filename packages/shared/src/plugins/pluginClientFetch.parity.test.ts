/**
 * Parité des requêtes déléguées (`clientFetch`) avec le cœur Rust
 * (`core/crates/tentacle-core/src/octave/client_fetch/policy.rs`) — cas communs
 * `core/parity/octave/client-fetch.*.cases.json` : le manifeste d'une
 * extension, les hôtes déclarables, l'adresse permise, la requête permise.
 *
 * Les en-têtes d'une même requête ne portent jamais DEUX fautes : le motif
 * nomme la première, et l'ordre d'un objet JSON n'est pas celui du cœur
 * (clés rangées) — la décision, elle, ne dépend pas de l'ordre.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { allowedUrl, checkClientFetchRequest, isDeclarableHost, readClientFetchManifest, type ClientFetchManifest } from "./pluginClientFetch";

const named = <T>(values: T[], name: (value: T) => string): ParityInput<T>[] => values.map((input) => ({ name: name(input), input }));
/** Coupé par CARACTÈRES : une demi-paire UTF-16 (un emoji tranché) n'est pas du JSON pour le cœur. */
const cut = (text: string | undefined, max: number) => Array.from(text ?? "").slice(0, max).join("");
const hosts16 = Array.from({ length: 16 }, (_, i) => `h${i}.example.com`);

// ── Les hôtes qu'une extension peut déclarer ──
const HOSTS = [
  "music.example.com", "www.example.com", "a.b.c.example.co.uk", "x-y.example.com", "1.example.com", "example.com1",
  "localhost", "nas.local", "printer.lan", "box.home", "svc.internal", "4.3.2.1.in-addr.arpa", "a.test", "a.invalid",
  "local.example.com", "home.example.com", "mylocal.com", "127.0.0.1", "10.0.0.1", "192.168.1.10", "example", "Example.com",
  "EXAMPLE.COM", "a..b.com", ".example.com", "example.com.", "-a.example.com", "a-.example.com", "exa mple.com", "[::1]",
  "*.example.com", "ex_ample.com", "éxample.com", "xn--xample-9ua.com", `${"a".repeat(63)}.com`, `${"a".repeat(64)}.com`,
  `${"a.".repeat(126)}com`, `${"ab.".repeat(84)}com`, "", "com", "1.2.3.example.com", "example.123", "example.12a",
];

// ── Les manifestes : `runtime.clientFetch` tel qu'une extension le donne ──
const MANIFESTS: unknown[] = [
  { hosts: ["music.example.com"], mediaHosts: ["*.media.example.net"] },
  { hosts: ["music.example.com"] },
  { hosts: ["music.example.com", "music.example.com", "www.example.com"], mediaHosts: ["*.a.example.net", "*.a.example.net", "b.example.net"] },
  { hosts: [] }, { hosts: ["ok.example.com", "localhost"] }, { hosts: ["ok.example.com", "127.0.0.1"] },
  { hosts: ["ok.example.com", "*.example.com"] }, { hosts: ["ok.example.com"], mediaHosts: ["*.local"] },
  { hosts: ["ok.example.com"], mediaHosts: ["*.*.example.com"] }, { hosts: ["ok.example.com"], mediaHosts: ["*example.com"] },
  { hosts: ["ok.example.com"], mediaHosts: ["*."] }, { hosts: ["ok.example.com"], mediaHosts: "cdn.example.com" },
  { hosts: ["ok.example.com"], mediaHosts: null }, { hosts: ["ok.example.com"], mediaHosts: [] }, { hosts: ["ok.example.com"], mediaHosts: [42] },
  { hosts: "music.example.com" }, { hosts: null }, { hosts: [null] }, { hosts: [1] }, { mediaHosts: ["cdn.example.com"] }, {},
  { hosts: hosts16 }, { hosts: [...hosts16, "h16.example.com"] }, { hosts: ["ok.example.com"], mediaHosts: [...hosts16, "h16.example.com"] },
  { hosts: ["Example.com"] }, { hosts: ["ok.example.com"], extra: true }, null, [], ["music.example.com"], "music.example.com", 3, true,
];

// ── Les adresses, contre une liste d'hôtes (exacts, et jokers des flux) ──
const EXACT = ["music.example.com", "www.example.com"];
const MEDIA = ["*.media.example.net", "cdn.example.org"];
const URLS: Array<{ raw: string; patterns: string[] }> = [
  ...[
    "https://music.example.com/api/search?x=1", "https://MUSIC.example.com/a", "https://music.example.com:443/a", "https://music.example.com:8443/a",
    "http://music.example.com/a", "https://user@music.example.com/a", "https://user:pw@music.example.com/a", "https://:pw@music.example.com/a",
    "https://music.example.com.evil.com/a", "https://evilmusic.example.com/a", "https://www.example.com", "https://example.com/a",
    "https://music.example.com/a b?c=d e#frag", "https://music.example.com/%2e%2e/x", "https://music.example.com/../../etc", " https://music.example.com/a ",
    "https://music.example.com\t/a", "https://music.example.com./a", "ftp://music.example.com/a", "music.example.com/a", "", "https://",
    "https://[::1]/a", "https://127.0.0.1/a", "HTTPS://music.example.com/a", "https://music.example.com/é?q=ü",
  ].map((raw) => ({ raw, patterns: EXACT })),
  ...[
    "https://a.media.example.net/v.mp4", "https://a.b.media.example.net/v", "https://media.example.net/v", "https://xmedia.example.net/v",
    "https://cdn.example.org/v", "https://a.cdn.example.org/v", "https://A.MEDIA.example.net/v", "https://a.media.example.net:444/v",
  ].map((raw) => ({ raw, patterns: MEDIA })),
  { raw: "https://music.example.com/a", patterns: [] },
];

// ── Les requêtes, contre un manifeste ──
const MANIFEST: ClientFetchManifest = { hosts: ["music.example.com", "www.example.com"], mediaHosts: ["*.media.example.net"] };
const OK = { method: "POST", url: "https://music.example.com/api/search?x=1", headers: { "Content-Type": "application/json" }, body: "{}" };
const GET = { method: "GET", url: "https://music.example.com/v1/track" };
const many = (count: number) => Object.fromEntries(Array.from({ length: count }, (_, i) => [`x-h${i}`, "v"]));
const REQUESTS: unknown[] = [
  OK, GET, { ...GET, kind: "play" }, { ...GET, kind: "prefetch", burst: true }, { ...GET, kind: "prefetch", burst: false }, { ...GET, burst: false },
  { ...GET, burst: true }, { ...GET, kind: "play", burst: true }, { ...GET, burst: "yes" }, { ...GET, kind: "other" }, { ...GET, kind: null },
  { ...GET, method: "PUT" }, { ...GET, method: "get" }, { ...GET, method: null }, { url: GET.url }, { ...GET, url: 42 }, { method: "GET" },
  { ...GET, url: "http://music.example.com/a" }, { ...GET, url: "https://other.example.com/a" }, { ...GET, url: "https://music.example.com:444/a" },
  { ...GET, url: "https://u:p@music.example.com/a" }, { ...GET, url: `https://music.example.com/${"a".repeat(4070)}` },
  { ...GET, url: `https://music.example.com/${"a".repeat(4080)}` }, { ...GET, url: "https://a.media.example.net/v" },
  // La borne des 64 Kio du corps est tenue par les tests du cœur (`client_fetch/tests.rs`) : ici, des cas légers.
  { ...GET, body: "x" }, { ...OK, body: 3 }, { ...OK, body: null }, { ...OK, body: "" }, { ...OK, body: "é" },
  ...[5000, 1, 8000, 8001, 0, -1, 1.5, "5000", null, 5000.0, 1e3].map((timeoutMs) => ({ ...GET, timeoutMs })),
  ...[1, 2 * 1024 * 1024, 2 * 1024 * 1024 + 1, 0, 2.5, "10", null].map((maxBytes) => ({ ...GET, maxBytes })),
  ...["Cookie", "cookie2", "Authorization", "Proxy-Authorization", "Host", "Connection", "Keep-Alive", "Content-Length", "Transfer-Encoding",
    "TE", "Trailer", "Upgrade", "Expect", "Sec-Fetch-Mode", "X-Tentacle-Token", "X-Emby-Token", "X-MediaBrowser-Token", "X-Forwarded-For",
    "Forwarded", "X-Real-IP", "Via", "Accept", "User-Agent", "Referer", "Origin", "X-Custom", "Content-Type", "Sec", "Proxy", "x-forwarded",
    "bad header", "bad:header", "é", "", "a".repeat(64), "a".repeat(65), "x{y}"].map((name) => ({ ...GET, headers: { [name]: "v" } })),
  // « X-V » compte 3 octets : 8 189 de valeur tiennent tout juste dans les 8 Kio.
  ...["", "a\r\nb", "a\nb", "a\0b", "é", "a".repeat(8 * 1024 - 3), "a".repeat(8 * 1024 - 2), "é".repeat(4094), "é".repeat(4095)].map(
    (value) => ({ ...GET, headers: { "X-V": value } }),
  ),
  { ...GET, headers: { "X-😀": "v" } }, { ...GET, headers: { ["😀".repeat(40)]: "v" } },
  { ...GET, headers: { "X-V": 3 } }, { ...GET, headers: { "X-V": null } }, { ...GET, headers: null }, { ...GET, headers: [] }, { ...GET, headers: "x" },
  { ...GET, headers: many(20) }, { ...GET, headers: many(21) }, { ...GET, headers: {} },
  { ...GET, headers: { "X-A": "a".repeat(4000), "X-B": "b".repeat(4000) } }, { ...GET, headers: { "X-A": "a".repeat(4096), "X-B": "b".repeat(4096) } },
  null, [], "GET", 3, {},
];

describe("requêtes déléguées — parité", () => {
  parityCases("octave/client-fetch.hosts.cases.json", named(HOSTS, (host) => `hôte ${cut(JSON.stringify(host), 60)}`), (host) =>
    isDeclarableHost(host),
  );
  parityCases("octave/client-fetch.manifest.cases.json", named(MANIFESTS, (raw) => `manifeste ${cut(JSON.stringify(raw), 80)}`), (raw) =>
    readClientFetchManifest(raw),
  );
  parityCases("octave/client-fetch.url.cases.json", named(URLS, ({ raw, patterns }) => `adresse ${JSON.stringify(raw)} contre ${patterns[0] ?? "rien"}`), ({ raw, patterns }) =>
    allowedUrl(raw, patterns)?.href ?? null,
  );
  parityCases("octave/client-fetch.check.cases.json", named(REQUESTS, (request) => `requête ${cut(JSON.stringify(request), 90)}`), (request) =>
    checkClientFetchRequest(request, MANIFEST),
  );
});
