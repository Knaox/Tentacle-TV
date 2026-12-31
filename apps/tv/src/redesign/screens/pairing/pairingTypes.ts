import type { PasswordPairingError } from "@tentacle-tv/tv-core";

/**
 * Le contrat du jumelage : une étape à la fois, chacune avec son état. Les
 * libellés fixes sont traduits par la vue ; l'intégration fournit l'étape, le
 * code, l'erreur du serveur (sa CLÉ `auth:*`) ou de la connexion (le verdict
 * de `pairWithPassword`).
 */

export type PairingLanguage = "fr" | "en";

/** L'état d'un code affiché (relais ou serveur). */
export type CodeState =
  | { status: "loading" }
  | { status: "error" }
  | {
      status: "active";
      code: string;
      /** Le lien que le QR code encode : il ouvre l'app du téléphone sur la page qui autorise cette TV. */
      qrLink: string;
      /** La demande précédente a été refusée sur le téléphone : voici un nouveau code. */
      refused?: boolean;
    }
  | { status: "expired"; code: string };

/** D'où vient le code : le relais, par Internet, tant que le serveur n'est pas connu ; sinon le serveur, et s'il est sur ce réseau. */
export type CodeOrigin = { kind: "relay" } | { kind: "near" | "away"; name: string };

/** Les erreurs de `verifyServer` (`errorKey`), plus le repli d'une exception. */
export type ServerErrorKey =
  | "invalidUrl"
  | "connectionTimeout"
  | "apiNotFound"
  | "serverHttpError"
  | "cannotReachServer"
  | "serverNotFoundRetry";

/** Une phrase déjà choisie : celle que le moteur donne pour un Jellyfin en direct. */
export interface SaidError {
  message: string;
}

export type ServerError = { key: ServerErrorKey; params?: Record<string, string> } | SaidError;

/** Le refus d'une connexion par identifiants (`tv-core`), et son statut HTTP. */
export type LoginError = { key: PasswordPairingError; status?: number } | SaidError;

/**
 * Le code Quick Connect d'un Jellyfin en direct : demandé, affiché (`renewed` : le précédent a expiré), coupé sur ce
 * serveur, ou indisponible pour l'instant (redemandé de lui-même).
 */
export type JellyfinCode =
  | { status: "loading" }
  | { status: "active"; code: string; renewed: boolean }
  | { status: "disabled" }
  | { status: "unavailable" };

/** Un serveur Tentacle, ou un Jellyfin en direct — quand l'intégration propose les deux. */
export type ServerKind = "tentacle" | "jellyfin";

export interface ServerKinds {
  value: ServerKind;
  onChange?: (kind: ServerKind) => void;
}

export type PairingStep =
  | { kind: "relayCode" | "serverCode"; code: CodeState; origin: CodeOrigin }
  | { kind: "manualServer"; url: string; checking: boolean; error: ServerError | null }
  | {
      kind: "manualLogin";
      serverUrl: string;
      username: string;
      /** Le mot de passe en cours de saisie — vidé à l'envoi par l'intégration. */
      password: string;
      signingIn: boolean;
      error: LoginError | null;
      /** Un Jellyfin en direct (absent : un serveur Tentacle) : son code Quick Connect. */
      jellyfin?: JellyfinCode;
    }
  /** `title` : « Bonsoir Nora », selon l'heure. */
  | { kind: "success"; title: string; userName: string; avatarUri?: string };

export interface PairingViewProps {
  step: PairingStep;
  /** La langue de l'interface (`uiLanguage(i18n.language)`). */
  language: PairingLanguage;
  /** Le choix du serveur, sur l'étape du serveur saisi ; absent : un serveur Tentacle, sans choix. */
  serverKinds?: ServerKinds;
  onChangeLanguage?: (language: PairingLanguage) => void;
  /** « Nouveau code », quel que soit l'état de celui d'avant. */
  onNewCode?: () => void;
  /** Un code, celui du relais ou du serveur → le serveur saisi à la main. */
  onManualSetup?: () => void;
  onChangeUrl?: (url: string) => void;
  onSubmitUrl?: () => void;
  onChangeUsername?: (username: string) => void;
  onChangePassword?: (password: string) => void;
  /** Identifiants → connexion. */
  onSubmitLogin?: () => void;
  /** Identifiants → le QR code du serveur. */
  onUseCode?: () => void;
  /** « Continuer », sur « Bonsoir … ». */
  onContinue?: () => void;
}
