import { describe, expect, it } from "vitest";
import { avatarFileName } from "./avatarCacheNames";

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
});
