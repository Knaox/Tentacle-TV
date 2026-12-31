import { describe, expect, it } from "vitest";
import { loginKeyboardSubmits, loginSubmitPress } from "./loginForm";

describe("« Se connecter »", () => {
  it("ouvre le premier champ vide, sinon envoie", () => {
    expect(loginSubmitPress({ username: "", password: "" })).toBe("openUsername");
    expect(loginSubmitPress({ username: "   ", password: "x" })).toBe("openUsername");
    expect(loginSubmitPress({ username: "banc", password: "" })).toBe("openPassword");
    expect(loginSubmitPress({ username: "banc", password: "x" })).toBe("submit");
  });
});

describe("un compte Jellyfin peut n'avoir aucun mot de passe", () => {
  it("son clavier s'ouvre une fois ; laissé vide, l'appui suivant envoie", () => {
    expect(loginSubmitPress({ username: "banc", password: "" }, false)).toBe("openPassword");
    expect(loginSubmitPress({ username: "banc", password: "" }, true)).toBe("submit");
    expect(loginSubmitPress({ username: "", password: "" }, true)).toBe("openUsername");
  });
});

describe("valider un clavier", () => {
  it("n'envoie que le formulaire complet", () => {
    expect(loginKeyboardSubmits({ username: "banc", password: "x" })).toBe(true);
    expect(loginKeyboardSubmits({ username: "banc", password: "" })).toBe(false);
    expect(loginKeyboardSubmits({ username: " ", password: "x" })).toBe(false);
  });

  it("un mot de passe fait d'espaces compte : seul l'identifiant est rogné", () => {
    expect(loginKeyboardSubmits({ username: "banc", password: "  " })).toBe(true);
  });
});
