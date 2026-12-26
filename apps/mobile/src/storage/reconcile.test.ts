import { describe, expect, it } from "vitest";
import { reconcile, type NativeState } from "./reconcile";

const disk = (entries: Record<string, string>): Map<string, string> => new Map(Object.entries(entries));
const native = (values: Record<string, string>, pending: Record<string, string | null> = {}, filled = true): NativeState => ({ filled, values, pending });

describe("accorder AsyncStorage et la copie native", () => {
  it("jamais remplie, ou abîmée : la copie se remplit d'AsyncStorage, d'un bloc", () => {
    // Ce qu'elle dirait encore ne compte pas : illisible, c'est jamais remplie.
    expect(reconcile(disk({ a: "1", b: "2" }), native({ a: "9" }, { a: "0" }, false))).toEqual({ values: { a: "1", b: "2" }, pending: {}, changed: true });
  });

  it("au pas l'une de l'autre : rien à écrire", () => {
    expect(reconcile(disk({ a: "1" }), native({ a: "1" })).changed).toBe(false);
  });

  it("AsyncStorage gagne : changé, ajouté ou effacé par une version antérieure", () => {
    expect(reconcile(disk({ a: "neuf", c: "3" }), native({ a: "vieux", b: "2" }))).toEqual({ values: { a: "neuf", c: "3" }, pending: {}, changed: true });
  });

  it("le carnet rend ce que le moteur a écrit JavaScript endormi : neuf, changé, effacé", () => {
    const state = native({ neuf: "1", change: "2" }, { neuf: null, change: "avant", efface: "avant" });
    expect(reconcile(disk({ change: "avant", efface: "avant", autre: "x" }), state)).toEqual({
      values: { neuf: "1", change: "2", autre: "x" },
      pending: { neuf: null, change: "avant", efface: "avant" },
      changed: true,
    });
  });

  it("déjà recopiée, seul l'accusé manquait : le carnet se vide", () => {
    expect(reconcile(disk({ a: "2" }), native({ a: "2" }, { a: "1" }))).toEqual({ values: { a: "2" }, pending: {}, changed: true });
    expect(reconcile(disk({}), native({}, { a: "1" })).pending).toEqual({});
  });

  it("une version antérieure a réécrit la clé depuis : c'est elle qui gagne, le carnet se tait", () => {
    const state = native({ tentacle_user: "moteur" }, { tentacle_user: "avant" });
    expect(reconcile(disk({ tentacle_user: "ancienne app" }), state)).toEqual({ values: { tentacle_user: "ancienne app" }, pending: {}, changed: true });
    // Effacée par elle : pareil.
    expect(reconcile(disk({}), state).values).toEqual({});
  });

  it("une clé nommée comme un membre d'objet ne trompe personne", () => {
    expect(reconcile(disk({ constructor: "1" }), native({})).values).toEqual({ constructor: "1" });
    expect(reconcile(disk({ toString: "1" }), native({ toString: "1" })).changed).toBe(false);
  });
});
