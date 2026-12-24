/**
 * Parité de la présentation d'une notification avec le cœur Rust
 * (`core/crates/tentacle-core/src/community/notification_view.rs`) : la
 * pastille d'état, la famille d'icône, la date relative, le compte des non lues.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { notificationAgo, notificationVisual } from "./notificationVisual";
import { notificationStateMeta } from "./notificationState";
import { centerUnreadCount } from "./notificationCenter";

const NOW = Date.parse("2026-11-13T12:00:00Z");
const iso = (msBack: number) => new Date(NOW - msBack).toISOString();

const VISUALS: ParityInput<{ type: string; state: unknown; target: unknown }>[] = [];
for (const type of ["ticket_reply", "ticket_new", "family_invite", "watchlist_share", "request_status", "library_added", "music_playlist_shared", "inconnu"]) {
  for (const state of [null, "available", "progress", "pending", "blocked", "declined", "failed", "planète", 3]) {
    for (const target of [null, { kind: "item", itemId: "x" }, { kind: "title", mediaType: "movie", tmdbId: 1 }, { kind: "extension", pluginId: "p", path: "/x" }]) {
      VISUALS.push({ name: `${type} · ${String(state)} · ${target ? target.kind : "sans cible"}`, input: { type, state, target } });
    }
  }
}

const AGES: ParityInput<{ createdAt: string }>[] = [
  { name: "tout de suite", input: { createdAt: iso(10_000) } },
  { name: "une minute", input: { createdAt: iso(60_000) } },
  { name: "59 minutes", input: { createdAt: iso(59 * 60_000 + 59_000) } },
  { name: "une heure", input: { createdAt: iso(3_600_000) } },
  { name: "23 heures", input: { createdAt: iso(23 * 3_600_000 + 59 * 60_000) } },
  { name: "un jour", input: { createdAt: iso(86_400_000) } },
  { name: "six jours", input: { createdAt: iso(6 * 86_400_000 + 3_600_000) } },
  { name: "sept jours", input: { createdAt: iso(7 * 86_400_000) } },
  { name: "dans le futur", input: { createdAt: iso(-3_600_000) } },
  { name: "illisible", input: { createdAt: "hier soir" } },
  { name: "vide", input: { createdAt: "" } },
];

describe("présentation des notifications — parité", () => {
  parityCases("community/notification-visual.cases.json", VISUALS, ({ type, state, target }) => ({
    visual: notificationVisual({ type, state, target: target as never }),
    state: notificationStateMeta(state),
  }));
  parityCases("community/notification-ago.cases.json", AGES, ({ createdAt }) => {
    const ago = notificationAgo(createdAt, NOW);
    return ago.unit === "date" ? { unit: "date", at: ago.date.getTime() } : ago;
  });
  parityCases(
    "community/notification-unread.cases.json",
    [undefined, 0, 2, 9].flatMap((server) => [0, 3].map((visible) => ({
      name: `serveur ${String(server)}, ${visible} à l'écran`,
      input: { server: server ?? null, visible },
    }))),
    ({ server, visible }) => centerUnreadCount(server ?? undefined, Array.from({ length: visible }, () => ({ read: false }))),
  );
});
