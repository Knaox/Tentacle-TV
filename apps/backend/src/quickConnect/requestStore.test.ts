import { describe, expect, it, vi } from "vitest";
import { MAX_PENDING, MAX_PER_CLIENT, RequestStore, verifierOf, type Approval, type RequestInput } from "./requestStore";

const input = (index: number, patch: Partial<RequestInput> = {}): RequestInput => ({
  kind: "tv",
  deviceName: `TV ${index}`,
  verifier: verifierOf(`secret-${index}`),
  origin: "local",
  via: "server",
  clientBucket: `client-${index}`,
  ...patch,
});

const approval = (discard = vi.fn(async () => undefined)): Approval => ({
  userId: "u1",
  username: "Léa",
  deliver: async () => ({ session: "device", token: "t", user: { id: "u1", name: "Léa" } }),
  discard,
});

describe("le magasin des demandes de connexion rapide", () => {
  it("tire six chiffres, uniques, et retrouve la demande par son code comme par son empreinte", () => {
    const store = new RequestStore();
    const codes = new Set<string>();
    for (let index = 0; index < 50; index += 1) {
      const created = store.create(input(index));
      expect(created?.code).toMatch(/^[0-9]{6}$/);
      codes.add(created!.code);
    }
    expect(codes.size).toBe(50);
    const first = store.findByVerifier(verifierOf("secret-0"))!;
    expect(store.findByCode(first.code)?.id).toBe(first.id);
    expect(store.findById(first.id)?.deviceName).toBe("TV 0");
  });

  it("l'empreinte est celle de PKCE : base64url de SHA-256, 43 caractères", () => {
    expect(verifierOf("abc")).toBe("ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0");
  });

  it("plafonne par adresse et en tout", () => {
    const store = new RequestStore();
    for (let index = 0; index < MAX_PER_CLIENT; index += 1) expect(store.create(input(index, { clientBucket: "meme" }))).not.toBeNull();
    expect(store.create(input(99, { clientBucket: "meme" }))).toBeNull();
    const full = new RequestStore();
    for (let index = 0; index < MAX_PENDING; index += 1) expect(full.create(input(index))).not.toBeNull();
    expect(full.create(input(MAX_PENDING + 1))).toBeNull();
  });

  it("une demande refaite avec la même empreinte remplace la précédente", () => {
    const store = new RequestStore();
    const first = store.create(input(1))!;
    const second = store.create(input(1))!;
    expect(store.size()).toBe(1);
    expect(store.findById(first.id)).toBeUndefined();
    expect(store.findByVerifier(first.verifier)?.id).toBe(second.id);
  });

  it("expire au bout de cinq minutes ; validée, l'appareil a deux minutes pour venir", () => {
    let now = 1_000_000;
    const store = new RequestStore(() => now);
    const waiting = store.create(input(1))!;
    const approved = store.create(input(2))!;
    now += 299_000;
    expect(store.findById(waiting.id)).toBeDefined();
    const discard = vi.fn(async () => undefined);
    expect(store.approve(approved.id, approval(discard))?.state).toBe("approved");
    now += 2_000;
    expect(store.findById(waiting.id)).toBeUndefined();
    expect(store.findById(approved.id)).toBeDefined();
    now += 119_000;
    expect(store.findById(approved.id)).toBeUndefined();
    // Jamais retirée : ce que la validation avait préparé est défait.
    expect(discard).toHaveBeenCalledTimes(1);
  });

  it("ne valide ni ne refuse deux fois ; un refus se lit puis disparaît", () => {
    let now = 0;
    const store = new RequestStore(() => now);
    const request = store.create(input(1))!;
    expect(store.approve(request.id, approval())).not.toBeNull();
    expect(store.approve(request.id, approval())).toBeNull();
    expect(store.deny(request.id)).toBeNull();
    const refused = store.create(input(2))!;
    expect(store.deny(refused.id)?.state).toBe("denied");
    now += 61_000;
    expect(store.findById(refused.id)).toBeUndefined();
  });

  it("un code du relais déjà gardé n'est pas pris deux fois", () => {
    const store = new RequestStore();
    expect(store.create(input(1, { via: "relay", code: "ABCDEFGH" }))?.code).toBe("ABCDEFGH");
    expect(store.create(input(2, { via: "relay", code: "ABCDEFGH" }))).toBeNull();
  });
});
