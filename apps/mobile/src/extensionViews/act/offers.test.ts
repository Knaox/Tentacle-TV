import { describe, expect, it } from "vitest";
import type { ViewAction } from "../types";
import { isOffer, markSense } from "./offers";

const action = (id: string, todo: unknown, more: Partial<ViewAction> = {}) => ({ id, label: id, do: todo, ...more }) as unknown as ViewAction;
const pick = action("choisir", { kind: "view", path: "/views/choix", params: { plat: "7" }, as: "sheet" });
const send = action("envoyer", { kind: "call", path: "/commandes", method: "POST" });

describe("ce qu'une extension offre", () => {
  it("un envoi et une feuille de choix dépendent de ce qu'elle dit maintenant ; ouvrir une page, non", () => {
    expect([send, pick].map(isOffer)).toEqual([true, true]);
    expect(isOffer(action("ouvrir", { kind: "view", path: "/views/plat", params: {}, as: "page" }))).toBe(false);
    expect(isOffer(action("lire", { kind: "title", act: "play", title: "movie:1" }))).toBe(false);
  });

  it("une bascule dit le sens qu'on voit : toucher un cœur vide n'enlève jamais un « j'aime »", () => {
    expect(markSense({ pressed: false })).toEqual({ on: true });
    expect(markSense({ pressed: true })).toEqual({ on: false });
    expect(markSense({ pressed: null })).toEqual({});
  });
});
