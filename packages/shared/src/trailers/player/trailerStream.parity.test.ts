/**
 * Parité de la lecture d'un flux relayé avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/trailer_stream.rs`) : l'adresse et la
 * sorte du flux que `parseTrailerResolve` tire d'une réponse de
 * `/api/trailers/resolve` — `core/parity/discovery/trailerStreamRead.cases.json`.
 * (Le cœur ne lit pas encore les qualités ni les sous-titres.)
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { parseTrailerResolve } from "./trailerStream";

const HLS = "application/vnd.apple.mpegurl";
const BODIES: Array<[string, unknown]> = [
  ["maître HLS relayé", { path: "/api/trailers/media/abc/master.m3u8", mimeType: HLS }],
  ["MP4 relayé", { path: "/api/trailers/media/abc/video.mp4", mimeType: "video/mp4" }],
  ["chemin et adresse : le chemin d'abord", { path: "/api/trailers/media/abc", url: "https://ailleurs.example/v.mp4" }],
  ["serveur d'avant : une adresse", { url: "https://tentacle.example/api/trailers/media/old.mp4" }],
  ["chemin sans barre : l'adresse", { path: "api/trailers/x", url: "http://192.168.1.2/v.m3u8", mimeType: HLS }],
  ["chemin sans barre, sans adresse", { path: "api/trailers/x" }],
  ["adresse qui n'est pas http", { url: "ftp://exemple/v.mp4" }],
  ["chemin d'un autre type", { path: 12, url: 7 }],
  ["sans flux", { mimeType: HLS }],
  ["type d'un autre genre", { path: "/api/trailers/media/abc", mimeType: 3 }],
  ["une liste", [{ path: "/api/trailers/media/abc" }]],
  ["null", null],
  ["un texte", "flux"],
];
const SERVERS = ["https://tentacle.example", "http://192.168.1.2:3001", ""];

const cases: ParityInput<{ body: unknown; serverUrl: string }>[] = BODIES.flatMap(([name, body]) =>
  SERVERS.map((serverUrl) => ({ name: `${name} — serveur « ${serverUrl} »`, input: { body, serverUrl } })));

describe("flux relayé d'une bande-annonce — parité", () => {
  parityCases("discovery/trailerStreamRead.cases.json", cases, ({ body, serverUrl }) => {
    const stream = parseTrailerResolve(body, serverUrl);
    return stream ? { url: stream.url, hls: stream.type === "m3u8" } : null;
  });
});
