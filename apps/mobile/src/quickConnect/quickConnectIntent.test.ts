import { beforeEach, describe, expect, it } from "vitest";
import { linkWaits, takeLink } from "./pendingLink";
import { quickConnectIntentPath } from "./quickConnectIntent";

const INVITE = "tentacle://quick-connect#v=1&i=482913&p=temoin-secret&s=serveur-1&u=https%3A%2F%2Ftv.exemple.fr";
const REQUEST = "tentacle://quick-connect#v=1&c=K7QF2M9H&k=AbCdEf";

describe("un lien de QR code remis par le système", () => {
  beforeEach(() => void takeLink());

  it("ouvre la page, et ne met rien de ce qu'il porte dans la route", () => {
    for (const link of [INVITE, REQUEST]) {
      const route = quickConnectIntentPath(link, false);
      expect(route).toBe("/quick-connect");
      expect(takeLink()).toBe(link);
    }
  });

  it("se prend une fois, et celui qui a ouvert l'app ne se rejoue pas", () => {
    quickConnectIntentPath(INVITE, true);
    expect(takeLink()).toBe(INVITE);
    expect(linkWaits()).toBe(false);
    // expo-router relit l'adresse d'ouverture.
    expect(quickConnectIntentPath(INVITE, true)).toBe("/quick-connect");
    expect(linkWaits()).toBe(false);
    // Le même code visé de nouveau, app ouverte : c'est un geste.
    quickConnectIntentPath(INVITE, false);
    expect(takeLink()).toBe(INVITE);
  });

  it("sans rien derrière, ouvre la page nue ; tout autre lien passe tel quel", () => {
    expect(quickConnectIntentPath("tentacle://quick-connect", false)).toBe("/quick-connect");
    expect(linkWaits()).toBe(false);
    expect(quickConnectIntentPath("tentacle://quick-connected#v=1", false)).toBeNull();
    expect(quickConnectIntentPath("tentacle://octave/playlist/1", false)).toBeNull();
    expect(quickConnectIntentPath("file:///tmp/a.mp3", false)).toBeNull();
    expect(linkWaits()).toBe(false);
  });
});
