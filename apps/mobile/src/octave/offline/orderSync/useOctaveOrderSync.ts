/**
 * Octave (mobile) — la file d'envoi des ordres est au MOTEUR (`octave.orderSend`, la même qu'au bureau) : il la garde sur le
 * téléphone (`tentacle_octave_order_outbox`), l'envoie, la rejoue fusionnée au retour du réseau. Ici : la lui confier, lui dire
 * de partir à l'ouverture d'Octave, et relire ce qu'un ordre arrivé au serveur a changé. Au retour du réseau, les pages d'ordre
 * des collections gardées se relisent aussi : hors ligne, chacune s'ouvre dans le DERNIER ordre du compte.
 */
import { useEffect, useRef } from "react";
import { useQueryClient } from "@tanstack/react-query";
import {
  askCore, giveOrderOutboxToEngine, refetchOrderPage, refreshKeptOrderPages, useCoreEvent, useMusicCapability, useMusicListOrderCapability,
  useMusicShelvesCapability, whenCoreDoorSettled, type OrderPage,
} from "@tentacle-tv/api-client";
import type { MusicListKey } from "@tentacle-tv/shared/music";
import type { OrderWrite, QueuedOrderWrite } from "@tentacle-tv/shared/octave";
import { useConnectivity } from "../../../offline/useConnectivity";
import { useKeptMusic } from "../useKeptMusic";

async function send(write: OrderWrite): Promise<void> {
  const door = await whenCoreDoorSettled();
  if (door) await askCore(door, { domain: "octave", type: "orderSend", write: { ...write } });
}

async function pending(): Promise<QueuedOrderWrite[]> {
  const door = await whenCoreDoorSettled();
  const answer = door ? await askCore(door, { domain: "octave", type: "orderPending" }) : null;
  return answer?.ok ? (answer.data as unknown as QueuedOrderWrite[]) : [];
}

async function flush(): Promise<void> {
  const door = await whenCoreDoorSettled();
  if (door) await askCore(door, { domain: "octave", type: "orderFlush" });
}

let given = false;

export function ensureOrderOutbox(): void {
  if (given) return;
  given = true;
  giveOrderOutboxToEngine({ send, pending });
}

/** Ce que relit un ordre arrivé au serveur : la cible telle que le moteur la nomme. */
export function pageOfTarget(target: string): OrderPage {
  const [kind, ...rest] = target.split(":");
  const name = rest.join(":");
  if (kind === "prefs") return { kind: "prefs", key: name as MusicListKey };
  return kind === "order" ? { kind: "playlist", id: name } : { kind: "shelves" };
}

export function useOctaveOrderSync(): void {
  ensureOrderOutbox();
  const qc = useQueryClient();
  const online = useConnectivity().state === "online";
  const music = useMusicCapability();
  const { collections } = useKeptMusic();
  const capable = { listOrder: useMusicListOrderCapability(), shelves: useMusicShelvesCapability() };
  // Lus au moment du retour : une collection gardée de plus ne relance rien.
  const live = useRef({ collections, capable });
  live.current = { collections, capable };
  useCoreEvent("octave", "orderSent", ({ target }) => { void refetchOrderPage(qc, pageOfTarget(target)); });
  useEffect(() => {
    if (!online || !music) return;
    void flush().then(() => refreshKeptOrderPages(qc, live.current.collections.map((c) => c.key), live.current.capable));
  }, [online, music, qc]);
}
