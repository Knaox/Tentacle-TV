/**
 * Banc de l'INVITATION (« le téléphone scanne l'ordinateur ») contre un VRAI serveur et un VRAI Jellyfin —
 * jamais lancé par `pnpm test`.
 *
 *   BENCH_SERVER_URL=http://127.0.0.1:6142 BANC_JF_USER=… BANC_JF_PASSWORD=… [BENCH_OLD_SERVER_URL=…] \
 *     pnpm exec tsx test/quick-connect-bench/invite.ts
 *
 * Il joue l'ordinateur ET les téléphones. N'affiche ni code, ni témoin, ni secret, ni jeton. Compte JETABLE.
 */
import crypto from "node:crypto";
import { joinProof } from "../../src/quickConnect/inviteProof";
import { verifierOf } from "../../src/quickConnect/requestStore";
import { generateDeviceKeyPair, openSealed } from "../../src/quickConnect/sealing";

const SERVER = (process.env.BENCH_SERVER_URL ?? "").replace(/\/$/, "");
const OLD = (process.env.BENCH_OLD_SERVER_URL ?? "").replace(/\/$/, "");
const USER = process.env.BANC_JF_USER ?? "";
const PASSWORD = process.env.BANC_JF_PASSWORD ?? "";
if (!SERVER || !USER || !PASSWORD) throw new Error("BENCH_SERVER_URL, BANC_JF_USER et BANC_JF_PASSWORD attendus");

let failures = 0;
function check(label: string, ok: boolean, detail = ""): void {
  if (!ok) failures += 1;
  console.log(`${ok ? "ok  " : "ÉCHEC"} ${label}${detail ? ` — ${detail}` : ""}`);
}

async function call(method: string, path: string, body?: unknown, token?: string, base = SERVER): Promise<{ status: number; json: any }> {
  const res = await fetch(`${base}${path}`, {
    method,
    headers: { ...(body === undefined ? {} : { "Content-Type": "application/json" }), ...(token ? { Authorization: `Bearer ${token}` } : {}) },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  return { status: res.status, json: await res.json().catch(() => null) };
}
const qc = (path: string, body: unknown, token?: string, base = SERVER) => call("POST", `/api/quick-connect${path}`, body, token, base);

interface Phone { secret: string; keys: { publicKey: string; privateKey: Buffer }; body: Record<string, string> }
function phone(name: string): Phone {
  const secret = crypto.randomBytes(32).toString("base64url");
  const keys = generateDeviceKeyPair();
  return { secret, keys, body: { kind: "mobile", deviceName: name, client: "Tentacle TV - Mobile", deviceId: `banc-${crypto.randomBytes(4).toString("hex")}`, version: "0.0.1", verifier: verifierOf(secret), key: keys.publicKey } };
}
const aimed = (invite: any, from: Phone) => ({ ...from.body, code: invite.code, proof: joinProof(invite.pass, { code: invite.code, verifier: from.body.verifier, key: from.body.key }) });

async function main(): Promise<void> {
  const login = await call("POST", "/api/auth/login", { username: USER, password: PASSWORD, deviceId: "banc-invitation-ordinateur", device: "Ordinateur du banc", client: "Banc invitation" });
  const mac: string = login.json?.AccessToken ?? "";
  check("l'ordinateur est connecté", login.status === 200 && mac.length > 0);
  check("inviter sans session : refusé", (await qc("/invite", {})).status === 401);

  // ── Le bon chemin ─────────────────────────────────────────────────────────
  const invite = (await qc("/invite", {}, mac)).json;
  check("invitation : six chiffres, un témoin, une adresse", /^[0-9]{6}$/.test(invite?.code ?? "") && invite?.pass?.length === 22, `${invite?.addresses?.length} adresse(s), ${invite?.expiresIn} s`);
  const mine = phone("iPhone du banc");
  const swapped = await qc("/join", { ...aimed(invite, mine), key: generateDeviceKeyPair().publicKey });
  check("clé remplacée en chemin : refusée, le code reste bon", swapped.status === 409 && swapped.json?.error === "key_mismatch");
  const other = phone("Téléphone d'un voisin");
  const race = await Promise.all([qc("/join", aimed(invite, mine)), qc("/join", { ...other.body, code: invite.code })]);
  check("deux téléphones au même instant : un seul passe", race.map((r) => r.status).sort().join() === "200,409", race.map((r) => r.json?.error ?? "pris").join(" / "));
  const taker = race[0].status === 200 ? mine : other;
  check("code lu, pas encore confirmé : rien n'est remis", (await qc("/claim", { secret: taker.secret })).json?.status === "pending");
  const told = (await qc("/invite/status", { inviteId: invite.inviteId }, mac)).json;
  check("l'ordinateur apprend qui demande", told?.status === "asked" && told.request?.grants === "account", `${told?.request?.deviceName}, ${told?.request?.origin}, clé vérifiée : ${told?.request?.keyVerified}`);
  const approved = await qc("/approve", { requestId: told?.request?.requestId }, mac);
  check("confirmé sur l'ordinateur", approved.status === 200, JSON.stringify(approved.json?.error ?? ""));
  const claimed = await qc("/claim", { secret: taker.secret });
  const opened = claimed.json?.sealed ? openSealed(taker.keys.privateKey, claimed.json.sealed) : null;
  const token: string = opened ? JSON.parse(opened.toString("utf8")).AccessToken : "";
  check("la session est scellée pour CE téléphone, et neuve", !claimed.json?.delivered && token.length > 0 && token !== mac);
  check("rejeu du secret : rien", (await qc("/claim", { secret: taker.secret })).json?.status === "expired");
  check("rejeu du code : déjà servi", (await qc("/join", { ...phone("Rejeu").body, code: invite.code })).json?.error === "already_used");
  const abilities = await call("GET", "/api/account/abilities", undefined, token);
  check("la session remise est PERSONNELLE", abilities.json?.session === "personal");
  const sessions = await call("GET", "/api/quick-connect/sessions", undefined, mac);
  const row = (sessions.json ?? []).find((session: any) => session.deviceName === taker.body.deviceName);
  check("elle est au registre, sous le nom du téléphone", Boolean(row), row?.kind);
  check("déconnectée depuis l'ordinateur (ménage)", (await call("DELETE", `/api/quick-connect/sessions/${row?.id}`, undefined, mac)).status === 200);
  check("elle ne vaut plus rien, tout de suite", (await call("GET", "/api/account/abilities", undefined, token)).status === 401);

  // ── « Ce n'est pas moi », puis l'écran quitté ───────────────────────────────
  const second = (await qc("/invite", {}, mac)).json;
  const stranger = phone("Téléphone inconnu");
  await qc("/join", { ...stranger.body, code: second.code });
  const asked = (await qc("/invite/status", { inviteId: second.inviteId }, mac)).json;
  check("code tapé, sans QR code : la clé n'est pas dite vérifiée", asked?.request?.keyVerified === false);
  await qc("/deny", { requestId: asked?.request?.requestId }, mac);
  check("refusé depuis l'ordinateur : le téléphone l'apprend", (await qc("/claim", { secret: stranger.secret })).json?.status === "denied");
  const third = (await qc("/invite", {}, mac)).json;
  await qc("/invite/cancel", { inviteId: third.inviteId }, mac);
  check("écran quitté : le code ne vaut plus rien", (await qc("/join", { ...phone("Trop tard").body, code: third.code })).json?.error === "unknown_code");

  // ── Un serveur d'avant : rien ───────────────────────────────────────────────
  if (OLD) {
    const config = await call("GET", "/api/config", undefined, undefined, OLD);
    const missing = await qc("/join", { ...phone("Téléphone").body, code: "482913" }, undefined, OLD);
    check("serveur sans la capacité : ni déclarée, ni route", !config.json?.capabilities?.includes("account.quickConnectInvite") && missing.status === 404 && missing.json?.error === "not_available", config.json?.version);
  }

  await call("POST", "/api/auth/logout", undefined, mac);
  console.log(failures === 0 ? "\nTOUT PASSE" : `\n${failures} ÉCHEC(S)`);
  process.exitCode = failures === 0 ? 0 : 1;
}

void main();
