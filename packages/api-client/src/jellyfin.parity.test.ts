/**
 * Parité de l'en-tête `MediaBrowser` avec le cœur Rust
 * (`core/crates/tentacle-core/src/jellyfin/identity.rs`) : ce que chaque
 * client annonce à Jellyfin aujourd'hui — cas communs `core/parity/jellyfin/`.
 *
 * Les identités sont celles des apps (noms sans guillemet ni caractère hors
 * de l'ASCII) : c'est sur elles que la règle portée doit rendre la même
 * chose. Le cœur nettoie EN PLUS ce qui casserait l'en-tête, comme le fait
 * déjà le serveur (`jellyfinIdentity.ts`) — éprouvé de son côté.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { JellyfinClient } from "./jellyfin";
import type { StorageAdapter } from "./storage";

interface Input {
  device: string;
  deviceId: string;
  client: string;
  version: string;
  token: string | null;
}

const SEED = "1b4e28ba-2fa1-41d2-883f-0016d3cca427";
/** Des jetons FACTICES : la forme d'un jeton Jellyfin, puis celle d'un jeton d'appareil (trois parties, alphabet d'un JWT). */
const TOKEN = "jeton-factice-de-test";
const DEVICE_TOKEN = "aaaa.bbbb.cccc";

const INPUTS: ParityInput<Input>[] = [
  { name: "web, sans jeton (avant la connexion)", input: { device: "Web", deviceId: SEED, client: "Tentacle TV - Web", version: "1.50.0", token: null } },
  { name: "web, avec jeton", input: { device: "Web", deviceId: SEED, client: "Tentacle TV - Web", version: "1.50.0", token: TOKEN } },
  { name: "bureau", input: { device: "Desktop", deviceId: SEED, client: "Tentacle TV - Desktop", version: "1.50.0", token: TOKEN } },
  { name: "mobile iOS", input: { device: "Tentacle-iOS", deviceId: SEED, client: "Tentacle TV - Mobile", version: "1.34.0", token: TOKEN } },
  { name: "mobile Android", input: { device: "Tentacle-Android", deviceId: SEED, client: "Tentacle TV - Mobile", version: "1.34.0", token: TOKEN } },
  { name: "Apple TV, jeton d'appareil", input: { device: "Apple TV", deviceId: SEED, client: "Tentacle TV - TV", version: "1.11.0", token: DEVICE_TOKEN } },
  { name: "Android TV", input: { device: "AndroidTV", deviceId: SEED, client: "Tentacle TV - TV", version: "1.11.0", token: DEVICE_TOKEN } },
  { name: "identité adoptée du serveur (tentacle-<installation>-web-<empreinte>)", input: { device: "Web", deviceId: "tentacle-a1b2c3d4e5f6-web-0f1e2d3c4b5a6978", client: "Tentacle TV - Web", version: "1.50.0", token: TOKEN } },
  { name: "identité d'un compte en direct (graine-empreinte)", input: { device: "Tentacle-iOS", deviceId: `${SEED}-af63dc4c8601ec8c`, client: "Tentacle TV - Mobile", version: "1.34.0", token: TOKEN } },
  { name: "version de préversion", input: { device: "Web", deviceId: SEED, client: "Tentacle TV - Web", version: "1.40.0+preview.abc12345", token: TOKEN } },
  { name: "jeton vide : pas de Token", input: { device: "Web", deviceId: SEED, client: "Tentacle TV - Web", version: "1.50.0", token: "" } },
];

/** Un stockage qui ne tient que la graine de l'appareil. */
function storageWith(deviceId: string): StorageAdapter {
  const values = new Map([["tentacle_device_id", deviceId]]);
  return {
    getItem: (key) => values.get(key) ?? null,
    setItem: (key, value) => void values.set(key, value),
    removeItem: (key) => void values.delete(key),
  };
}

describe("en-tête MediaBrowser — parité", () => {
  parityCases("jellyfin/auth_header.cases.json", INPUTS, ({ device, deviceId, client, version, token }) => {
    const jellyfin = new JellyfinClient("https://jellyfin.test", storageWith(deviceId), { randomUUID: () => "inutile" }, device, client, version);
    jellyfin.setAccessToken(token);
    return jellyfin.getAuthHeader();
  });
});
