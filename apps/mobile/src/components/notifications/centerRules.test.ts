import { describe, expect, it } from "vitest";
import type { NotificationCenter } from "@tentacle-tv/core/generated/NotificationCenter";
import type { NotificationRow } from "@tentacle-tv/core/generated/NotificationRow";
import { asRead, countOf, linesOf, pictureIdOf, rearranged } from "./centerRules";
import { agoText, titleText } from "./notificationText";

const row = (id: string, read: boolean) => ({ id, read, type: "library_added", refId: `film-${id}`, target: null }) as unknown as NotificationRow;
const center: NotificationCenter = {
  unreadCount: 7, empty: false, more: false,
  groups: [{ period: "today", rows: [row("a", false), row("b", true)] }, { period: "earlier", rows: [row("c", false)] }],
};

describe("le centre des notifications", () => {
  it("se lit de haut en bas : une période, puis ses lignes", () => {
    expect(linesOf(center).map(({ key }) => key)).toEqual(["today", "a", "b", "earlier", "c"]);
    expect(countOf(center)).toBe(3);
  });
  it("marquer lue : la ligne reste, le compte descend d'une seule", () => {
    const after = rearranged(center, (one) => (one.id === "a" ? asRead(one) : one));
    expect(after.unreadCount).toBe(6);
    expect(after.groups[0].rows[0].read).toBe(true);
    expect(countOf(after)).toBe(3);
  });
  it("supprimer une lue ne touche pas au compte ; une période vidée s'en va", () => {
    expect(rearranged(center, (one) => (one.id === "b" ? null : one)).unreadCount).toBe(7);
    expect(rearranged(center, (one) => (one.id === "c" ? null : one)).groups.map(({ period }) => period)).toEqual(["today"]);
  });
  it("tout supprimer : vide, et le compte ne passe pas sous zéro", () => {
    const after = rearranged({ ...center, unreadCount: 1 }, () => null);
    expect(after).toMatchObject({ empty: true, unreadCount: 0, groups: [] });
  });
  it("montre l'affiche du titre dont elle parle, et seulement s'il est sur le serveur", () => {
    expect(pictureIdOf(row("a", true))).toBe("film-a");
    expect(pictureIdOf({ type: "autre", refId: "x", target: { kind: "item", itemId: "i" } })).toBe("i");
    expect(pictureIdOf({ type: "ticket_reply", refId: "t", target: null })).toBeNull();
  });
});

describe("ses mots", () => {
  const t = (key: string, options?: Record<string, unknown>) => `${key}${options ? JSON.stringify(options) : ""}`;
  it("une clé et ses paramètres, dont l'un se traduit ; sinon le texte tel quel", () => {
    expect(titleText({ key: "k", params: { subject: { text: "Son" }, status: { key: "tickets:statusOpen" } } }, t)).toBe('k{"subject":"Son","status":"tickets:statusOpen"}');
    expect(titleText({ text: "Un film", params: {} }, t)).toBe("Un film");
  });
  it("une date écrite au-delà d'une semaine", () => {
    expect(agoText({ unit: "hours", count: 3 }, t, "fr")).toBe('notifications:hoursAgo{"count":3}');
    expect(agoText({ unit: "date", at: Date.UTC(2026, 11, 11, 12) }, t, "fr")).toBe("11 décembre 2026");
  });
});
