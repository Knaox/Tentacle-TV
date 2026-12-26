import { describe, expect, it, vi } from "vitest";
import {
  confirmStoredUser,
  isStoredUserConfirmed,
  notifyStoredUserChange,
  parseStoredUser,
  profilePhotoUrl,
  subscribeStoredUser,
  subscribeUserConfirmation,
  type StoredUser,
} from "./storedUser";

const USER_ID = "b52628a704304f06a682f6037183b976";

/** Un DTO Jellyfin complet, tel que le rendent le login et `/Users/Me`. */
const dto = (over: Record<string, unknown> = {}): StoredUser => ({
  Name: "Knaoxtest",
  ServerId: "srv",
  Id: USER_ID,
  HasPassword: true,
  LastActivityDate: "2026-09-26T10:00:00.0000000Z",
  Configuration: { AudioLanguagePreference: "fre" },
  Policy: { IsAdministrator: false },
  ...over,
});

describe("parseStoredUser", () => {
  it("rend null pour une valeur absente, illisible ou sans identifiant", () => {
    expect(parseStoredUser(null)).toBeNull();
    expect(parseStoredUser("{pas du json")).toBeNull();
    expect(parseStoredUser(JSON.stringify({ Name: "Sans Id" }))).toBeNull();
    expect(parseStoredUser(JSON.stringify([USER_ID]))).toBeNull();
  });

  it("rend le profil stocké tel quel", () => {
    expect(parseStoredUser(JSON.stringify(dto({ PrimaryImageTag: "a1" }))))
      .toEqual(dto({ PrimaryImageTag: "a1" }));
  });
});

describe("les abonnés", () => {
  it("sont prévenus quand le moteur a réécrit le compte, jusqu'à ce qu'ils se désabonnent", () => {
    const listener = vi.fn();
    const stop = subscribeStoredUser(listener);
    notifyStoredUserChange();
    stop();
    notifyStoredUserChange();
    expect(listener).toHaveBeenCalledTimes(1);
  });

  it("un compte n'est confirmé qu'une fois rendu en entier par Jellyfin, et ne l'est qu'une fois", () => {
    const listener = vi.fn();
    const stop = subscribeUserConfirmation(listener);
    expect(isStoredUserConfirmed("c0ffee01")).toBe(false);
    confirmStoredUser("c0ffee01");
    confirmStoredUser("c0ffee01");
    stop();
    expect([isStoredUserConfirmed("c0ffee01"), isStoredUserConfirmed("c0ffee02"), isStoredUserConfirmed(null)]).toEqual([true, false, false]);
    expect(listener).toHaveBeenCalledTimes(1);
  });
});

describe("profilePhotoUrl", () => {
  it("adresse la photo par son étiquette, identifiant et étiquette encodés", () => {
    expect(profilePhotoUrl("https://tentacle.example/api/jellyfin", "a b", "t/1"))
      .toBe("https://tentacle.example/api/jellyfin/Users/a%20b/Images/Primary?tag=t%2F1&quality=90&maxWidth=200");
  });

  it("rend null sans photo ou sans serveur", () => {
    expect(profilePhotoUrl("https://tentacle.example", USER_ID, null)).toBeNull();
    expect(profilePhotoUrl("https://tentacle.example", USER_ID, undefined)).toBeNull();
    expect(profilePhotoUrl("https://tentacle.example", USER_ID, "")).toBeNull();
    expect(profilePhotoUrl("", USER_ID, "a1")).toBeNull();
  });
});
