import { useMemo } from "react";
import { NoteStack, type SessionMessageModel } from "../../redesign/screens/overlays/NoteStack";
import { NoticeToast } from "../../redesign/screens/overlays/NoticeToast";
import { usePairingExpired } from "../../hooks/usePairingExpired";
import { useSessionMessages } from "../../hooks/useSessionMessages";
import { useTransientNotice } from "./transientNotice";

/**
 * Les surimpressions qui informent sans jamais prendre le focus : en haut à
 * droite, les messages de l'administrateur puis « Jumelage expiré »
 * (`useSessionMessages`, `usePairingExpired`) ; au pied, l'avis bref de l'app
 * (`showNotice`). Ici, le rendu de la refonte.
 */
export function NotesRedesign() {
  const messages = useSessionMessages();
  const expired = usePairingExpired();
  const models = useMemo<SessionMessageModel[]>(() => messages.map(({ id, header, text }) => ({ id, header, text })), [messages]);
  return <NoteStack messages={models} pairingExpired={expired} />;
}

/** L'avis bref du moment (`showNotice`). */
export function TransientNoticeRedesign() {
  return <NoticeToast notice={useTransientNotice()} />;
}
