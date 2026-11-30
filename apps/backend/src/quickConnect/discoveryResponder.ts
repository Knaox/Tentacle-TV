import { createSocket, type RemoteInfo, type Socket } from "dgram";
import { isPrivateIp } from "../services/networkUtils";
import { BACKEND_VERSION } from "../services/version";
import { readRemoteAccessSettings } from "../remoteAccess/remoteAccessSettings";
import { quickConnectFeatures, serverIdentity } from "./quickConnectSettings";

/**
 * LA DÉTECTION SUR LE RÉSEAU LOCAL — le pendant, pour un serveur Tentacle, de
 * la découverte de Jellyfin (UDP 7359) : à « who is TentacleServer? », reçu sur
 * le port UDP 7360, le serveur répond par un petit JSON. Un appareil trouve
 * ainsi son serveur sans relais ni adresse à taper.
 *
 * Mesuré (24/11, Docker 29.2.1, `vague4f/rapide/CONCEPTION.md` § 5) : derrière
 * un pont Docker — les deux piles officielles —, une question DIFFUSÉE arrive
 * ici mais la réponse ne ressort pas ; une question envoyée DIRECTEMENT à la
 * machine passe (le port doit être publié : `7360:7360/udp`). Les appareils
 * font donc les deux. Et l'adresse qu'un conteneur croit avoir ne vaut rien
 * dehors : la réponse ne dit que le PORT publié ; l'appareil le joint à
 * l'adresse d'où la réponse lui vient, puis VÉRIFIE par `GET /api/config`.
 *
 * Défensif : ne répond qu'à une adresse PRIVÉE, 20 réponses par seconde au
 * plus (5 par adresse) — il ne sert pas à inonder un tiers — et ne lit que la
 * question, jamais plus de 512 octets. Rien n'est journalisé par question.
 * `TENTACLE_DISCOVERY=off` le coupe.
 */

export const DISCOVERY_PORT = 7360;
export const DISCOVERY_QUESTION = "who is TentacleServer?";
const MAX_QUESTION_BYTES = 512;
const GLOBAL_PER_SECOND = 20;
const PER_ADDRESS_PER_SECOND = 5;

export interface DiscoveryReply {
  Id: string;
  Name: string;
  Version: string;
  /** Le port HTTP de Tentacle TEL QUE PUBLIÉ sur la machine (`TENTACLE_HOST_PORT`). */
  Port: number;
  /** L'adresse locale réglée par l'administration, quand il y en a une — une piste, jamais crue sans vérification. */
  Address?: string;
}

/** Le port de Tentacle sur la machine : celui que la pile publie, sinon celui où le serveur écoute. */
export function publishedHttpPort(env: NodeJS.ProcessEnv = process.env): number {
  for (const raw of [env.TENTACLE_HOST_PORT, env.PORT]) {
    const port = Number(raw);
    if (Number.isInteger(port) && port > 0 && port < 65_536) return port;
  }
  return 3001;
}

const isOff = (raw: string | undefined): boolean => ["off", "0", "false"].includes((raw ?? "").trim().toLowerCase());

/**
 * Le port UDP d'écoute ; `null` : la détection est coupée (`TENTACLE_DISCOVERY=off`). Dans une pile,
 * `TENTACLE_DISCOVERY_PORT` (fichier `.env`) ne choisit que le port PUBLIÉ sur la machine : le
 * conteneur, lui, écoute toujours le 7360.
 */
export function discoveryPort(env: NodeJS.ProcessEnv = process.env): number | null {
  if (isOff(env.TENTACLE_DISCOVERY) || isOff(env.TENTACLE_DISCOVERY_PORT)) return null;
  const raw = (env.TENTACLE_DISCOVERY_PORT ?? "").trim();
  const port = Number(raw);
  return Number.isInteger(port) && port > 0 && port < 65_536 ? port : DISCOVERY_PORT;
}

export function isDiscoveryQuestion(message: Buffer): boolean {
  return message.length <= MAX_QUESTION_BYTES && message.toString("utf8").toLowerCase().includes(DISCOVERY_QUESTION.toLowerCase());
}

/** Le plafond de débit : par seconde, en tout et par adresse. */
export class ReplyBudget {
  private second = 0;
  private total = 0;
  private readonly perAddress = new Map<string, number>();

  allow(address: string, now: number = Date.now()): boolean {
    const second = Math.floor(now / 1000);
    if (second !== this.second) {
      this.second = second;
      this.total = 0;
      this.perAddress.clear();
    }
    const mine = this.perAddress.get(address) ?? 0;
    if (this.total >= GLOBAL_PER_SECOND || mine >= PER_ADDRESS_PER_SECOND) return false;
    this.total += 1;
    this.perAddress.set(address, mine + 1);
    return true;
  }
}

async function buildReply(): Promise<DiscoveryReply> {
  const { serverId, serverName } = await serverIdentity();
  const address = readRemoteAccessSettings().localUrl ?? undefined;
  return { Id: serverId, Name: serverName, Version: BACKEND_VERSION, Port: publishedHttpPort(), ...(address ? { Address: address } : {}) };
}

export interface ResponderOptions {
  port?: number | null;
  createSocket?: () => Socket;
  reply?: () => Promise<DiscoveryReply>;
  enabled?: () => boolean;
}

/** Lance le répondeur ; `null` s'il est coupé. Un port déjà pris se dit une fois, sans rien arrêter. */
export function startDiscoveryResponder(options: ResponderOptions = {}): { stop(): void } | null {
  const port = options.port === undefined ? discoveryPort() : options.port;
  if (port === null) return null;
  const enabled = options.enabled ?? (() => quickConnectFeatures().enabled);
  const reply = options.reply ?? buildReply;
  const budget = new ReplyBudget();
  const socket = (options.createSocket ?? (() => createSocket({ type: "udp4", reuseAddr: true })))();

  socket.on("error", (error) => {
    console.warn(`[quick-connect] détection : port UDP ${port} indisponible — ${(error as NodeJS.ErrnoException).code ?? "erreur"} ; l'adresse se tapera à la main`);
    try {
      socket.close();
    } catch {
      /* déjà fermée */
    }
  });
  socket.on("message", (message: Buffer, remote: RemoteInfo) => {
    const from = remote.address.replace(/^::ffff:/, "");
    if (!isDiscoveryQuestion(message) || !isPrivateIp(from) || !enabled() || !budget.allow(from)) return;
    void reply()
      .then((answer) => socket.send(JSON.stringify(answer), remote.port, remote.address))
      .catch(() => undefined);
  });
  socket.bind(port, "0.0.0.0", () => console.log(`[quick-connect] détection : à l'écoute sur le port UDP ${port}`));
  // Le répondeur ne retient jamais l'arrêt du serveur.
  socket.unref();
  return {
    stop() {
      try {
        socket.close();
      } catch {
        /* déjà fermée */
      }
    },
  };
}
