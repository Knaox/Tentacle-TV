import { describe, expect, it } from "vitest";
import { backGoesHome } from "./backGoesHome";

describe("le retour d'une page ouverte seule", () => {
  it("mène à l'accueil depuis une fiche, un film ou un album ouverts par un lien", () => {
    expect(backGoesHome({ canGoBack: false, group: "media", pathname: "/media/1" })).toBe(true);
    expect(backGoesHome({ canGoBack: false, group: "watch", pathname: "/watch/1" })).toBe(true);
    expect(backGoesHome({ canGoBack: false, group: "octave", pathname: "/octave/album/1" })).toBe(true);
  });

  it("laisse la pile reculer quand il y a une page dessous", () => {
    expect(backGoesHome({ canGoBack: true, group: "media", pathname: "/media/1" })).toBe(false);
  });

  it("laisse quitter l'app depuis un onglet, la connexion et l'accueil de la musique", () => {
    expect(backGoesHome({ canGoBack: false, group: "(tabs)", pathname: "/" })).toBe(false);
    expect(backGoesHome({ canGoBack: false, group: "(auth)", pathname: "/login" })).toBe(false);
    expect(backGoesHome({ canGoBack: false, group: "who-is-watching", pathname: "/who-is-watching" })).toBe(false);
    expect(backGoesHome({ canGoBack: false, group: "octave", pathname: "/octave" })).toBe(false);
  });
});
