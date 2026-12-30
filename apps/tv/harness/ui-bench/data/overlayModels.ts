import { accountAccessView, type AccountAccessView, type DatabaseMigrationView } from "@tentacle-tv/shared";
import type { NoticeModel } from "../../../src/redesign/screens/overlays/NoticeToast";
import type { SessionMessageModel } from "../../../src/redesign/screens/overlays/SessionMessages";

/**
 * Les états des surimpressions. Les messages de l'administrateur sont saisis
 * par lui, dans SA langue : ils ne se traduisent pas (au banc non plus).
 * La barre est figée à la part du délai qui reste.
 */

export const ADMIN_MESSAGES: SessionMessageModel[] = [
  {
    id: 1,
    header: "Maintenance ce soir",
    text: "Le serveur redémarrera à 23 h pour une mise à jour de Jellyfin. La lecture sera coupée une dizaine de minutes.",
    remaining: 0.38,
  },
  {
    id: 2,
    header: "Nouveaux épisodes",
    text: "La suite de vos séries est arrivée cette nuit : bon visionnage !",
    remaining: 0.86,
  },
];

/** Ce que l'ancienne frontière d'erreur affichait en anglais, en petit. */
export const SCREEN_ERROR_DETAIL = "TypeError: undefined is not an object (evaluating 'item.UserData.PlayedPercentage')";

/** Un geste qui vient d'aboutir, un autre qui ne peut rien. */
export const NOTICES: NoticeModel[] = [
  { id: 1, kind: "success", title: "Demande envoyée", text: "Pour suivre son état, ouvrez « Mes demandes »." },
  { id: 2, kind: "error", title: "Ce titre n’est pas disponible dans votre bibliothèque." },
];

/** Un compte ouvert le soir et le week-end, un mercredi à midi. */
export const BLOCKED_ACCOUNT: AccountAccessView = accountAccessView(
  {
    state: "outsideSchedule",
    schedules: [
      { dayOfWeek: "Weekday", startHour: 17, endHour: 20.5 },
      { dayOfWeek: "Weekend", startHour: 9, endHour: 21 },
    ],
    nextOpening: Date.parse("2026-12-30T16:00:00Z"),
  },
  Date.parse("2026-12-30T11:00:00Z"),
);

export const MIGRATING: DatabaseMigrationView = { kind: "migrating", percent: 42, done: 18, total: 43, etaSeconds: 240 };
export const MIGRATION_FAILED: DatabaseMigrationView = { kind: "failed", reason: "source_unreachable", retryInSeconds: 95, percent: 61 };
