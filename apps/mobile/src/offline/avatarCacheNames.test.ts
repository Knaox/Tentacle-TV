import { describe, expect, it } from "vitest";
import { avatarFileName, isAvatarFileOf } from "./avatarCacheNames";

const USER_ID = "b52628a704304f06a682f6037183b976";

describe("les noms de la copie locale de la photo", () => {
  it("une copie porte l'étiquette de sa photo : une photo changée n'a pas le même nom", () => {
    expect(avatarFileName(USER_ID, "a1")).toBe(`${USER_ID}-a1.jpg`);
    expect(avatarFileName(USER_ID, "b2")).not.toBe(avatarFileName(USER_ID, "a1"));
  });

  it("aucun nom sans photo, ni pour un identifiant ou une étiquette sans caractère sûr", () => {
    expect(avatarFileName(USER_ID, null)).toBeNull();
    expect(avatarFileName(USER_ID, undefined)).toBeNull();
    expect(avatarFileName(USER_ID, "")).toBeNull();
    expect(avatarFileName(USER_ID, "/..")).toBeNull();
    expect(avatarFileName("../", "a1")).toBeNull();
  });

  it("le nom ne garde que des caractères sûrs : rien ne sort du dossier", () => {
    expect(avatarFileName("a/b", "../t 1")).toBe("ab-t1.jpg");
  });

  it("le ménage reconnaît les copies du compte, leurs restes et la copie d'avant, jamais celles d'un autre", () => {
    expect(isAvatarFileOf(`${USER_ID}-a1.jpg`, USER_ID)).toBe(true);
    expect(isAvatarFileOf(`${USER_ID}-a1.jpg.part`, USER_ID)).toBe(true);
    expect(isAvatarFileOf(`${USER_ID}.jpg`, USER_ID)).toBe(true);
    expect(isAvatarFileOf(`${USER_ID}.jpg.part`, USER_ID)).toBe(true);
    // Un compte dont l'identifiant commence pareil reste à part.
    expect(isAvatarFileOf("abcd-a1.jpg", "abc")).toBe(false);
    expect(isAvatarFileOf("abcd.jpg", "abc")).toBe(false);
    expect(isAvatarFileOf("autre-a1.jpg", USER_ID)).toBe(false);
    expect(isAvatarFileOf("-a1.jpg", "/")).toBe(false);
  });
});
