/** L'avis du moment et ce qu'il recouvre, son temps compris (`awayPile`). Un lecteur d'écran actif : il reste jusqu'à ce qu'on l'écarte. */
import { useCallback, useEffect, useState } from "react";
import type { WtChatView } from "@tentacle-tv/core/generated/WtChatView";
import { useScreenReaderEnabled } from "@/hooks/useScreenReaderEnabled";
import { AWAY_NOTE_MS, EMPTY_PILE, cleared, pile } from "./awayPile";

export function useAwayPile(chat: WtChatView | null, selfId: string | null, showing: boolean) {
  const [state, setState] = useState(EMPTY_PILE);
  const reader = useScreenReaderEnabled();
  useEffect(() => { if (chat) setState((was) => pile(was, chat, selfId, showing)); }, [chat, selfId, showing]);

  const dismiss = useCallback(() => setState(cleared), []);
  const key = state.note?.key;
  useEffect(() => {
    if (!key || reader) return undefined;
    const timer = setTimeout(dismiss, AWAY_NOTE_MS);
    return () => clearTimeout(timer);
  }, [key, reader, dismiss]);
  return { note: state.note, under: state.under, dismiss };
}
