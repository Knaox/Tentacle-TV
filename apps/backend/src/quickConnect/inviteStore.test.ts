import { describe, expect, it } from "vitest";
import { InviteStore, MAX_INVITES, MAX_INVITES_PER_ACCOUNT } from "./inviteStore";

describe("le magasin des invitations", () => {
  it("chaque code est libre, chaque témoin est neuf", () => {
    const store = new InviteStore();
    const opened = Array.from({ length: 50 }, (_, index) => store.open(`compte-${index}`)!);
    expect(new Set(opened.map((invite) => invite.code)).size).toBe(50);
    expect(new Set(opened.map((invite) => invite.pass)).size).toBe(50);
    for (const invite of opened) expect(invite.pass).toMatch(/^[A-Za-z0-9_-]{22}$/);
  });

  it("trois au plus par compte : la plus ancienne s'efface, celles des autres restent", () => {
    const store = new InviteStore();
    const other = store.open("autre")!;
    const mine = Array.from({ length: MAX_INVITES_PER_ACCOUNT + 1 }, () => store.open("moi")!);
    expect(store.findByCode(mine[0].code)).toBeUndefined();
    for (const invite of mine.slice(1)) expect(store.findMine(invite.id, "moi")?.code).toBe(invite.code);
    expect(store.findByCode(other.code)?.id).toBe(other.id);
  });

  it("un code ne se prend qu'une fois, et n'appartient qu'à son compte", () => {
    const store = new InviteStore();
    const invite = store.open("moi")!;
    expect(store.findMine(invite.id, "autre")).toBeUndefined();
    expect(store.take(invite.id, "demande-1", 0)).toBe(true);
    expect(store.take(invite.id, "demande-2", 0)).toBe(false);
    expect(store.findByCode(invite.code)?.requestId).toBe("demande-1");
  });

  it("plafonné, et vidé de lui-même", () => {
    let now = 1_000;
    const store = new InviteStore(() => now);
    for (let index = 0; index < MAX_INVITES; index += 1) expect(store.open(`compte-${index}`)).not.toBeNull();
    expect(store.open("un de trop")).toBeNull();
    now += 180_000;
    expect(store.open("un de trop")).not.toBeNull();
    expect(store.size()).toBe(1);
  });
});
