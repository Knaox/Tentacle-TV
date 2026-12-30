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
  /** Prévenus du NOM de chaque clé écrite ou effacée : le moteur suit ainsi la session que l'app écrit (`core/coreBoot.ts`). */
  private readonly writeListeners = new Set<(key: string) => void>();

  onWrite(listener: (key: string) => void): void {
    this.writeListeners.add(listener);
  }

  private wrote(key: string): void {
    for (const listener of this.writeListeners) listener(key);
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
    if (IS_TVOS) {
      Settings.set({ [key]: value });
    } else {
      this.cache.set(key, value);
      AsyncStorage.setItem(key, value).catch(console.error);
    }
    this.wrote(key);
  }

  removeItem(key: string): void {
    if (IS_TVOS) {
      // NSUserDefaults : pas d'API delete via RN Settings → null, lu comme absent.
      Settings.set({ [key]: null });
    } else {
      this.cache.delete(key);
      AsyncStorage.removeItem(key).catch(console.error);
    }
    this.wrote(key);
  }

  /** Écriture critique (token, user, credentials) — ne résout qu'une fois la
   *  persistance réellement effectuée (tvOS : Settings est synchrone). */
  async setItemAsync(key: string, value: string): Promise<void> {
    if (IS_TVOS) {
      Settings.set({ [key]: value });
    } else {
      this.cache.set(key, value);
      await AsyncStorage.setItem(key, value);
    }
    this.wrote(key);
  }

  async removeItemAsync(key: string): Promise<void> {
    if (IS_TVOS) {
      Settings.set({ [key]: null });
    } else {
      this.cache.delete(key);
      await AsyncStorage.removeItem(key);
    }
    this.wrote(key);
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
