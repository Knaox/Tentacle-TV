import { describe, expect, it } from "vitest";
import { ADMIN_COMPOSE_EMPTY, adminComposeBody, adminComposeIssue, adminFamilyRefusalText, adminComposeSetMember, adminComposeSetOwner, adminComposeToggle } from "./familyAdminCompose";

describe("composer une famille — le brouillon de l'écran", () => {
  it("le premier compte coché est propriétaire ; décoché, la main passe au suivant", () => {
    let draft = adminComposeToggle(ADMIN_COMPOSE_EMPTY, "a");
    draft = adminComposeToggle(draft, "b");
    expect(draft.ownerId).toBe("a");
    draft = adminComposeToggle(draft, "a");
    expect(draft).toEqual({ picked: [{ userId: "b", role: "member", createGuests: false }], ownerId: "b" });
    expect(adminComposeToggle(draft, "b")).toEqual(ADMIN_COMPOSE_EMPTY);
  });

  it("on ne désigne propriétaire qu'un compte coché", () => {
    const draft = adminComposeToggle(adminComposeToggle(ADMIN_COMPOSE_EMPTY, "a"), "b");
    expect(adminComposeSetOwner(draft, "b").ownerId).toBe("b");
    expect(adminComposeSetOwner(draft, "z").ownerId).toBe("a");
  });

  it("le corps : le propriétaire à part, les autres avec leur rôle et leur droit", () => {
    let draft = adminComposeToggle(adminComposeToggle(adminComposeToggle(ADMIN_COMPOSE_EMPTY, "a"), "b"), "c");
    draft = adminComposeSetMember(adminComposeSetOwner(draft, "b"), "c", { role: "parent", createGuests: true });
    expect(adminComposeBody(draft)).toEqual({
      ownerUserId: "b",
      members: [{ userId: "a", role: "member", createGuests: false }, { userId: "c", role: "parent", createGuests: true }],
    });
    expect(adminComposeBody(ADMIN_COMPOSE_EMPTY)).toBeNull();
  });

  it("ce qui empêche d'envoyer : rien de coché, trop de profils", () => {
    expect(adminComposeIssue(ADMIN_COMPOSE_EMPTY, 6)).toBe("empty");
    const three = adminComposeToggle(adminComposeToggle(adminComposeToggle(ADMIN_COMPOSE_EMPTY, "a"), "b"), "c");
    expect(adminComposeIssue(three, 2)).toBe("tooMany");
    expect(adminComposeIssue(three, 3)).toBeNull();
    expect(adminComposeIssue({ ...three, ownerId: null }, 6)).toBe("pickOwner");
  });

  it("un refus : son texte, et le compte qu'il nomme ; un code inconnu reste générique", () => {
    expect(adminFamilyRefusalText({ code: "family.already_in_family", message: "", userId: "u" })).toEqual({ key: "error_already_in_family", userId: "u" });
    expect(adminFamilyRefusalText({ code: "family.pin_locked", message: "" })).toEqual({ key: "error_generic", userId: null });
    expect(adminFamilyRefusalText(null)).toEqual({ key: "error_generic", userId: null });
  });
});
