import { createHash, randomBytes } from "node:crypto";
import { parseQuickConnectLink, quickConnectRelayCheckChar } from "@tentacle-tv/shared";
import { describe, expect, it } from "vitest";
import type { PairingCall, PairingReply } from "../passwordPairing";
import { NO_CODE, codeViewAfter, type CodeEvent, type CodeView } from "./codeDisplay";
import { claimQuickConnect, startQuickConnect, type QuickConnectSecret } from "./deviceSession";
import { followRelayRequest, startRelayRequest } from "./relayRequest";
import { runServerCode } from "./runServerCode";

const drawSecret = (): QuickConnectSecret => {
  const secret = randomBytes(32).toString("base64url");
  return { secret, verifier: verifierOf(secret) };
};
const verifierOf = (secret: string) => createHash("sha256").update(secret).digest("base64url");
const SESSION = { session: "device", token: "jeton-d-appareil", user: { id: "u1", name: "Nora" }, server: { serverId: "maison" } };
const RELAY_CODE = "K7QF2M9" + quickConnectRelayCheckChar("K7QF2M9");

/** L'horloge et l'attente, sans une seconde réelle ; `after` : ce que fait le téléphone à cet instant. */
function clock(after: Record<number, () => void> = {}) {
  let ms = 0;
  let stopped = false;
  return {
    now: () => ms,
    stop: () => { stopped = true; },
    pause: async (seconds: number) => {
      const before = ms;
      ms += seconds * 1000;
      for (const [at, act] of Object.entries(after)) if (Number(at) * 1000 > before && Number(at) * 1000 <= ms) act();
      return !stopped;
    },
  };
}

/** Un serveur Tentacle, réduit à la connexion rapide : il ne connaît que les empreintes. */
function fakeServer(now: () => number) {
  let last = 100_000;
  const pending = new Map<string, { code: string; until: number; state: "pending" | "approved" | "denied" }>();
  const seen: { path: string; body: Record<string, unknown> }[] = [];
  const current = () => [...pending.values()].at(-1);
  const call: PairingCall = async (path, init) => {
    const body = JSON.parse(init.body ?? "{}") as Record<string, string>;
    seen.push({ path, body });
    if (path === "/api/quick-connect/initiate") {
      last += 1;
      pending.set(body.verifier, { code: String(last), until: now() + 300_000, state: "pending" });
      return { status: 200, body: { code: String(last), expiresIn: 300, interval: 2, serverId: "maison", serverName: "Maison" } };
    }
    const verifier = verifierOf(body.secret);
    const found = pending.get(verifier);
    if (!found || (found.state === "pending" && found.until <= now())) return { status: 200, body: { status: "expired" } };
    if (found.state === "pending") return { status: 200, body: { status: "pending", interval: 2 } };
    pending.delete(verifier);
    return { status: 200, body: found.state === "denied" ? { status: "denied" } : { status: "approved", delivered: SESSION } };
  };
  const settle = (state: "approved" | "denied") => () => { const request = current(); if (request) request.state = state; };
  return { call, seen, approve: settle("approved"), deny: settle("denied") };
}

function screen() {
  let view: CodeView = NO_CODE;
  const shown: CodeView[] = [];
  return { shown, emit: (event: CodeEvent) => { view = codeViewAfter(view, event); shown.push(view); } };
}

const answering = (reply: PairingReply): PairingCall => async () => reply;

describe("la demande d'une TV", () => {
  it("dépose l'empreinte, jamais le secret, et rend un lien que le mobile lit", async () => {
    const server = fakeServer(() => 0);
    const drawn = drawSecret();
    const started = await startQuickConnect({ deviceName: "Apple TV", verifier: drawn.verifier }, server.call);
    if (!started.ok) throw new Error("demande refusée");
    expect(started).toMatchObject({ code: "100001", expiresInS: 300, intervalS: 2 });
    expect(started.link).toBe("tentacle://quick-connect#v=1&c=100001&s=maison");
    expect(parseQuickConnectLink(started.link)).toMatchObject({ code: "100001", serverId: "maison" });
    expect(server.seen[0].body).toEqual({ kind: "tv", deviceName: "Apple TV", verifier: drawn.verifier });
  });

  it("un serveur qui ne la fait pas renvoie au jumelage ; une panne se réessaie", async () => {
    const start = (reply: PairingReply) => startQuickConnect({ deviceName: "TV", verifier: "v" }, answering(reply));
    for (const status of [400, 403, 404, 429]) expect(await start({ status, body: {} })).toEqual({ ok: false, reason: "unsupported" });
    expect(await start({ status: 200, body: { code: "abc" } })).toEqual({ ok: false, reason: "unsupported" });
    expect(await start({ status: 200, body: null })).toEqual({ ok: false, reason: "unsupported" });
    expect(await start({ status: 502, body: {} })).toEqual({ ok: false, reason: "failed" });
    expect(await start({ status: null, failure: "timeout" })).toEqual({ ok: false, reason: "failed" });
    expect(await startQuickConnect({ deviceName: "TV", verifier: "v" }, () => Promise.reject(new Error("coupé")))).toEqual({ ok: false, reason: "failed" });
  });

  it("ne prend qu'une session de TÉLÉVISEUR", async () => {
    const claim = (body: unknown) => claimQuickConnect("s", answering({ status: 200, body }));
    expect(await claim({ status: "approved", delivered: SESSION })).toEqual({ kind: "approved", account: { token: "jeton-d-appareil", user: { id: "u1", name: "Nora" } } });
    expect(await claim({ status: "approved", delivered: { ...SESSION, session: "account" } })).toEqual({ kind: "broken" });
    expect(await claim({ status: "approved", sealed: {} })).toEqual({ kind: "broken" });
    expect(await claim({ status: "pending", interval: 5 })).toEqual({ kind: "pending", intervalS: 5 });
    expect(await claim("n'importe quoi")).toEqual({ kind: "unanswered" });
  });
});

describe("la suite des états, serveur connu", () => {
  const run = async (after: (server: ReturnType<typeof fakeServer>, time: ReturnType<typeof clock>) => Record<number, () => void>) => {
    const acts: Record<number, () => void> = {};
    const time = clock(acts);
    const server = fakeServer(time.now);
    Object.assign(acts, after(server, time));
    const view = screen();
    const end = await runServerCode({ deviceName: "Apple TV", drawSecret, call: server.call, pause: time.pause, now: time.now, emit: view.emit });
    return { end, shown: view.shown, server, seconds: time.now() / 1000 };
  };

  it("autorisée : la TV reçoit sa session au relevé suivant", async () => {
    const { end, shown, seconds } = await run((server) => ({ 9: server.approve }));
    expect(end).toEqual({ kind: "approved", account: { token: "jeton-d-appareil", user: { id: "u1", name: "Nora" } } });
    expect(shown).toEqual([{ phase: "active", code: "100001", link: "tentacle://quick-connect#v=1&c=100001&s=maison", lifetimeS: 300, denied: false }]);
    expect(seconds).toBe(10);
  });

  it("refusée : un nouveau code arrive seul, et l'écran le dit ; il marche", async () => {
    const { end, shown } = await run((server) => ({ 5: server.deny, 20: server.approve }));
    expect(end.kind).toBe("approved");
    expect(shown.map(({ phase, code, denied }) => ({ phase, code, denied }))).toEqual([
      { phase: "active", code: "100001", denied: false },
      { phase: "loading", code: null, denied: true },
      { phase: "active", code: "100002", denied: true },
    ]);
  });

  it("sans réponse du téléphone : le code expire et attend un appui", async () => {
    const { end, shown, seconds } = await run(() => ({}));
    expect(end).toEqual({ kind: "stopped" });
    expect(shown.at(-1)).toMatchObject({ phase: "expired", code: "100001", link: null });
    expect(seconds).toBe(300);
  });

  it("l'écran s'en va : plus un appel, rien à montrer", async () => {
    const { end, shown, server } = await run((_, time) => ({ 7: time.stop }));
    expect(end).toEqual({ kind: "stopped" });
    expect(shown).toHaveLength(1);
    expect(server.seen.filter(({ path }) => path.endsWith("/claim"))).toHaveLength(3);
  });

  it("une panne passagère ne compte pas ; muet jusqu'au bout, le code expire", async () => {
    const time = clock();
    const server = fakeServer(time.now);
    let cut = true;
    const call: PairingCall = (path, init) => (path.endsWith("/claim") && cut ? Promise.reject(new Error("coupé")) : server.call(path, init));
    const view = screen();
    const pause = async (seconds: number) => { if (time.now() > 20_000) { cut = false; server.approve(); } return time.pause(seconds); };
    expect((await runServerCode({ deviceName: "TV", drawSecret, call, pause, now: time.now, emit: view.emit })).kind).toBe("approved");

    cut = true;
    const silent = clock();
    const other = screen();
    const mute: PairingCall = (path, init) => (path.endsWith("/claim") ? Promise.reject(new Error("coupé")) : server.call(path, init));
    expect(await runServerCode({ deviceName: "TV", drawSecret, call: mute, pause: silent.pause, now: silent.now, emit: other.emit })).toEqual({ kind: "stopped" });
    expect(other.shown.at(-1)?.phase).toBe("expired");
  });

  it("sans secret à tirer, ou refusée par le serveur : le jumelage, sans rien afficher", async () => {
    const time = clock();
    const view = screen();
    const base = { deviceName: "TV", pause: time.pause, now: time.now, emit: view.emit };
    expect(await runServerCode({ ...base, drawSecret: () => null, call: fakeServer(time.now).call })).toEqual({ kind: "unsupported" });
    expect(await runServerCode({ ...base, drawSecret, call: answering({ status: 403, body: { error: "disabled" } }) })).toEqual({ kind: "unsupported" });
    expect(view.shown).toEqual([]);
    expect(await runServerCode({ ...base, drawSecret, call: answering({ status: null, failure: "network" }) })).toEqual({ kind: "stopped" });
    expect(view.shown.at(-1)?.phase).toBe("failed");
  });
});

describe("par le relais", () => {
  const relayWith = (replies: PairingReply[]) => {
    const seen: { path: string; body: Record<string, unknown> }[] = [];
    const call: PairingCall = async (path, init) => {
      seen.push({ path, body: JSON.parse(init.body ?? "{}") as Record<string, unknown> });
      return replies.length > 1 ? (replies.shift() as PairingReply) : replies[0];
    };
    return { call, seen };
  };
  const created: PairingReply = { status: 200, body: { code: RELAY_CODE, expiresIn: 300 } };

  it("un relais sans version 2 : rien, la TV garde son code de jumelage", async () => {
    const device = { deviceName: "TV", claim: drawSecret(), poll: drawSecret() };
    for (const reply of [{ status: 404, body: { error: "Not found." } }, { status: null, failure: "network" } as const, { status: 200, body: { code: "K7M4" } }]) {
      expect(await startRelayRequest(device, answering(reply))).toBeNull();
    }
  });

  it("le relais ne reçoit que des empreintes et sa clé ; la session se retire chez le serveur annoncé", async () => {
    const time = clock();
    const server = fakeServer(time.now);
    const [claim, poll] = [drawSecret(), drawSecret()];
    const relay = relayWith([created, { status: 200, body: { status: "pending" } }, { status: 200, body: { status: "answered", serverId: "maison", addresses: ["ftp://non", "https://autre.exemple", "https://tv.exemple/"] } }]);
    const request = await startRelayRequest({ deviceName: "Apple TV", claim, poll }, relay.call);
    if (!request) throw new Error("relais muet");
    expect(request.link).toBe(`tentacle://quick-connect#v=1&c=${RELAY_CODE}`);
    // Le serveur de qui autorise a déjà la demande, avec l'empreinte que le relais lui a donnée.
    await server.call("/api/quick-connect/initiate", { method: "POST", headers: {}, body: JSON.stringify({ verifier: claim.verifier }) });
    server.approve();
    const outcome = await followRelayRequest({
      request, claim, poll, deadlineMs: 300_000, relay: relay.call, pause: time.pause, now: time.now,
      serverIdAt: async (address) => (address === "https://tv.exemple" ? "maison" : "un-autre"),
      callTo: (address) => { expect(address).toBe("https://tv.exemple"); return server.call; },
    });
    expect(outcome).toMatchObject({ kind: "approved", serverUrl: "https://tv.exemple" });
    expect(JSON.stringify(relay.seen)).not.toContain(claim.secret);
    expect(relay.seen[0].body).toEqual({ kind: "tv", deviceName: "Apple TV", verifier: claim.verifier, pollVerifier: poll.verifier });
  });

  it("code oublié du relais, adresse que personne ne reconnaît, écran parti", async () => {
    const follow = (replies: PairingReply[], time = clock()) => followRelayRequest({
      request: { code: RELAY_CODE, expiresInS: 300, link: "" }, claim: drawSecret(), poll: drawSecret(), deadlineMs: 300_000,
      relay: relayWith(replies).call, serverIdAt: async () => null, callTo: () => answering({ status: 200, body: {} }), pause: time.pause, now: time.now,
    });
    expect(await follow([{ status: 404, body: {} }])).toEqual({ kind: "expired" });
    expect(await follow([{ status: 200, body: { status: "answered", serverId: "maison", addresses: ["https://a.exemple"] } }])).toEqual({ kind: "failed" });
    expect(await follow([{ status: 200, body: { status: "pending" } }])).toEqual({ kind: "expired" });
    const gone = clock();
    gone.stop();
    expect(await follow([{ status: 200, body: { status: "pending" } }], gone)).toEqual({ kind: "dropped" });
  });
});
