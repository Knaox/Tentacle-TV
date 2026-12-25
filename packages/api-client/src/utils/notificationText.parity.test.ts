/**
 * Parité du texte d'une notification avec le cœur Rust
 * (`core/crates/tentacle-core/src/community/notification_text.rs`). Le `t` du
 * test rend la clé et ses paramètres tels quels : la forme que le cœur rend.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { formatNotifTitle, notifBodyText } from "./notificationText";

const t = (key: string, options?: Record<string, unknown>) => (options ? `${key}|${JSON.stringify(options, Object.keys(options).sort())}` : key);

type Row = { type: string; title: string; body: string | null };
const ROWS: ParityInput<Row>[] = [];
const add = (name: string, type: string, title: string, body: string | null) => ROWS.push({ name, input: { type, title, body } });
add("réponse", "ticket_reply", "Son absent", null);
add("réponse d'avant", "ticket_reply", "Réponse sur \"Son absent\"", null);
add("statut", "ticket_status", "Son absent", "resolved");
add("statut inconnu", "ticket_status", "Son absent", "planète");
add("statut d'avant", "ticket_status", "Ticket \"Son \"absent\"\" — En cours", null);
add("statut d'avant illisible", "ticket_status", "Ticket \"Son absent\" — Autre", null);
add("nouveau", "ticket_new", "Son absent", "Alice\nPas de son sur Dark");
add("réponse d'un membre", "ticket_user_reply", "Son absent", "Alice\nMerci");
add("fermé", "ticket_user_closed", "Son absent", "Alice");
add("sans corps", "ticket_new", "Son absent", null);
add("playlist", "music_playlist_shared", "Soirée", "Bob");
add("famille", "family_invite", "Carole", null);
add("arrivée", "library_added", "Dune", "Le film est arrivé");
add("vide", "library_added", "Dune", "");

describe("texte des notifications — parité", () => {
  parityCases("community/notification-text.cases.json", ROWS, (n) => ({
    title: formatNotifTitle(n as Parameters<typeof formatNotifTitle>[0], t),
    body: notifBodyText(n as Parameters<typeof notifBodyText>[0]),
  }));
});
