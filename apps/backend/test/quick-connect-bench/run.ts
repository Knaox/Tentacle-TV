/**
 * Banc de la connexion rapide contre un VRAI serveur et un VRAI Jellyfin — jamais lancé par `pnpm test`.
 *
 *   . ~/.cache/tentacle-test/refonte/banc/env.sh Knaoxtest
 *   BENCH_SERVER_URL=http://127.0.0.1:13041 pnpm exec tsx test/quick-connect-bench/run.ts
 *
 * Il joue le nouvel appareil ET celui qui valide : un ordinateur (session de compte, scellée, révoquée),
 * une TV (session d'appareil, déjumelée à la fin), et les refus. N'affiche ni code, ni secret, ni jeton.
 * Compte et mot de passe : `BANC_JF_USER`, `BANC_JF_PASSWORD` (un compte JETABLE).
 */
import crypto from "node:crypto";
import { generateDeviceKeyPair, openSealed } from "../../src/quickConnect/sealing";
import { verifierOf } from "../../src/quickConnect/requestStore";

const SERVER = (process.env.BENCH_SERVER_URL ?? "").replace(/\/$/, "");
const USER = process.env.BANC_JF_USER ?? "";
const PASSWORD = process.env.BANC_JF_PASSWORD ?? "";
if (!SERVER || !USER || !PASSWORD) throw new Error("BENCH_SERVER_URL, BANC_JF_USER et BANC_JF_PASSWORD attendus");

let failures = 0;
function check(label: string, ok: boolean, detail = ""): void {
  if (!ok) failures += 1;
  console.log(`${ok ? "ok  " : "ÉCHEC"} ${label}${detail ? ` — ${detail}` : ""}`);
}

async function call(method: string, path: string, body?: unknown, token?: string): Promise<{ status: number; json: any }> {
  const res = await fetch(`${SERVER}${path}`, {
    method,
    headers: { ...(body === undefined ? {} : { "Content-Type": "application/json" }), ...(token ? { Authorization: `Bearer ${token}` } : {}) },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  return { status: res.status, json: await res.json().catch(() => null) };
}
const qc = (path: string, body: unknown, token?: string) => call("POST", `/api/quick-connect${path}`, body, token);
const newSecret = () => crypto.randomBytes(32).toString("base64url");

async function main(): Promise<void> {
  const login = await call("POST", "/api/auth/login", { username: USER, password: PASSWORD, deviceId: "banc-rapide-approbateur", device: "Banc", client: "Banc connexion rapide" });
  const approver: string = login.json?.AccessToken ?? "";
  check("celui qui valide est connecté (mot de passe)", login.status === 200 && approver.length > 0);

  const config = await call("GET", "/api/config");
  check("le serveur déclare la capacité et son identité", config.json?.capabilities?.includes("account.quickConnect") && typeof config.json?.serverId === "string", JSON.stringify(config.json?.features?.quickConnect));

  // ── Un ordinateur : session de COMPTE, scellée pour sa clé ───────────────────
  {
    const secret = newSecret();
    const device = generateDeviceKeyPair();
    const started = await qc("/initiate", { kind: "desktop", deviceName: "Banc — ordinateur", client: "Tentacle TV - Banc", deviceId: "banc-rapide-ordinateur", version: "0.0.1", verifier: verifierOf(secret), key: device.publicKey });
    check("demande : six chiffres", started.status === 200 && /^[0-9]{6}$/.test(started.json?.code ?? ""), `expire dans ${started.json?.expiresIn} s`);
    check("relevé avant validation : en attente", (await qc("/claim", { secret })).json?.status === "pending");
    check("un autre secret ne relève rien", (await qc("/claim", { secret: newSecret() })).json?.status === "expired");
    check("sans session : aucune recherche", (await qc("/lookup", { code: started.json.code })).status === 401);
    const wrongKey = await qc("/lookup", { code: started.json.code, key: generateDeviceKeyPair().publicKey }, approver);
    check("clé lue différente de celle de la demande : refus", wrongKey.status === 409 && wrongKey.json?.error === "key_mismatch");
    const found = await qc("/lookup", { code: started.json.code, key: device.publicKey }, approver);
    check("recherche : l'appareil, ce qu'il reçoit, d'où il vient", found.status === 200 && found.json?.grants === "account" && found.json?.keyVerified === true, `${found.json?.deviceName}, ${found.json?.origin}, ${found.json?.via}`);
    const approved = await qc("/approve", { requestId: found.json?.requestId }, approver);
    check("validation", approved.status === 200 && approved.json?.approved === true, JSON.stringify(approved.json?.error ?? ""));
    check("une 2e validation est refusée", (await qc("/approve", { requestId: found.json?.requestId }, approver)).status === 409);

    const claimed = await qc("/claim", { secret });
    const opened = claimed.json?.sealed ? openSealed(device.privateKey, claimed.json.sealed) : null;
    const delivered = opened ? JSON.parse(opened.toString("utf8")) : null;
    const token: string = delivered?.AccessToken ?? "";
    check("retrait : un pli scellé, rien en clair", claimed.json?.status === "approved" && !claimed.json?.delivered && delivered?.session === "account");
    check("le jeton est NEUF (pas celui de qui valide)", token.length > 0 && token !== approver);
    check("le pli dit l'adresse par laquelle la demande est arrivée", delivered?.server?.reachedAt === new URL(SERVER).origin, `${delivered?.server?.addresses?.length} adresse(s)`);
    check("retrait une 2e fois : rien", (await qc("/claim", { secret })).json?.status === "expired");

    const abilities = await call("GET", "/api/account/abilities", undefined, token);
    check("la session remise est PERSONNELLE", abilities.status === 200 && abilities.json?.session === "personal", `gérer son compte : ${abilities.json?.manageAccount}`);
    const sessions = await call("GET", "/api/quick-connect/sessions", undefined, approver);
    const mine = (sessions.json ?? []).find((row: any) => row.deviceName === "Banc — ordinateur");
    check("elle est au registre du compte", sessions.status === 200 && Boolean(mine), `${(sessions.json ?? []).length} session(s)`);
    const revoked = mine ? await call("DELETE", `/api/quick-connect/sessions/${mine.id}`, undefined, approver) : { status: 0 };
    check("révocation", revoked.status === 200);
    check("révoquée : la session ne vaut plus rien, tout de suite", (await call("GET", "/api/account/abilities", undefined, token)).status === 401);
  }

  // ── Une TV : session d'APPAREIL, comme au jumelage ───────────────────────────
  {
    const secret = newSecret();
    const started = await qc("/initiate", { kind: "tv", deviceName: "Banc — TV", verifier: verifierOf(secret) });
    const found = await qc("/lookup", { code: started.json?.code }, approver);
    check("TV : ce qu'elle reçoit est une session d'appareil", found.json?.grants === "device");
    await qc("/approve", { requestId: found.json?.requestId }, approver);
    const claimed = await qc("/claim", { secret });
    const token: string = claimed.json?.delivered?.token ?? "";
    check("TV : jeton d'appareil remis", claimed.json?.delivered?.session === "device" && token.length > 0);
    const devices = await call("GET", "/api/pair/my-devices", undefined, approver);
    check("TV : dans les appareils jumelés du compte", (devices.json ?? []).some((row: any) => row.name === "Banc — TV"));
    const pending = await qc("/initiate", { kind: "tv", deviceName: "Banc — TV 2", verifier: verifierOf(newSecret()) });
    const refused = await qc("/lookup", { code: pending.json?.code }, token);
    check("une TV ne valide rien", refused.status === 403 && refused.json?.error === "personal_session_required");
    check("TV : déjumelée (ménage)", (await call("POST", "/api/pair/self/revoke", undefined, token)).status === 200);
  }

  // ── Par le relais (v2) : il ne voit passer que des adresses ──────────────────
  const RELAY = (process.env.BENCH_RELAY_URL ?? "").replace(/\/$/, "");
  if (RELAY) {
    const relay = async (path: string, body: unknown) => {
      const res = await fetch(`${RELAY}${path}`, { method: "POST", headers: { "Content-Type": "application/json" }, body: JSON.stringify(body) });
      return { status: res.status, json: (await res.json().catch(() => null)) as any };
    };
    const secret = newSecret();
    const pollKey = newSecret();
    const created = await relay("/v2/requests", { verifier: verifierOf(secret), pollVerifier: verifierOf(pollKey), kind: "tv", deviceName: "Banc — TV à distance" });
    const code: string = created.json?.code ?? "";
    check("relais : huit caractères", created.status === 200 && code.length === 8);
    const typo = (code[0] === "A" ? "B" : "A") + code.slice(1);
    check("relais : une faute de frappe est refusée par le serveur", (await qc("/lookup", { code: typo }, approver)).status === 404);
    const found = await qc("/lookup", { code: `${code.slice(0, 4)}-${code.slice(4)}` }, approver);
    check("relais : la demande est retrouvée", found.status === 200 && found.json?.via === "relay", `${found.json?.deviceName}, ${found.json?.origin}`);
    const approved = await qc("/approve", { requestId: found.json?.requestId }, approver);
    check("relais : validation", approved.status === 200, JSON.stringify(approved.json?.error ?? ""));
    const answered = await relay("/v2/requests/poll", { code, pollKey });
    const addresses: string[] = answered.json?.addresses ?? [];
    check("relais : l'appareil relève des adresses, et rien d'autre", answered.json?.status === "answered" && addresses.length > 0 && addresses.every((address) => /^https?:\/\//.test(address)) && Object.keys(answered.json).sort().join() === "addresses,serverId,status", `${addresses.length} adresse(s)`);
    check("relais : le serveur annoncé est bien celui-ci", answered.json?.serverId === config.json?.serverId);
    const claimed = await qc("/claim", { secret });
    const token: string = claimed.json?.delivered?.token ?? "";
    check("relais : la session se retire CHEZ LE SERVEUR", claimed.json?.delivered?.session === "device" && token.length > 0);
    check("relais : TV déjumelée (ménage)", (await call("POST", "/api/pair/self/revoke", undefined, token)).status === 200);
  }

  await call("POST", "/api/auth/logout", undefined, approver);
  console.log(failures === 0 ? "\nTOUT PASSE" : `\n${failures} ÉCHEC(S)`);
  process.exitCode = failures === 0 ? 0 : 1;
}

void main();
