import { describe, expect, it } from "vitest";
import { atAppEntry, launchRedirectOf, launchRedirectPending, settleLaunchRedirect, takeLaunchRedirect } from "./launchRedirect";

describe("redirection du lancement en Octave — jamais de boucle", () => {
  it("relancée en Octave : la coquille de Tentacle attend, la redirection part UNE fois", () => {
    let r = launchRedirectOf(true, "/octave/album/a1");
    expect(launchRedirectPending(r)).toBe(true);
    const first = takeLaunchRedirect(r, true);
    expect(first.go).toBe("/octave/album/a1");
    r = first.next;
    // Tout rendu, tout retour sur l'entrée ensuite : plus rien ne repart.
    for (let i = 0; i < 50; i++) expect(takeLaunchRedirect(r, true).go).toBeNull();
  });

  it("la porte d'Octave rend la main à Tentacle : tranchée, plus jamais renvoyée dans Octave", () => {
    let r = takeLaunchRedirect(launchRedirectOf(true, "/octave"), true).next;
    r = settleLaunchRedirect(r);
    expect(launchRedirectPending(r)).toBe(false);
    expect(takeLaunchRedirect(r, true).go).toBeNull();
  });

  it("Octave atteint : la coquille de Tentacle se peindra normalement plus tard", () => {
    const r = settleLaunchRedirect(takeLaunchRedirect(launchRedirectOf(true, "/octave/search?q=x"), true).next);
    expect(launchRedirectPending(r)).toBe(false);
  });

  it("ouverte sur un lien profond : la page demandée reste, sans redirection", () => {
    const { next, go } = takeLaunchRedirect(launchRedirectOf(true, "/octave"), false);
    expect(go).toBeNull();
    expect(launchRedirectPending(next)).toBe(false);
  });

  it("quittée en Tentacle : rien n'attend, rien ne part", () => {
    const r = launchRedirectOf(false, null);
    expect(launchRedirectPending(r)).toBe(false);
    expect(takeLaunchRedirect(r, true).go).toBeNull();
  });

  it("ouverte par un partage de Shazam : la page du lien est dans la pile, l'adresse dit encore « / », rien ne l'emporte", () => {
    const opened = (...routes: { name: string }[]) => ({ routes: [{ name: "__root", state: { index: routes.length - 1, routes } }] });
    expect(atAppEntry("/", opened({ name: "octave" }))).toBe(false);
    // L'état du lien, avant que la pile ne l'ait lu : pas encore d'index.
    expect(atAppEntry("/", { routes: [{ name: "__root", state: { routes: [{ name: "octave" }] } }] })).toBe(false);
    // Un lancement ordinaire : l'accueil des films, et Octave s'ouvre.
    expect(atAppEntry("/", opened({ name: "(tabs)" }))).toBe(true);
    expect(atAppEntry("/", undefined)).toBe(true);
    expect(atAppEntry("/media/1", opened({ name: "(tabs)" }, { name: "media/[itemId]" }))).toBe(false);
  });
});
