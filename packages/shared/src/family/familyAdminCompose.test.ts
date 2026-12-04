import { describe, expect, it } from "vitest";
import { EMPTY_DRAFT, composeBody, draftIssue, refusalText, setMemberDraft, setOwner, togglePicked } from "./composeModel";

describe("composer une famille — le brouillon de l'écran", () => {
  it("le premier compte coché est propriétaire ; décoché, la main passe au suivant", () => {
    let draft = togglePicked(EMPTY_DRAFT, "a");
    draft = togglePicked(draft, "b");
    expect(draft.ownerId).toBe("a");
    draft = togglePicked(draft, "a");
    expect(draft).toEqual({ picked: [{ userId: "b", role: "member", createGuests: false }], ownerId: "b" });
    expect(togglePicked(draft, "b")).toEqual(EMPTY_DRAFT);
  });

  it("on ne désigne propriétaire qu'un compte coché", () => {
    const draft = togglePicked(togglePicked(EMPTY_DRAFT, "a"), "b");
    expect(setOwner(draft, "b").ownerId).toBe("b");
    expect(setOwner(draft, "z").ownerId).toBe("a");
  });

  it("le corps : le propriétaire à part, les autres avec leur rôle et leur droit", () => {
    let draft = togglePicked(togglePicked(togglePicked(EMPTY_DRAFT, "a"), "b"), "c");
    draft = setMemberDraft(setOwner(draft, "b"), "c", { role: "parent", createGuests: true });
    expect(composeBody(draft)).toEqual({
      ownerUserId: "b",
      members: [{ userId: "a", role: "member", createGuests: false }, { userId: "c", role: "parent", createGuests: true }],
    });
    expect(composeBody(EMPTY_DRAFT)).toBeNull();
  });

  it("ce qui empêche d'envoyer : rien de coché, trop de profils", () => {
    expect(draftIssue(EMPTY_DRAFT, 6)).toBe("empty");
    const three = togglePicked(togglePicked(togglePicked(EMPTY_DRAFT, "a"), "b"), "c");
    expect(draftIssue(three, 2)).toBe("tooMany");
    expect(draftIssue(three, 3)).toBeNull();
    expect(draftIssue({ ...three, ownerId: null }, 6)).toBe("pickOwner");
  });

  it("un refus : son texte, et le compte qu'il nomme ; un code inconnu reste générique", () => {
    expect(refusalText({ code: "family.already_in_family", message: "", userId: "u" })).toEqual({ key: "error_already_in_family", userId: "u" });
    expect(refusalText({ code: "family.pin_locked", message: "" })).toEqual({ key: "error_generic", userId: null });
    expect(refusalText(null)).toEqual({ key: "error_generic", userId: null });
  });
});
