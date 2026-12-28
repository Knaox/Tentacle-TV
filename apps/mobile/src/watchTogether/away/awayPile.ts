/**
 * LES MESSAGES DU GROUPE HORS DU FILM, en règle pure : ce qui arrive se RANGE dans un seul avis, il ne s'empile pas. Le dernier
 * venu se lit en entier, un compte dit combien d'autres attendent dessous. Une rafale d'un même membre (« 🔥 ×10 ») est UNE nouvelle.
 */
import type { WtChatView } from "@tentacle-tv/core/generated/WtChatView";
import type { WtGifRef } from "@tentacle-tv/core/generated/WtGifRef";

/** Le temps de lire un message, et d'y répondre d'un appui. */
export const AWAY_NOTE_MS = 6_000;

export interface AwayNote {
  /** Change à chaque nouvelle : l'avis pulse, son temps repart. */
  key: string;
  userId: string;
  name: string;
  /** Un message de l'administration : une cloche, pas un visage. */
  admin: boolean;
  text: string | null;
  emoji: string | null;
  gif: WtGifRef | null;
  /** Une réaction répétée : « ×7 ». */
  times: number;
}

export interface AwayPile {
  note: AwayNote | null;
  /** Combien d'autres messages il recouvre. */
  under: number;
  /** Tout ce qui a déjà été montré ou écarté, tant que le moteur le redit. */
  known: readonly string[];
}

export const EMPTY_PILE: AwayPile = { note: null, under: 0, known: [] };

type Heard = Pick<WtChatView, "toasts" | "bursts">;

/** Une nouvelle du moteur, et de quoi reconnaître celle qui la prolonge. */
interface News { note: AwayNote; same: string }

/** Les messages puis les réactions, dans l'ordre où le moteur les tient ; jamais les siennes. */
function newsOf({ toasts, bursts }: Heard, selfId: string | null): News[] {
  const messages = toasts.map(({ id, userId, username, text, from, header }) => ({
    same: id,
    note: { key: id, userId, name: username, admin: from === "admin", text: header ? `${header} — ${text}` : text, emoji: null, gif: null, times: 1 },
  }));
  const reactions = bursts.map(({ id, username, emoji, gif, count, lastKey }) => ({
    same: id,
    note: { key: lastKey, userId: id.slice(0, id.indexOf("|")), name: username, admin: false, text: null, emoji: emoji ?? null, gif: gif ?? null, times: count },
  }));
  return [...messages, ...reactions].filter(({ note }) => note.userId !== selfId);
}

/** `showing` faux (Octave, le film, une saisie en cours, le chat ouvert) : c'est entendu, mais rien ne paraît, ni maintenant ni après. */
export function pile(was: AwayPile, heard: Heard, selfId: string | null, showing: boolean): AwayPile {
  const news = newsOf(heard, selfId);
  const known = news.flatMap(({ note, same }) => [note.key, same]);
  if (!showing) return { note: null, under: 0, known };
  const fresh = news.filter(({ note }) => !was.known.includes(note.key));
  const last = fresh[fresh.length - 1];
  if (!last) return { ...was, known };
  // Une réaction de plus dans la même rafale nourrit la sienne : ce n'est pas un message de plus.
  const added = fresh.filter(({ same }) => !was.known.includes(same)).length;
  const above = was.note ? was.under + 1 : 0;
  return { note: last.note, under: Math.max(0, above + added - 1), known };
}

/** L'avis a fait son temps, ou on l'a poussé : la pile est vide, et ce qu'elle a dit ne revient pas. */
export const cleared = (was: AwayPile): AwayPile => ({ note: null, under: 0, known: was.known });
