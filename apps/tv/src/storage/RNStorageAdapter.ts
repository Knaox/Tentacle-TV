import { Platform, Settings } from "react-native";
import AsyncStorage from "@react-native-async-storage/async-storage";
import type { StorageAdapter, UuidGenerator } from "@tentacle-tv/api-client";

/**
 * `true` sur le fork react-native-tvos ciblant l'Apple TV — l'app tv ne build
 * `ios` que pour tvOS. Sert à choisir le backend de persistance.
 */
export const IS_TVOS = Platform.OS === "ios";

/**
 * Stockage TV — lectures synchrones après `hydrate()`, backend par plateforme :
 *
 * - **tvOS** : `Settings` (NSUserDefaults) — persistant, synchrone, sans module
 *   natif supplémentaire, store local sanctionné par Apple sur tvOS (largement
 *   suffisant pour token/prefs/cache home). `hydrate()` est un no-op.
 * - **Android TV** : `Settings` N'EXISTE PAS (no-op + warning « Settings is not
 *   yet supported on this platform » → aucune persistance : jumelage et session
 *   perdus à chaque relance). On s'adosse à AsyncStorage derrière un cache
 *   mémoire : `hydrate()` précharge toutes les clés (appelé au boot dans
 *   `App.tsx` avant le premier render), les écritures sont write-through.
 */
export class RNStorageAdapter implements StorageAdapter {
  private cache = new Map<string, string>();
  private hydrated: Promise<void> | null = null;
  /** Le NOM de chaque clé que l'APP écrit ou efface, et quand la plateforme l'aura prise : le moteur suit ainsi la session. */
  private readonly appWrites = new Set<(key: string, landed: Promise<void>) => void>();
  /** Le nom de chaque clé qui change, par l'app ou par le moteur. */
  private readonly anyWrites = new Set<(key: string) => void>();

  onWrite(listener: (key: string, landed: Promise<void>) => void): void {
    this.appWrites.add(listener);
  }

  onAnyWrite(listener: (key: string) => void): void {
    this.anyWrites.add(listener);
  }

  private wrote(key: string, landed: Promise<void> = Promise.resolve()): void {
    for (const listener of this.appWrites) listener(key, landed);
    for (const listener of this.anyWrites) listener(key);
  }

  /** Le MOTEUR vient d'écrire cette clé, en natif. `value` : Android TV, où l'on lit de mémoire ; tvOS relit les réglages. */
  engineWrote(key: string, value: string | null | undefined): void {
    if (!IS_TVOS && value !== undefined) {
      if (value === null) this.cache.delete(key);
      else this.cache.set(key, value);
    }
    for (const listener of this.anyWrites) listener(key);
  }

  /**
   * Un seul préchargement, partagé : `App.tsx` l'attend avant de lire la
   * session, l'ouverture du démarrage (montée plus tôt) avant de lire « Son au
   * démarrage » — sur Android, une lecture avant la fin rend le DÉFAUT.
   */
  hydrate(): Promise<void> {
    this.hydrated ??= this.load();
    return this.hydrated;
  }

  private async load(): Promise<void> {
    if (IS_TVOS) return; // Settings est synchrone + persistant
    const keys = await AsyncStorage.getAllKeys();
    if (keys.length === 0) return;
    for (const [key, value] of await AsyncStorage.multiGet(keys)) {
      if (value != null) this.cache.set(key, value);
    }
  }

  getItem(key: string): string | null {
    if (IS_TVOS) {
      const v = Settings.get(key);
      return typeof v === "string" ? v : null;
    }
    return this.cache.get(key) ?? null;
  }

  setItem(key: string, value: string): void {
    void this.put(key, value).catch(console.error);
  }

  removeItem(key: string): void {
    void this.put(key, null).catch(console.error);
  }

  /** Écriture critique (token, user, credentials) — ne résout qu'une fois la
   *  persistance réellement effectuée (tvOS : Settings est synchrone). */
  setItemAsync(key: string, value: string): Promise<void> {
    return this.put(key, value);
  }

  removeItemAsync(key: string): Promise<void> {
    return this.put(key, null);
  }

  /** La mémoire tout de suite, le disque derrière. `null` efface. Réécrire la même valeur n'annonce rien. */
  private put(key: string, value: string | null): Promise<void> {
    const same = this.getItem(key) === value;
    if (IS_TVOS) {
      // NSUserDefaults : pas d'API delete via RN Settings → null, lu comme absent.
      Settings.set({ [key]: value });
      if (!same) this.wrote(key);
      return Promise.resolve();
    }
    if (value === null) this.cache.delete(key);
    else this.cache.set(key, value);
    const landed = value === null ? AsyncStorage.removeItem(key) : AsyncStorage.setItem(key, value);
    if (!same) this.wrote(key, landed);
    return landed;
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

/**
 * L'instance unique de l'application.
 *
 * Elle vivait dans `App.tsx`, ce qui la rendait inatteignable pour tout module
 * qui n'est pas monté dans l'arbre React — le magasin d'épinglage du rail, par
 * exemple, qui doit exister avant le premier rendu. La remonter ici évite un
 * import circulaire vers `App.tsx`.
 *
 * `hydrate()` reste appelé une fois au démarrage, depuis `App.tsx` : sur
 * Android TV, les lectures ne sont synchrones qu'après.
 */
export const tvStorage = new RNStorageAdapter();
