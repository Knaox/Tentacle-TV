import type { PlaybackSettings } from "../../playback/playbackSettings";
import type { WebSocket } from "@fastify/websocket";
import type { SegmentType } from "../../playback/segmentTypes";
import type { WtChatMessageDto, WtPauseReason, WtRateBucket, WtWaitCause } from "./protocol";
import type { MemberDevice } from "./memberDevices";
import type { ReadyGate } from "./syncReadyGate";

/**
 * Watch Together — les formes de l'état en mémoire (salles, membres,
 * invitations). Rien que des types : le registre (`roomRegistry.ts`) tient les
 * maps, `roomStore.ts` les mutations de composition, `roomInvites.ts` les
 * invitations, `sync.ts` la lecture.
 */

export interface RoomMember {
  userId: string;
  username: string;
  hasAvatar: boolean;
  /** Le repère de sa photo à l'entrée dans la salle (`WtMemberDto.avatarTag`) ; absent ou `null` : aucun. */
  avatarTag?: string | null;
  inPlayback: boolean;
  buffering: boolean;
  playbackError: boolean;
  joinedAt: number;
  /** Timer de grâce armé quand le membre passe hors ligne (F5, coupure). */
  graceTimer: ReturnType<typeof setTimeout> | null;
  /** Version annoncée par son lecteur (`wt:presence`) — 1 = client d'avant. */
  protocolVersion: number;
  /** Dernier aller-retour déclaré (ms), null tant qu'il ne l'a pas dit. */
  rttMs: number | null;
  /** Écart au dernier `wt:tick` (ms, > 0 = en avance), null sans balise. */
  driftMs: number | null;
  /** Le socket dont le lecteur est en séance (`wt:presence inPlayback`) : sa
   *  fermeture libère l'attente — un compte peut garder un autre socket ouvert
   *  (second onglet) alors que son lecteur est mort. */
  playbackSocket: WebSocket | null;
  /** Les appareils LIÉS à la salle (hash de leur jeton) — 1.31.1, adhésion par
   *  appareil (`memberDevices.ts`). Vide : comportement d'avant, tout le compte. */
  devices: Map<string, MemberDevice>;
}

/**
 * Une barrière : la salle attend que des lecteurs soient posés (sur une cible
 * de seek, après un rechargement…) avant de repartir — ou de rester en pause,
 * si c'est l'utilisateur qui l'avait mise en pause (`resumeOnRelease`).
 */
export interface Barrier {
  /** Identifiant monotone (Room.barrierId) : un « prêt » d'une barrière
   *  précédente ne libère jamais celle-ci. */
  id: number;
  targetTicks: number;
  cause: WtWaitCause;
  openedAt: number;
  resumeOnRelease: boolean;
  /** Délai de lâcher des retardataires (seek, saut, reprise) ; null pour un
   *  chargement (délai du sweep anti-gel). */
  timer: ReturnType<typeof setTimeout> | null;
}

/**
 * L'arrivée d'un appareil sur le titre de la salle (`arrival.ts`) : du clic
 * « Rejoindre » ou de l'ouverture de son lecteur jusqu'à son premier « prêt ».
 */
export interface Arrival {
  userId: string;
  /** L'appareil qui arrive (hash de son jeton) ; null : tout le compte
   *  (membre sans appareil lié, comportement d'avant). */
  deviceKey: string | null;
  since: number;
  /** Venue d'un clic (invitation, « Rejoindre ici ») : la salle s'est gelée
   *  pour elle tout de suite. Sinon, un lecteur ouvert : rien n'est dit tant
   *  qu'il ne fait pas attendre la salle. */
  explicit: boolean;
  /** Son lecteur s'est ouvert (`wt:presence inPlayback`) : il charge. */
  declared: boolean;
  /** Borne d'un clic sans lecteur ouvert (WT_ARRIVAL_TIMEOUT_MS). */
  timer: ReturnType<typeof setTimeout> | null;
}

/** Saut de passage armé par le serveur (voir `WtPendingSkipDto`). */
export interface PendingSkip {
  segmentType: SegmentType;
  segmentStartTicks: number;
  toTicks: number;
  skipAtPositionTicks: number;
  byUserId: string | null;
  /** Épisode ou film (le réglage du générique en dépend) — gardé pour rejouer la
   *  proposition à l'arrivée d'un membre (`holdPendingSkip`), jamais diffusé. */
  isEpisode: boolean;
}

export interface Room {
  groupId: string;
  epoch: number;
  hostUserId: string;
  /**
   * Les réglages de lecture de l'hôte, tels que la base les portait au dernier
   * rafraîchissement (`hostSettings.ts`). `null` = pas encore lus, ou base en
   * panne : chacun garde alors les siens.
   */
  hostSettings: PlaybackSettings | null;
  /** Média « contexte » (fiche média au moment du create) — affichage/invites. */
  contextItemId: string | null;
  /** Le titre qui attend dans la salle, pas encore lancé (`program.ts`) ; null : rien n'attend. */
  program: string | null;
  /** Monte à chaque choix : un verdict de droits en retard ne parle pas pour un titre d'avant. */
  programSerial: number;
  /** Média en cours de lecture synchronisée (null = rien lancé). */
  itemId: string | null;
  paused: boolean;
  positionTicks: number;
  stateAtServerTime: number;
  pauseReason: WtPauseReason;
  /** Membres dont on attend la fin de mise en mémoire tampon (group-wait). */
  waitingFor: Set<string>;
  /** Horodatage d'entrée dans waitingFor (miroir) — timeout anti-gel infini. */
  waitingSince: Map<string, number>;
  /** Compteur monotone des barrières ouvertes. */
  barrierId: number;
  /** La barrière en cours, null quand personne n'est attendu. */
  barrier: Barrier | null;
  /** Pourquoi la salle attend, null quand elle n'attend pas. */
  waitCause: WtWaitCause | null;
  /** Saut de passage armé, null sans décompte en cours. */
  pendingSkip: PendingSkip | null;
  /** Passages réglés pour ce média (sautés, refusés, dépassés) : clé
   *  `item:type:début` → début (ticks), pour lever l'entrée au rembobinage. */
  skipHistory: Map<string, number>;
  /** Minuteur du saut armé (réarmé de lui-même tant que la salle est en pause). */
  skipTimer: ReturnType<typeof setTimeout> | null;
  /** Le jeton du seek qui a posé la position (`appareil:numéro`), null dès
   *  qu'un autre geste la déplace — cf. `watchTogetherSeekToken.ts`. */
  seekToken: string | null;
  /** « Tous prêts » pour le titre en cours (`syncReadyGate.ts`), null sans titre. */
  readyGate: ReadyGate | null;
  /** Les arrivées en cours, par membre (`arrival.ts`). */
  arrivals: Map<string, Arrival>;
  /** Dernière diffusion due aux balises (`wt:tick`) — au plus une par 5 s. */
  lastTickBroadcastAt: number;
  members: Map<string, RoomMember>;
  /** Anti-spam seek : dernier seek accepté par membre. */
  lastSeekAt: Map<string, number>;
  /** Fil de chat (ring buffer WT_CHAT_HISTORY_SIZE) — survit aux départs,
   *  détruit avec la room. Voir chat.ts. */
  chat: WtChatMessageDto[];
  /** Compteur monotone d'ids de messages (`groupId:seq`). */
  chatSeq: number;
  /** Débit du chat : un seau à jetons par membre et par sorte (`membre:sorte`),
   *  cf. `watchTogetherChat.ts`. */
  chatRate: Map<string, WtRateBucket>;
  /** « Est en train d'écrire » : l'extinction programmée de chaque membre qui tape. */
  typing: Map<string, ReturnType<typeof setTimeout>>;
  createdAt: number;
}

export interface Invite {
  inviteId: string;
  groupId: string;
  fromUserId: string;
  fromUsername: string;
  toUserId: string;
  /** Snapshot du média du groupe au moment de l'invitation (contexte UI). */
  itemId: string | null;
  itemName: string | null;
  createdAt: number;
}

export interface UserBasic {
  userId: string;
  username: string;
  hasAvatar: boolean;
  /** Le repère de sa photo ; absent : aucun (un appelant d'avant). */
  avatarTag?: string | null;
}

export interface RemovalResult {
  room: Room;
  removed: RoomMember;
  /** Nouvel hôte élu (plus ancien joinedAt) si l'hôte est parti, sinon null. */
  newHostId: string | null;
  /** Le groupe est vide et a été détruit. */
  dissolved: boolean;
}
