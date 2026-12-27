/**
 * LE TOUR des fenêtres tardives du démarrage (premier lancement, avatars, code PIN) : le moteur tient l'ordre
 * (`family/startup/order.rs`), l'app lui dit celles qui ne se sont pas tues, et si une page est ouverte par-dessus les
 * onglets (un lien, une notification) : rien ne la recouvre. Entre deux réponses, personne ne paraît.
 */
import { useEffect, useSyncExternalStore } from "react";
import { useSegments } from "expo-router";
import type { StartupWindow } from "@tentacle-tv/core/generated/StartupWindow";
import { askFamily } from "@/family/askFamily";
import { busyStartupOverlays, subscribeStartupOverlays } from "./startupOverlays";

let allowed: readonly StartupWindow[] = [];
let asked = 0;
let watching = false;
let pageOpen = false;
const readers = new Set<() => void>();

function put(next: readonly StartupWindow[]): void {
  if (next.length === allowed.length && next.every((window, i) => window === allowed[i])) return;
  allowed = next;
  for (const reader of readers) reader();
}

async function ask(): Promise<void> {
  const mine = ++asked;
  const answer = await askFamily({ domain: "family", type: "startupTurn", busy: busyStartupOverlays(), pageOpen });
  if (mine === asked) put(answer.ok ? answer.data : []);
}

function reconsider(): void {
  put([]);
  void ask();
}

function setPageOpen(open: boolean): void {
  if (open === pageOpen) return;
  pageOpen = open;
  reconsider();
}

function subscribe(reader: () => void): () => void {
  readers.add(reader);
  if (!watching) {
    watching = true;
    subscribeStartupOverlays(reconsider);
    void ask();
  }
  return () => { readers.delete(reader); };
}

/** Son tour est venu : tout ce qui passe avant elle s'est tu. */
export function useStartupTurn(window: StartupWindow): boolean {
  const [root] = useSegments();
  const open = root !== undefined && root !== "(tabs)";
  useEffect(() => setPageOpen(open), [open]);
  const read = () => allowed.includes(window);
  return useSyncExternalStore(subscribe, read, read);
}
