import { describe, expect, it } from "vitest";

import {
  GUEST_CREATE_KEY,
  GUEST_NAME_KEY,
  INVITE_SEARCH_KEY,
  MANAGE_BACK_KEY,
  MANAGE_CREATE_KEY,
  MANAGE_INVITE_KEY,
  PROFILES_BACK_KEY,
  inviteCandidateFocusable,
  inviteCandidateKey,
  inviteCandidateOrder,
  guestColorsEntryKey,
  manageEntryKey,
  manageFocusAfterRemoval,
  PROFILES_MANAGE_KEY,
  PROFILES_STAY_KEY,
  manageGuardedKeys,
  manageRowKey,
  pinDigitKey,
  profilesGuardedKeys,
  profileTileKey,
  isPickerEntry,
  profilesEntryKey,
  profilesEntryRound,
  profilesHeldKeys,
} from "./profilesFocus";
import { manageBackAction, profilesBackAction } from "../nav/profilesBack";

describe("le focus de « Qui regarde ? »", () => {
  it("entre sur le profil qu'on vient de quitter, sinon le premier", () => {
    expect(profilesEntryKey({ phase: "picker", tileIndex: 2 })).toBe(profileTileKey(2));
    expect(profilesEntryKey({ phase: "picker" })).toBe("profiles:tile:0");
  });

  it("entre au milieu du pavé, ou sur sa sortie quand il est bloqué", () => {
    expect(profilesEntryKey({ phase: "pin" })).toBe(pinDigitKey("5"));
    expect(profilesEntryKey({ phase: "pin", pinLocked: true })).toBe(PROFILES_BACK_KEY);
  });

  it("une saisie reprise de zéro (codes différents) est un nouveau tour : retour au milieu du pavé", () => {
    const first = profilesEntryRound({ phase: "pin", pinRestarts: 0 });
    const again = profilesEntryRound({ phase: "pin", pinRestarts: 1 });
    expect(again).not.toBe(first);
    expect(profilesEntryKey({ phase: "pin", pinRestarts: 1 })).toBe(pinDigitKey("5"));
    expect(profilesEntryRound({ phase: "pin", pinRestarts: 1 })).toBe(again);
    // Hors du pavé, le tour est la clé : rien ne change pour les autres phases.
    expect(profilesEntryRound({ phase: "picker", tileIndex: 2, pinRestarts: 3 })).toBe(profileTileKey(2));
  });

  it("une erreur entre par « Réessayer », un chargement par rien", () => {
    expect(profilesEntryKey({ phase: "error" })).toBe("status:primary");
    // Une page a toujours une cible : sans elle, Retour quitterait l'app.
    expect(profilesEntryKey({ phase: "loading" })).toBe("status:anchor");
  });
});

describe("l'arrivée sur « Qui regarde ? »", () => {
  it("les boutons du haut ne se prennent pas : la case n'est jamais une entrée", () => {
    expect(profilesHeldKeys(profileTileKey(0))).toEqual([PROFILES_MANAGE_KEY, PROFILES_STAY_KEY]);
    // De retour de « Gérer les profils », le focus y retourne — la case, elle, attend toujours.
    expect(profilesHeldKeys(PROFILES_MANAGE_KEY)).toEqual([PROFILES_STAY_KEY]);
  });

  it("ne retient rien hors de la rangée : le pavé, une erreur, un chargement", () => {
    for (const entry of [pinDigitKey("5"), PROFILES_BACK_KEY, "status:primary", "status:anchor", null]) {
      expect(isPickerEntry(entry)).toBe(false);
      expect(profilesHeldKeys(entry)).toEqual([]);
    }
  });
});

describe("le focus de « Gérer les profils »", () => {
  const list = { view: "list" as const, canCreateGuest: true, canInvite: true, actionRows: [1, 2, 3] };

  it("entre par le premier proche, sinon par ce qui en ajoute, sinon par sa propre ligne", () => {
    expect(manageEntryKey(list)).toBe(manageRowKey(1));
    const alone = { ...list, actionRows: [], selfRow: 0 };
    expect(manageEntryKey(alone)).toBe(MANAGE_CREATE_KEY);
    expect(manageEntryKey({ ...alone, canCreateGuest: false })).toBe(MANAGE_INVITE_KEY);
    expect(manageEntryKey({ ...alone, canCreateGuest: false, canInvite: false })).toBe(manageRowKey(0));
    expect(manageEntryKey({ ...alone, canCreateGuest: false, canInvite: false, selfRow: null })).toBe("status:anchor");
  });

  it("entre dans un invité par son nom, puis par « Créer » ; dans une invitation par la recherche", () => {
    expect(manageEntryKey({ ...list, view: "guest" })).toBe(GUEST_NAME_KEY);
    expect(manageEntryKey({ ...list, view: "guest", guestNamed: true })).toBe(GUEST_CREATE_KEY);
    expect(manageEntryKey({ ...list, view: "invite" })).toBe(INVITE_SEARCH_KEY);
  });

  it("après un retrait, la ligne qui prend la place, sinon la précédente, sinon l'entrée", () => {
    expect(manageFocusAfterRemoval(list, 2)).toBe(manageRowKey(2));
    expect(manageFocusAfterRemoval(list, 3)).toBe(manageRowKey(2));
    expect(manageFocusAfterRemoval({ ...list, actionRows: [1] }, 1)).toBe(MANAGE_CREATE_KEY);
  });
});

describe("le Retour des profils", () => {
  it("« Qui regarde ? » laisse Menu quitter l'app ; le pavé recule vers les profils", () => {
    expect(profilesBackAction("picker")).toBeNull();
    expect(profilesBackAction("error")).toBeNull();
    expect(profilesBackAction("pin")).toBe("closePin");
  });

  it("une page de la gestion recule vers la liste, la liste vers son origine", () => {
    expect(manageBackAction("profile", "settings")).toBe("toList");
    expect(manageBackAction("guestPin", "profiles")).toBe("toSheet");
    expect(manageBackAction("guest", "settings")).toBe("toList");
    expect(manageBackAction("invite", "profiles")).toBe("toList");
    expect(manageBackAction("list", "settings")).toBe("toSettings");
    expect(manageBackAction("list", "profiles")).toBe("toProfiles");
  });
});

describe("le clic fantôme", () => {
  it("garde chaque profil, chaque touche du pavé, sa sortie et les actions", () => {
    const keys = profilesGuardedKeys();
    expect(keys).toContain(profileTileKey(5));
    expect(keys).toContain(pinDigitKey("0"));
    expect(keys).toContain("pin:erase");
    expect(keys).toContain(PROFILES_BACK_KEY);
    expect(manageGuardedKeys()).toContain("guest:create");
    expect(manageGuardedKeys()).toContain("invite:candidate:4");
    expect(manageGuardedKeys()).toContain(MANAGE_BACK_KEY);
  });
});

describe("la recherche d'invitation (retours d'essai)", () => {
  const found = [
    { id: "a", status: "in_family" as const },
    { id: "b", status: "available" as const },
    { id: "c", status: "invited" as const },
    { id: "d", status: "available" as const },
    { id: "e" },
  ];

  it("range les invitables d'abord, l'ordre du serveur dans chaque groupe", () => {
    expect(inviteCandidateOrder(found).map((candidate) => candidate.id)).toEqual(["b", "d", "e", "c", "a"]);
  });

  it("ne donne le focus qu'aux invitables, et à l'invitation qu'on vient d'envoyer", () => {
    expect(inviteCandidateFocusable({ status: "available", sent: false })).toBe(true);
    expect(inviteCandidateFocusable({ sent: false })).toBe(true);
    expect(inviteCandidateFocusable({ status: "in_family", sent: false })).toBe(false);
    expect(inviteCandidateFocusable({ status: "invited", sent: false })).toBe(false);
    expect(inviteCandidateFocusable({ status: "available", sent: true })).toBe(true);
  });

  it("Retour depuis un résultat remonte à la recherche, depuis la recherche à la liste", () => {
    expect(manageBackAction("invite", "settings", inviteCandidateKey(2))).toBe("toSearch");
    expect(manageBackAction("invite", "settings", INVITE_SEARCH_KEY)).toBe("toList");
    expect(manageBackAction("invite", "profiles", null)).toBe("toList");
    expect(manageBackAction("list", "profiles", inviteCandidateKey(0))).toBe("toProfiles");
  });
});

describe("le retour du focus sur les pages de profils", () => {
  it("revient sur « Gérer les profils » en sortant de la gestion, s'il existe encore", () => {
    expect(profilesEntryKey({ phase: "picker", tileIndex: 2, returnTo: "manage", canManage: true })).toBe(PROFILES_MANAGE_KEY);
    expect(profilesEntryKey({ phase: "picker", tileIndex: 2, returnTo: "manage", canManage: false })).toBe(profileTileKey(2));
    expect(profilesEntryKey({ phase: "picker", tileIndex: 2 })).toBe(profileTileKey(2));
  });

  it("revient sur le bouton qui a ouvert la page quittée, sinon l'entrée de la liste", () => {
    const list = { view: "list" as const, canCreateGuest: true, canInvite: true, actionRows: [1] };
    expect(manageEntryKey({ ...list, returnFrom: "invite" })).toBe(MANAGE_INVITE_KEY);
    expect(manageEntryKey({ ...list, returnFrom: "guest" })).toBe(MANAGE_CREATE_KEY);
    // La famille est pleine depuis : « Créer un invité » n'est plus là, l'entrée habituelle.
    expect(manageEntryKey({ ...list, canCreateGuest: false, returnFrom: "guest" })).toBe(manageRowKey(1));
    expect(manageEntryKey({ ...list, returnFrom: null })).toBe(manageRowKey(1));
    // De retour d'une fiche : la ligne qui l'a ouverte, si elle s'ouvre encore.
    expect(manageEntryKey({ ...list, returnFrom: "profile", returnRow: 1 })).toBe(manageRowKey(1));
    expect(manageEntryKey({ ...list, returnFrom: "profile", returnRow: 3 })).toBe(manageRowKey(1));
  });

  it("entre dans une fiche par son premier geste, dans le code d'un invité par le milieu du pavé", () => {
    const list = { view: "profile" as const, canCreateGuest: true, canInvite: true, actionRows: [1] };
    expect(manageEntryKey({ ...list, sheetEntry: "manage:sheet:photo" })).toBe("manage:sheet:photo");
    expect(manageEntryKey({ ...list, sheetEntry: null })).toBe("status:anchor");
    expect(manageEntryKey({ ...list, view: "guestPin" })).toBe(pinDigitKey("5"));
  });
});

describe("la rangée des couleurs d'un invité", () => {
  it("entre par la couleur choisie", () => {
    expect(guestColorsEntryKey("green")).toBe("guest:color:green");
  });
});
