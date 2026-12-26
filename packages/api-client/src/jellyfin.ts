import { APP_NAME, APP_VERSION } from "@tentacle-tv/shared";
import type { PlaybackInfoResponse } from "@tentacle-tv/shared";
import type { StorageAdapter, UuidGenerator } from "./storage";
import { DirectStreamingState } from "./jellyfin/types";
import { fetchPlaybackInfo, type PlaybackInfoOptions } from "./jellyfin/playbackInfo";
import {
  buildImageUrl,
  buildStreamUrl,
  buildSubtitleUrl,
  type ImageType,
  type ImageUrlOptions,
  type StreamUrlOptions,
} from "./jellyfin/urlBuilder";
import type { FetchWithRetryState } from "./jellyfin/fetchWithRetry";
import { routedFetch } from "./jellyfin/routedFetch";
import { directMediaUrl } from "./jellyfin/directRoute";
import { DirectStreamingControl } from "./jellyfin/directStreaming";

// Re-exports for backward-compatible public API.
export { JellyfinError } from "./jellyfin/types";
export type { DirectStreamingState } from "./jellyfin/types";

export class JellyfinClient {
  private baseUrl: string;
  private accessToken: string | null = null;
  private deviceId: string;
  /** Identité d'appareil adoptée depuis le token (cf. `getDeviceId`). */
  private deviceIdJellyfin: string | null;
  private storage: StorageAdapter;
  private deviceName: string;
  private clientName: string;
  private version: string;
  private authExpiredCallback?: () => void | Promise<void>;
  private direct = new DirectStreamingControl();
  private _isLoggingIn = false;
  // Seuil à 5 (et non 3) pour absorber les 401 transitoires (Jellyfin qui rotate
  // ses tokens, glitches DNS, redémarrage serveur de quelques secondes) sans
  // déclencher un logout intempestif sur les clients qui n'ont pas de retry
  // côté UI (TV notamment).
  private fetchState: FetchWithRetryState = {
    consecutive401Count: 0,
    authRefreshInProgress: false,
  };
  /** When true, send credentials: "include" (httpOnly cookies) instead of token headers. */
  useCredentials = false;
  /**
   * Langue de l'interface, envoyée en `Accept-Language` : Jellyfin 12 y rend
   * noms de pistes (« Japonais - AAC - Stéréo ») et libellés serveur. Sans
   * effet sur un Jellyfin plus ancien, qui l'ignore.
   */
  language: string | null = null;

  /** Suit la langue de l'interface (i18next) pour `Accept-Language`. */
  followLanguage(i18n: { language?: string; on(event: "languageChanged", cb: (lng: string) => void): unknown }): void {
    this.language = i18n.language ?? null;
    i18n.on("languageChanged", (lng) => { this.language = lng; });
  }

  constructor(
    baseUrl: string,
    storage: StorageAdapter,
    uuid: UuidGenerator,
    deviceName = "Web",
    clientName?: string,
    version?: string,
  ) {
    this.baseUrl = baseUrl.replace(/\/$/, "");
    this.storage = storage;
    this.deviceName = deviceName;
    this.clientName = clientName ?? APP_NAME;
    this.version = version ?? APP_VERSION;
    this.deviceId = this.getOrCreateDeviceId(uuid);
    this.deviceIdJellyfin = this.storage.getItem("tentacle_device_id_jf");
  }

  setOnAuthExpired(cb: () => void | Promise<void>) { this.authExpiredCallback = cb; }
  setAccessToken(token: string | null) { this.accessToken = token; }
  getAccessToken() { return this.accessToken; }
  getToken() { return this.accessToken; }
  setLoggingIn(v: boolean) { this._isLoggingIn = v; }
  setBaseUrl(url: string) { this.baseUrl = url.replace(/\/$/, ""); }

  /** Reset auth state after a successful token refresh. */
  resetAuthState() {
    this.fetchState.consecutive401Count = 0;
    this.fetchState.authRefreshInProgress = false;
  }

  getBaseUrl() { return this.baseUrl; }

  setDirectStreaming(config: DirectStreamingState | null) { this.direct.set(config); }
  getDirectStreaming() { return this.direct.get(); }

  /** Le direct est inatteignable depuis cette origine : coupé pour la session (cf. DirectStreamingControl.block). */
  signalDirectStreamingBlocked(reason: string) { this.direct.block(reason); }

  /**
   * Voie native pour la télémétrie de lecture, posée par l'hôte s'il en a une.
   *
   * Vide partout sauf sur la coquille Electron, où le `fetch` du moteur web est
   * refusé par le CORS depuis l'origine applicative. Voir `playbackTransport`.
   */
  nativeSessionPost?: (
    baseUrl: string,
    path: string,
    token: string,
    authHeader: string,
    body: string,
  ) => Promise<number>;

  /**
   * `PlaybackInfo` par la couche native — même doctrine que `nativeSessionPost`
   * (28.08 : le lecteur web de secours butait sur le même mur CORS pour un
   * média réseau, et l'échec coupait le direct pour toute la session).
   */
  nativePlaybackInfo?: (
    baseUrl: string,
    itemId: string,
    query: string,
    token: string,
    authHeader: string,
    body: string,
  ) => Promise<{ status: number; body: string }>;

  /** `DELETE /Videos/ActiveEncodings` par la couche native — même doctrine. */
  nativeKillEncodings?: (
    baseUrl: string,
    deviceId: string,
    playSessionId: string,
    token: string,
    authHeader: string,
  ) => Promise<number>;

  setOnDirectStreamingFail(cb: () => void) { this.direct.onFail(cb); }

  /** Report a direct streaming media failure. After a few consecutive errors,
   *  auto-disables direct streaming and fires the fail callback. */
  reportDirectStreamingError(): void { this.direct.reportError(); }

  /** Reset consecutive error counter (call on successful media load). */
  reportDirectStreamingSuccess(): void { this.direct.reportSuccess(); }

  /** Resolve a media URL: use direct Jellyfin URL if active, otherwise proxy. */
  private resolveMediaUrl = (proxyUrl: string): string => this.direct.resolve(proxyUrl, this.baseUrl);

  /**
   * L'identité d'appareil présentée à Jellyfin : en-tête `MediaBrowser`, URLs de
   * stream, et le `deviceId` du `DELETE Videos/ActiveEncodings`.
   *
   * Ce n'est pas toujours la graine locale. Sur le web, c'est le BACKEND qui
   * s'authentifie auprès de Jellyfin, et il y présente un identifiant dérivé
   * (haché avec un secret serveur, pour qu'on ne puisse pas rejouer l'appareil
   * d'autrui et le faire déconnecter). Le token reste accroché à celui-là.
   * Tant que le navigateur annonçait sa graine brute, Jellyfin voyait deux
   * appareils — mesuré : deux cartes au même nom, même compte, même épisode,
   * même position, séparées par le seul `DeviceId`. Le client adopte donc
   * l'identité du token.
   *
   * Les trois usages bougent ensemble : ce que le navigateur annonce dans son
   * en-tête, Jellyfin le recopie dans la `TranscodingUrl`, et c'est encore lui
   * qu'on renvoie pour tuer l'encodage. Aucun risque de dépareiller.
   */
  getDeviceId() {
    return this.deviceIdJellyfin ?? this.deviceId;
  }

  /**
   * La graine locale, stable et jamais remplacée : c'est elle qu'on envoie au
   * backend pour qu'il en dérive l'identité. Lui envoyer l'identité adoptée la
   * ferait re-hacher à chaque connexion, et l'appareil changerait de nom à
   * chaque fois — en cascade si l'on jongle entre deux serveurs Tentacle.
   */
  getLoginDeviceId() {
    return this.deviceId;
  }

  /**
   * L'identité affichée de ce client, telle qu'elle part dans l'en-tête
   * `MediaBrowser`. Exposée parce que la connexion web doit la TRANSMETTRE au
   * backend : c'est lui qui s'authentifie à notre place, et le token doit porter
   * le même `Client` que nos requêtes — Jellyfin indexe ses sessions par
   * (DeviceId, Client, compte).
   */
  getClientName() { return this.clientName; }
  getDeviceName() { return this.deviceName; }
  getAppVersion() { return this.version; }

  /** Adopte l'identité d'appareil du token (cf. `getDeviceId`). Persistée : elle
   *  doit survivre au rechargement de la page, comme le cookie de session. */
  adoptJellyfinDeviceId(id: string | null) {
    this.deviceIdJellyfin = id;
    if (id) this.storage.setItem("tentacle_device_id_jf", id);
    else this.storage.removeItem("tentacle_device_id_jf");
  }

  /** Relit l'identité d'appareil depuis le stockage. Nécessaire sur React
   *  Native : le client est construit pendant le premier rendu, AVANT
   *  l'hydratation asynchrone du stockage — la graine et l'identité adoptée
   *  capturées par le constructeur viennent alors d'un cache vide. À appeler
   *  une fois l'hydratation finie ; no-op sur un stockage synchrone (web). */
  rehydrateIdentity() {
    const seed = this.storage.getItem("tentacle_device_id");
    if (seed) this.deviceId = seed;
    else this.storage.setItem("tentacle_device_id", this.deviceId);
    this.deviceIdJellyfin = this.storage.getItem("tentacle_device_id_jf");
  }

  private getOrCreateDeviceId(uuid: UuidGenerator): string {
    const stored = this.storage.getItem("tentacle_device_id");
    if (stored) return stored;
    const id = uuid.randomUUID();
    this.storage.setItem("tentacle_device_id", id);
    return id;
  }

  getAuthHeader(token?: string): string {
    const t = token ?? this.accessToken;
    const parts = [
      `MediaBrowser Client="${this.clientName}"`,
      `Device="${this.deviceName}"`,
      `DeviceId="${this.getDeviceId()}"`,
      `Version="${this.version}"`,
    ];
    if (t) parts.push(`Token="${t}"`);
    return parts.join(", ");
  }

  /** Par la route que le moteur a choisie (Jellyfin en direct, ou le relais) : `routedFetch.ts`. */
  fetch<T>(path: string, init?: RequestInit, opts?: { noAuthExpiry?: boolean }): Promise<T> {
    return routedFetch<T>(
      this.baseUrl,
      {
        path,
        init,
        accessToken: this.accessToken,
        useCredentials: this.useCredentials,
        authHeader: this.getAuthHeader(),
        onAuthExpired: this.authExpiredCallback,
        isLoggingIn: this._isLoggingIn,
        noAuthExpiry: opts?.noAuthExpiry,
        language: this.language,
      },
      this.fetchState,
    );
  }

  getImageUrl(
    itemId: string,
    imageType: ImageType = "Primary",
    options?: ImageUrlOptions,
  ): string {
    return buildImageUrl(this.baseUrl, itemId, imageType, options, this.resolveMediaUrl);
  }

  getStreamUrl(itemId: string, options?: StreamUrlOptions): string {
    const { baseUrl, deviceId, accessToken, useCredentials, resolveMediaUrl } = this;
    // Vers Jellyfin lui-même (session directe), le jeton part sous `ApiKey` (`directRoute.ts`).
    return directMediaUrl(baseUrl, buildStreamUrl({ baseUrl, deviceId, accessToken, useCredentials, resolveMediaUrl }, itemId, options), accessToken);
  }

  getSubtitleUrl(itemId: string, mediaSourceId: string, streamIndex: number, format = "vtt"): string {
    const url = buildSubtitleUrl(this.baseUrl, itemId, mediaSourceId, streamIndex, format, this.accessToken, this.useCredentials);
    return directMediaUrl(this.baseUrl, url, this.accessToken);
  }

  /** POST /Items/{id}/PlaybackInfo — server-driven stream selection.
   *  When direct streaming is active, sends directly to Jellyfin so the
   *  transcode session uses the user's token (not the admin API key).
   *  Falls back to the same-origin proxy on CORS / network error. */
  getPlaybackInfo(itemId: string, options: PlaybackInfoOptions): Promise<PlaybackInfoResponse> {
    return fetchPlaybackInfo(
      {
        directStreaming: this.direct.get(),
        getAuthHeader: (t) => this.getAuthHeader(t),
        signalDirectBlocked: (reason) => this.signalDirectStreamingBlocked(reason),
        viaProxy: (path, init) => this.fetch<PlaybackInfoResponse>(path, init),
        nativePlaybackInfo: this.nativePlaybackInfo,
      },
      itemId,
      options,
    );
  }
}
