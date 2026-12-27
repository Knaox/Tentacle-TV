import type { TagTone } from "@/kit";

/** Les états d'un ticket, dans l'ordre où il les traverse : leurs clés (`tickets`), leur ton. Un état que l'app ne connaît pas garde son nom. */
export const STATUSES = ["open", "in_progress", "resolved", "closed"] as const;
export type TicketStatus = (typeof STATUSES)[number];

export const STATUS_WORD = { open: "statusOpen", in_progress: "statusInProgress", resolved: "statusResolved", closed: "statusClosed" } as const satisfies Record<TicketStatus, string>;
export const FILTER_WORD = { all: "all", open: "open", in_progress: "inProgress", resolved: "resolved", closed: "closed" } as const;
const TONE: Record<TicketStatus, TagTone> = { open: "key", in_progress: "warn", resolved: "ok", closed: "plain" };

export const isStatus = (status: string): status is TicketStatus => (STATUSES as readonly string[]).includes(status);
export const toneOf = (status: string): TagTone => (isStatus(status) ? TONE[status] : "plain");

export const CATEGORIES = [
  { key: "general", word: "categoryGeneral" }, { key: "bug", word: "categoryBug" }, { key: "feature", word: "categoryFeature" }, { key: "account", word: "categoryAccount" },
] as const;
export type Category = (typeof CATEGORIES)[number]["key"];
