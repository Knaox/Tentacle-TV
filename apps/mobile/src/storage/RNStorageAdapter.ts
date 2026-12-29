import AsyncStorage from "@react-native-async-storage/async-storage";
import type { StorageAdapter, UuidGenerator } from "@tentacle-tv/api-client";
import { nativeStore, type NativeStore } from "@tentacle-tv/core-native";
import { ENGINE_KEYS, isEngineKey } from "../core/engineKeys";
import { INSTALL_MARKER_KEY, shouldPurgeSecureKeys } from "./freshInstall";
import { reconcile } from "./reconcile";
import { FORMER_KEYS, SECRET_KEYS, STORAGE_KEYS, isCopiedKey } from "./storageKeys";

/** Délai avant le second essai de lecture d'un secret. */
const SECRET_RETRY_MS = 300;
/** Le moteur peut écrire pendant l'accord : on recommence, jamais sans fin. */
const ACCORD_ATTEMPTS = 20;

/**
 * Le stockage de l'app, lu de façon SYNCHRONE d'une mémoire que `hydrate()` remplit au démarrage.
 *
 * Trois rangements derrière elle :
 * - **AsyncStorage**, la référence : la seule que lise une version antérieure de l'app ;
 * - la **copie native** (`TentacleStore`), que le moteur lit et écrit même quand le JavaScript dort —
 *   la règle qui les accorde au lancement est dans `reconcile.ts` ;
 * - les **secrets** (`TentacleSecrets`), au trousseau, là où expo-secure-store les rangeait.
 *
 * Une clé n'a qu'UN maître. Celles d'`ENGINE_KEYS` sont au moteur : ce que le TypeScript voudrait y
 * écrire est ignoré ici (le client Jellyfin partagé y range encore son identité d'appareil), et ce que
 * le moteur y écrit arrive par `engineWrote`. Toutes les autres sont au JavaScript.
 */
export class RNStorageAdapter implements StorageAdapter {
  private cache = new Map<string, string>();
  private hydrated = false;
  /** Écritures reçues AVANT l'hydratation (`null` = suppression) : le disque GAGNE toujours, seul un
   *  provisoire sans valeur disque est conservé. */
  private pendingWrites = new Map<string, string | null>();
  /** Prévenus à chaque écriture ou effacement, d'où qu'il vienne. */
  private writeListeners = new Set<(key: string) => void>();
  /** Secrets que le système a refusés au lancement (téléphone verrouillé) : à relire au retour. */
  private unreadSecrets = new Set<string>();
  private readonly native: NativeStore | null;

  constructor(native: NativeStore | null = nativeStore()) {
    this.native = native;
    native?.onEngineWrite((key) => this.engineWrote(key));
  }

  onWrite(listener: (key: string) => void): void {
    this.writeListeners.add(listener);
  }

  async hydrate(): Promise<void> {
    const keys = await AsyncStorage.getAllKeys();
    const disk = new Map<string, string>();
    for (const [key, value] of await AsyncStorage.multiGet(keys.filter(isCopiedKey))) {
      if (value != null) disk.set(key, value);
    }
    // Le trousseau survit à la désinstallation : sur une installation neuve, ses secrets sont ceux de
    // la précédente — purgés, jamais relus (cf. freshInstall.ts).
    const marker = keys.includes(INSTALL_MARKER_KEY) ? await AsyncStorage.getItem(INSTALL_MARKER_KEY) : null;
    if (shouldPurgeSecureKeys({
      marker,
      serverUrl: disk.get("tentacle_server_url") ?? null,
      user: disk.get("tentacle_user") ?? null,
    })) await this.purgeSecrets();
    if (marker === null) AsyncStorage.setItem(INSTALL_MARKER_KEY, "1").catch(console.error);
    const former = keys.filter((key) => FORMER_KEYS.has(key));
    if (former.length > 0) AsyncStorage.multiRemove(former).catch(console.error);

    this.native?.setEngineKeys([...ENGINE_KEYS]);
    // D'un trait, sans rien attendre : une écriture du moteur ne peut pas passer entre la lecture de
    // la copie et la mémoire.
    const values = this.accordNative(disk);
    for (const key of STORAGE_KEYS) {
      const value = values[key];
      if (value !== undefined) this.cache.set(key, value);
    }
    for (const key of SECRET_KEYS) await this.readSecret(key, keys.includes(key));

    this.hydrated = true;
    for (const [key, value] of this.pendingWrites) {
      if (value !== null && !(key in values)) this.persist(key, value);
    }
    this.pendingWrites.clear();
  }

  /**
   * Accorde la copie native et AsyncStorage (`reconcile.ts`) ; rend les valeurs qui valent. Une copie qui
   * se refuse n'empêche jamais l'app de s'ouvrir : AsyncStorage est la référence.
   */
  private accordNative(disk: ReadonlyMap<string, string>): Record<string, string> {
    const { native } = this;
    for (let attempt = 0; native && attempt < ACCORD_ATTEMPTS; attempt++) {
      try {
        const state = native.snapshot();
        const next = reconcile(disk, state);
        // Refusé : le moteur vient d'écrire. On recommence sur l'état d'après.
        if (next.changed && !native.replace(state.revision, next)) continue;
        for (const key of Object.keys(next.pending)) this.recopy(key, next.values[key] ?? null);
        return next.values;
      } catch {
        break;
      }
    }
    return Object.fromEntries(disk);
  }

  /**
   * Un secret, relu une fois en mémoire. Un refus peut être passager (Keystore pas prêt juste après le
   * lancement) : un second essai, puis on retient qu'il manque — jamais « déconnecté ».
   */
  private async readSecret(key: string, inAsyncStorage: boolean): Promise<void> {
    const { native } = this;
    if (!native) return;
    let value: string | null;
    try {
      value = await native.secretGet(key).catch(async () => {
        await new Promise((resolve) => setTimeout(resolve, SECRET_RETRY_MS));
        return native.secretGet(key);
      });
    } catch {
      this.unreadSecrets.add(key);
      return;
    }
    this.unreadSecrets.delete(key);
    if (inAsyncStorage) {
      // Les toutes premières versions rangeaient le jeton dans AsyncStorage : il passe au trousseau.
      if (value === null) {
        value = await AsyncStorage.getItem(key);
        if (value !== null) await native.secretSet(key, value).catch(console.error);
      }
      AsyncStorage.removeItem(key).catch(() => {});
    }
    if (value !== null) this.cache.set(key, value);
  }

  /** Au retour au premier plan : relit les secrets que le téléphone verrouillé avait refusés. Vrai s'il en est revenu. */
  async readMissingSecrets(): Promise<boolean> {
    const missing = [...this.unreadSecrets];
    for (const key of missing) await this.readSecret(key, false);
    return missing.some((key) => this.cache.has(key));
  }

  private async purgeSecrets(): Promise<void> {
    for (const key of SECRET_KEYS) await this.native?.secretSet(key, null).catch(console.error);
    await this.native?.vaultClear().catch(console.error);
  }

  getItem(key: string): string | null {
    return this.cache.get(key) ?? null;
  }

  setItem(key: string, value: string): void {
    this.write(key, value);
  }

  removeItem(key: string): void {
    this.write(key, null);
  }

  private write(key: string, value: string | null): void {
    if (isEngineKey(key)) return;
    this.remember(key, value);
    if (this.hydrated) this.persist(key, value);
    else this.pendingWrites.set(key, value);
  }

  private remember(key: string, value: string | null): void {
    if (value === null) this.cache.delete(key);
    else this.cache.set(key, value);
    for (const listener of this.writeListeners) listener(key);
  }

  private persist(key: string, value: string | null): void {
    if (isCopiedKey(key)) this.native?.write(key, value);
    this.recopy(key, value);
  }

  /** Vers AsyncStorage, puis l'accusé : la clé quitte le carnet de la copie native. */
  private recopy(key: string, value: string | null): void {
    const written = value === null ? AsyncStorage.removeItem(key) : AsyncStorage.setItem(key, value);
    written.then(() => this.native?.acknowledge(key, value)).catch(console.error);
  }

  /** Le moteur a écrit cette clé : la valeur se relit ici, l'évènement n'en dit que le nom. */
  private engineWrote(key: string): void {
    const value = this.readNative(key);
    if (!SECRET_KEYS.has(key)) this.recopy(key, value);
    if (value !== this.getItem(key)) this.remember(key, value);
  }

  /**
   * Remet la mémoire au pas du moteur, sans attendre ses évènements : à appeler quand il vient de dire
   * que la session a changé, avant de lire les clés de cette session.
   */
  followEngine(): void {
    for (const key of ENGINE_KEYS) {
      if (key.endsWith(":")) continue;
      const value = this.readNative(key);
      // Un secret que ni l'app ni le moteur n'ont pu lire ne vaut pas « effacé ».
      if (value === null && this.unreadSecrets.has(key)) continue;
      if (value !== this.getItem(key)) this.remember(key, value);
    }
  }

  private readNative(key: string): string | null {
    if (!this.native) return this.getItem(key);
    return SECRET_KEYS.has(key) ? this.native.secretPeek(key) : this.native.get(key);
  }

  /** Tout ce que l'app garde, secrets et comptes compris. La session du moteur se ferme AVANT (`session/engineSession.ts`). */
  clear(): void {
    this.cache.clear();
    this.native?.clear();
    void this.purgeSecrets();
    AsyncStorage.clear().catch(console.error);
  }
}

/**
 * UUID generator for React Native (Hermes has no crypto.randomUUID).
 */
export class RNUuidGenerator implements UuidGenerator {
  randomUUID(): string {
    return "xxxxxxxx-xxxx-4xxx-yxxx-xxxxxxxxxxxx".replace(/[xy]/g, (c) => {
      const r = (Math.random() * 16) | 0;
      const v = c === "x" ? r : (r & 0x3) | 0x8;
      return v.toString(16);
    });
  }
}
