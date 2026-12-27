/** Ce que la feuille « garder » propose, ce qu'on y a choisi, et l'envoi. */
import { useCallback, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreQuery, type CoreQuery } from "@tentacle-tv/api-client";
import type { OfflineKeepScope } from "@tentacle-tv/core/generated/OfflineKeepScope";
import type { OfflineKeepSheet } from "@tentacle-tv/core/generated/OfflineKeepSheet";
import { askOffline } from "../engine/askOffline";
import { freeBytes } from "../engine/deviceFiles";
import type { DeleteDelay } from "../device/DeleteAfter";
import { KEEP_DEVICE } from "./keepDevice";
import type { KeepOfflineRequest } from "./keepOfflineStore";

/** Le poids d'une version pour les titres retenus ; `null` : aucune taille connue. */
export function weightOf(sheet: OfflineKeepSheet, version: string, left: ReadonlySet<string>): number | null {
  const sizes = sheet.versions.find((one) => one.id === version)?.sizes ?? [];
  let total: number | null = null;
  sheet.titles.forEach((title, i) => {
    const size = sizes[i];
    if (title.taken || left.has(title.itemId) || size == null) return;
    total = (total ?? 0) + size;
  });
  return total;
}

/** Refusé faute de place : ce qu'il faudrait, ce qui reste. */
export interface NoRoom {
  needed: string;
  free: string;
}

export interface KeepSheetState {
  query: CoreQuery<OfflineKeepSheet>;
  setScope: (scope: OfflineKeepScope) => void;
  version: string | null;
  setVersion: (id: string) => void;
  /** Les titres laissés de côté. */
  left: ReadonlySet<string>;
  toggle: (itemIds: readonly string[]) => void;
  /** Les titres qui partiront. */
  wanted: string[];
  audio: string | null;
  setAudio: (id: string | null) => void;
  burn: string | null;
  setBurn: (id: string | null) => void;
  deleteAfter: DeleteDelay;
  setDeleteAfter: (delay: DeleteDelay) => void;
  sending: boolean;
  noRoom: NoRoom | null;
  /** Vrai : c'est parti. Lève si le moteur refuse. */
  send: () => Promise<boolean>;
}

const NOBODY: ReadonlySet<string> = new Set();

export function useKeepSheet(request: KeepOfflineRequest): KeepSheetState {
  const { i18n } = useTranslation();
  const [scope, chooseScope] = useState<OfflineKeepScope | undefined>(request.scope);
  const query = useCoreQuery({ domain: "offline", type: "keepSheet", itemId: request.itemId, scope, device: KEEP_DEVICE, lang: i18n.language });
  const sheet = query.data;
  const [picked, setPicked] = useState<string | null>(null);
  const [left, setLeft] = useState<ReadonlySet<string>>(NOBODY);
  const [audio, setAudio] = useState<string | null>(null);
  const [burn, setBurn] = useState<string | null>(null);
  const [deleteAfter, setDeleteAfter] = useState<DeleteDelay>(null);
  const [sending, setSending] = useState(false);
  const [noRoom, setNoRoom] = useState<NoRoom | null>(null);

  // Une version choisie puis disparue (une autre portée) rend sa place à la première.
  const version = sheet?.versions.some((one) => one.id === picked) ? picked : (sheet?.versions[0]?.id ?? null);
  const wanted = useMemo(() => (sheet?.titles ?? []).filter((title) => !title.taken && !left.has(title.itemId)).map((title) => title.itemId), [sheet, left]);

  const setScope = useCallback((next: OfflineKeepScope) => {
    chooseScope(next);
    // Une autre portée, d'autres titres et d'autres pistes : les choix faits pour les précédents ne valent plus.
    setLeft(NOBODY);
    setAudio(null);
    setBurn(null);
    setNoRoom(null);
  }, []);
  const toggle = useCallback((itemIds: readonly string[]) => setLeft((known) => {
    const next = new Set(known);
    const out = itemIds.every((id) => !known.has(id));
    for (const id of itemIds) {
      if (out) next.add(id);
      else next.delete(id);
    }
    return next;
  }), []);
  const setVersion = useCallback((id: string) => {
    setPicked(id);
    setNoRoom(null);
  }, []);

  const send = useCallback(async () => {
    if (version === null || wanted.length === 0) return false;
    setSending(true);
    setNoRoom(null);
    try {
      const light = version !== "original";
      const kept = await askOffline({
        domain: "offline", type: "keepTitles", itemIds: wanted, device: KEEP_DEVICE, freeBytes: freeBytes(), lang: i18n.language,
        choice: { version, audio: light ? audio : null, burnSubtitle: light && burn !== null ? Number(burn) : null, deleteAfterMinutes: deleteAfter },
      });
      if (!kept.outcome.accepted) setNoRoom({ needed: kept.neededText, free: kept.freeText });
      return kept.outcome.accepted;
    } finally {
      setSending(false);
    }
  }, [version, wanted, audio, burn, deleteAfter, i18n.language]);

  return { query, setScope, version, setVersion, left, toggle, wanted, audio, setAudio, burn, setBurn, deleteAfter, setDeleteAfter, sending, noRoom, send };
}
