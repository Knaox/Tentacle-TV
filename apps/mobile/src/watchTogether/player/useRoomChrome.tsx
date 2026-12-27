import { useCallback, useEffect, useState } from "react";
import { useRoomChat, useRoomSession } from "../session/roomStore";
import type { RoomTab } from "./RoomPanel";

export interface RoomChrome {
  /** Une soirée est en cours sur ce titre. */
  active: boolean;
  open: boolean;
  close: () => void;
  tab: RoomTab;
  setTab: (tab: RoomTab) => void;
  /** L'outil « Groupe » de la barre du lecteur ; `null` hors d'une soirée. */
  tool: { members: number; unread: number; toggle: () => void } | null;
}

/** Ce que la soirée ajoute au lecteur : l'outil « Groupe », et le panneau qu'il ouvre — sur la conversation si elle attend. */
export function useRoomChrome(itemId: string): RoomChrome {
  const session = useRoomSession();
  const unread = useRoomChat()?.unread ?? 0;
  const room = session?.room;
  const active = room?.itemId === itemId;
  const [open, setOpen] = useState(false);
  const [tab, setTab] = useState<RoomTab>("chat");
  useEffect(() => { if (!active) setOpen(false); }, [active]);
  const close = useCallback(() => setOpen(false), []);
  const toggle = useCallback(() => {
    if (unread > 0) setTab("chat");
    setOpen((was) => !was);
  }, [unread]);
  return { active, open: active && open, close, tab, setTab, tool: active && room ? { members: room.members.length, unread, toggle } : null };
}
