#!/usr/bin/env node
// La tranche verticale, vue de NODE : le cœur en WebAssembly, par ses trois
// fonctions — une règle pure, un appel Jellyfin réel, la base locale, un
// évènement, et le temps d'un aller-retour de 200 cartes.
//
//   core/tools/build-wasm.sh
//   TENTACLE_PROBE_JELLYFIN=https://mon-jellyfin node core/tools/probe-node.mjs
//
// C'est aussi la preuve de la cible « bibliothèque pour Node » : le serveur
// Tentacle pourra charger les règles du cœur de cette façon.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

/**
 * Un faux serveur de sockets, sur la boucle locale : il renvoie chaque texte
 * reçu précédé de « écho : » et suit la fermeture du client. Réduit à ce que
 * la sonde envoie (une trame courte, masquée) — pas un serveur de sockets.
 */
function echoSockets() {
  const server = createServer((_request, response) => response.writeHead(200).end("{}"));
  server.on("upgrade", (request, socket) => {
    const accept = createHash("sha1").update(`${request.headers["sec-websocket-key"]}258EAFA5-E914-47DA-95CA-C5AB0DC85B11`).digest("base64");
    socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n\r\n`);
    socket.on("data", (frame) => {
      const opcode = frame[0] & 0x0f;
      const length = frame[1] & 0x7f;
      const mask = frame.subarray(2, 6);
      const payload = Buffer.from(frame.subarray(6, 6 + length)).map((byte, index) => byte ^ mask[index % 4]);
      if (opcode === 0x8) return socket.end(Buffer.concat([Buffer.from([0x88, payload.length]), payload]));
      if (opcode !== 0x1) return undefined;
      const text = Buffer.from(`écho : ${payload.toString("utf8")}`);
      return socket.write(Buffer.concat([Buffer.from([0x81, text.length]), text]));
    });
  });
  return new Promise((ready) => {
    server.listen(0, "127.0.0.1", () => ready({ url: `ws://127.0.0.1:${server.address().port}`, stop: () => server.close() }));
  });
}

const dist = resolve(dirname(fileURLToPath(import.meta.url)), "../../packages/core/dist/wasm");
const core = await import(resolve(dist, "tentacle_core.js"));
await core.default({ module_or_path: readFileSync(resolve(dist, "tentacle_core_bg.wasm")) });

const ask = async (intent) => JSON.parse(await core.dispatch(JSON.stringify(intent)));
const report = {};

report.notStarted = (await ask({ domain: "probe", type: "cards", count: 1 })).code;
report.start = await core.start("{}");
const events = [];
// Comme une app : les demandes du cœur à la plateforme (`host`) reçoivent
// leur réponse par une intention ; le reste est un évènement ordinaire.
const appStorage = new Map();
const device = { platform: "server", deviceName: "Sonde Node", clientName: "Tentacle TV - Sonde", appVersion: "0.0.0" };
/** Le tri de texte de l'hôte : un rang par clé, d'après `Intl.Collator` (le pendant de `collateRanks`, `packages/core`). */
function collateRanks(keys, { locale, sensitivity, numeric }) {
  const collator = new Intl.Collator(locale ?? undefined, { ...(sensitivity ? { sensitivity } : {}), ...(numeric ? { numeric: true } : {}) });
  const order = keys.map((_, index) => index).sort((a, b) => collator.compare(keys[a], keys[b]));
  const ranks = new Array(keys.length).fill(0);
  let rank = 0;
  order.forEach((index, position) => {
    if (position > 0 && collator.compare(keys[order[position - 1]], keys[index]) !== 0) rank += 1;
    ranks[index] = rank;
  });
  return ranks;
}

function answerHost(request) {
  if (request.kind === "storageSet") return appStorage.set(request.key, request.value), { kind: "done" };
  if (request.kind === "storageGet") return { kind: "value", value: appStorage.get(request.key) ?? null };
  if (request.kind === "storageRemove") return appStorage.delete(request.key), { kind: "done" };
  if (request.kind === "deviceInfo") return { kind: "deviceInfo", device };
  if (request.kind === "collate") return { kind: "ranks", ranks: collateRanks(request.keys, request.collation) };
  return { kind: "failed", code: "unsupported" };
}
core.subscribe((eventJson) => {
  const event = JSON.parse(eventJson);
  if (event.domain !== "host") return void events.push(event);
  const response = { domain: "host", type: "response", id: event.id, result: answerHost(event.request) };
  queueMicrotask(() => void core.dispatch(JSON.stringify(response)));
});

const rule = await ask({ domain: "capabilities", type: "resolve", source: { version: "1.30.0" } });
report.rule = { status: rule.status, capabilities: rule.data.capabilities.length, newestMissingSince: rule.data.newestMissingSince };

const storage = await ask({ domain: "probe", type: "storage", key: "essai", value: "42" });
report.storage = storage.data;

// La minuterie de l'hôte (setTimeout sous Node) : une attente, une répétition à côté.
const timer = await ask({ domain: "probe", type: "timer", delayMs: 200 });
report.timer = timer.data;

// Les services de la plateforme, par la porte : stockage de l'app, coffre (cette
// sonde n'en a pas), identité de l'appareil, et un identifiant tiré du hasard de l'hôte.
const platform = await ask({ domain: "probe", type: "platform", key: "tentacle_probe", value: "42" });
report.platform = platform.status === "ok" ? { ...platform.data, uuid: platform.data.uuid.replace(/[0-9a-f]/g, "x") } : platform;

// Les sockets de l'hôte (le WebSocket de Node) : ouverture, envoi, écho, fermeture.
const echo = await echoSockets();
const socket = await ask({ domain: "probe", type: "socket", url: echo.url, text: "coucou" });
report.socket = socket.status === "ok" ? socket.data : socket;
echo.stop();
report.socketNobody = (await ask({ domain: "probe", type: "socket", url: "ws://127.0.0.1:1", text: "x" })).code;

const jellyfin = process.env.TENTACLE_PROBE_JELLYFIN;
if (jellyfin) {
  const info = await ask({ domain: "session", type: "serverInfo", baseUrl: jellyfin });
  // L'adresse et l'identifiant du serveur ne sortent pas dans le rapport.
  report.jellyfin = info.status === "ok" ? { status: "ok", version: info.data.version, ready: info.data.ready } : info;
  report.events = events.map((event) => ({ type: event.type, ready: event.ready }));
}
const refused = await ask({ domain: "session", type: "serverInfo", baseUrl: "http://127.0.0.1:1" });
report.unreachable = refused.code;

// Aller-retour de 200 cartes : sérialisation Rust, passage, JSON.parse.
const intent = JSON.stringify({ domain: "probe", type: "cards", count: 200 });
const durations = [];
let bytes = 0;
for (let i = 0; i < 60; i++) {
  const before = performance.now();
  const text = await core.dispatch(intent);
  const cards = JSON.parse(text).data;
  durations.push(performance.now() - before);
  bytes = text.length;
  if (cards.length !== 200) throw new Error("liste incomplète");
}
durations.sort((a, b) => a - b);
report.cards200 = { bytes, medianMs: +durations[30].toFixed(3), p95Ms: +durations[57].toFixed(3) };

console.log(JSON.stringify(report, null, 2));
