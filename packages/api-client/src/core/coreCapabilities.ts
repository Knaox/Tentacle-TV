/**
 * Les capacités du serveur, lues dans le CŒUR (`capabilities` › `resolve`).
 *
 * Le cœur fait foi. Sa porte est asynchrone, et un écran ne doit ni attendre
 * ni clignoter : la première lecture d'une configuration rend donc aussitôt
 * ce que dit la règle TypeScript d'origine (`resolveServerCapabilities`,
 * shared — la MÊME règle, parité prouvée sur les cas de
 * `core/parity/capabilities/`), puis le cœur est interrogé. Sa réponse
 * confirme l'ensemble (rien ne bouge, personne n'est prévenu) ou le REMPLACE
 * (les lecteurs sont prévenus, l'écart est dit au journal).
 *
 * Sans cœur (`absent`, `failed` : web, client LG, TV, tests), la
 * règle TypeScript reste seule — elle vit de toute façon dans shared, miroir
 * du backend.
 *
 * Une réponse par OBJET de configuration : TanStack garde le même objet tant
 * que `/api/config` ne change pas (partage structurel), le cœur n'est donc
 * interrogé qu'à chaque configuration réellement nouvelle.
 */
import { useSyncExternalStore } from "react";
import type { CoreDoor } from "@tentacle-tv/core";
import {
  isServerCapability,
  resolveServerCapabilities,
  type ServerCapabilitiesSource,
  type ServerCapability,
} from "@tentacle-tv/shared";
import { askCore } from "./askCore";
import { whenCoreDoorSettled } from "./coreDoorStore";

/** D'où vient l'ensemble rendu : la règle TypeScript (en attendant), ou le cœur. */
export type CapabilitiesOrigin = "typescript" | "core";

interface Entry {
  capabilities: ReadonlySet<ServerCapability>;
  origin: CapabilitiesOrigin;
  /** La réponse du cœur pour cette configuration, une fois tranchée. */
  settled: Promise<ReadonlySet<ServerCapability>>;
}

const NONE: ReadonlySet<ServerCapability> = new Set();
const entries = new WeakMap<object, Entry>();
const listeners = new Set<() => void>();

function sameMembers(a: ReadonlySet<ServerCapability>, b: ReadonlySet<ServerCapability>): boolean {
  if (a.size !== b.size) return false;
  for (const key of a) if (!b.has(key)) return false;
  return true;
}

/** Interroge le cœur ; `null` s'il refuse (l'ensemble d'attente reste). */
async function resolveByCore(door: CoreDoor, source: ServerCapabilitiesSource): Promise<ReadonlySet<ServerCapability> | null> {
  // La règle ne lit que ces deux champs : le reste de la configuration ne traverse pas.
  const answer = await askCore(door, {
    domain: "capabilities",
    type: "resolve",
    source: { version: source.version, capabilities: source.capabilities },
  });
  if (!answer.ok) return null;
  return new Set(answer.data.capabilities.filter(isServerCapability));
}

async function settle(source: ServerCapabilitiesSource, entry: Entry): Promise<ReadonlySet<ServerCapability>> {
  const door = await whenCoreDoorSettled();
  if (!door) return entry.capabilities;
  const fromCore = await resolveByCore(door, source).catch(() => null);
  if (!fromCore) return entry.capabilities;
  entry.origin = "core";
  if (sameMembers(fromCore, entry.capabilities)) return entry.capabilities;
  // Le cœur fait foi : son ensemble remplace celui d'attente.
  const added = [...fromCore].filter((key) => !entry.capabilities.has(key));
  const removed = [...entry.capabilities].filter((key) => !fromCore.has(key));
  console.warn(`[coeur] capacités : écart avec la règle TypeScript (+${added.join(",")} -${removed.join(",")})`);
  entry.capabilities = fromCore;
  for (const listener of [...listeners]) listener();
  return fromCore;
}

function entryOf(source: ServerCapabilitiesSource): Entry {
  const known = entries.get(source);
  if (known) return known;
  const entry: Entry = { capabilities: resolveServerCapabilities(source), origin: "typescript", settled: Promise.resolve(NONE) };
  entries.set(source, entry);
  entry.settled = settle(source, entry);
  return entry;
}

const isSource = (source: unknown): source is ServerCapabilitiesSource => typeof source === "object" && source !== null;

/**
 * Les capacités d'un serveur d'après son `GET /api/config`, sans attendre —
 * l'ensemble garde son identité tant que la configuration et le verdict du
 * cœur ne changent pas. Pas de réponse : aucune capacité.
 */
export function readServerCapabilities(source: ServerCapabilitiesSource | null | undefined): ReadonlySet<ServerCapability> {
  return isSource(source) ? entryOf(source).capabilities : NONE;
}

/** Les mêmes, une fois que le cœur a répondu pour cette configuration. */
export function settledServerCapabilities(source: ServerCapabilitiesSource | null | undefined): Promise<ReadonlySet<ServerCapability>> {
  return isSource(source) ? entryOf(source).settled : Promise.resolve(NONE);
}

/** Qui a tranché pour cette configuration — diagnostic et tests. */
export function serverCapabilitiesOrigin(source: ServerCapabilitiesSource | null | undefined): CapabilitiesOrigin | null {
  return isSource(source) ? entryOf(source).origin : null;
}

function subscribe(listener: () => void): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** Les capacités de `source`, suivies par React : rendues de suite, corrigées par le cœur s'il diffère. */
export function useCoreServerCapabilities(source: ServerCapabilitiesSource | null | undefined): ReadonlySet<ServerCapability> {
  const read = (): ReadonlySet<ServerCapability> => readServerCapabilities(source);
  return useSyncExternalStore(subscribe, read, read);
}
