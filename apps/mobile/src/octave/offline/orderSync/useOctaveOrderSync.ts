/**
 * Octave (mobile) — la file d'envoi des ordres est au MOTEUR (`octave.orderSend`, la même qu'au bureau) : il la garde sur le
 * téléphone (`tentacle_octave_order_outbox`), l'envoie, la rejoue fusionnée au retour du réseau. Ici : la lui confier, lui dire
 * de partir à l'ouverture d'Octave (un ordre arrivé au serveur se relit de lui-même : `events/musicNews.ts`). Au retour du réseau, les
 * pages d'ordre des collections gardées se relisent aussi : hors ligne, chacune s'ouvre dans le DERNIER ordre du compte.
 */
import { useEffect, useRef } from "react";
import { useQueryClient } from "@tanstack/react-query";
import {
  askCore, giveOrderOutboxToEngine, refreshKeptOrderPages, useMusicCapability, useMusicListOrderCapability,
  useMusicShelvesCapability, whenCoreDoorSettled,
} from "@tentacle-tv/api-client";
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
  useEffect(() => {
    if (!online || !music) return;
    void flush().then(() => refreshKeptOrderPages(qc, live.current.collections.map((c) => c.key), live.current.capable));
  }, [online, music, qc]);
}
