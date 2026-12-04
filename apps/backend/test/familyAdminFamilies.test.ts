/**
 * Les familles COMPOSÉES PAR L'ADMINISTRATION (1.50.0, `family.adminFamilies`), par les vraies
 * routes : composer (comptes, propriétaire, rôles) sans invitation, UNE famille par compte (refus
 * qui nomme le compte, rien d'écrit à demi), la limite et les interrupteurs de l'administration,
 * ce que voit ensuite un membre (sa famille, « Qui regarde ? »). Les appelants refusés et les
 * retouches : `familyAdminFamiliesGuard.test.ts`, `familyAdminMembers.test.ts`.
 */

import type { FastifyInstance } from "fastify";
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => {
  process.env.TENTACLE_SERVER_VERSION = "1.50.0";
  return {
    state: null as null | import("./familyMocks").HarnessState,
    fetch: null as null | ((input: string | URL, init?: RequestInit) => Promise<Response>),
  };
});
vi.mock("../src/services/configStore", async () => (await import("./familyMocks")).configStoreMock(() => h.state!));
vi.mock("../src/services/db", async () => (await import("./familyMocks")).dbMock(() => h.state!));
vi.mock("../src/services/wsManager", async () => (await import("./familyMocks")).wsManagerMock(() => h.state!));
vi.mock("../src/services/pushService", async () => (await import("./familyMocks")).pushServiceMock(() => h.state!));
vi.mock("../src/services/deviceSessions/deviceAuth", async () => (await import("./familyMocks")).deviceAuthMock());
vi.mock("../src/services/deviceSessions/gateway", async () => (await import("./familyMocks")).gatewayMock());

import { freshState } from "./familyMocks";
import { fakeJellyfinUsersFetch } from "./fakeJellyfinUsers";
import { IDS, resetCaches, seedUsers } from "./familyHarness";
import { buildPickerApp, pickerProfiles, sender } from "./familyPickerHarness";
import { isCapabilityDeclared } from "../src/serverCapabilities/declaredCapabilities";

let app: FastifyInstance;
let tokens: ReturnType<typeof seedUsers>;
let send: ReturnType<typeof sender>;

beforeAll(async () => {
  vi.stubGlobal("fetch", (input: string | URL, init?: RequestInit) => h.fetch!(input, init));
  app = await buildPickerApp();
  send = sender(app);
});
afterAll(async () => {
  await app.close();
  vi.unstubAllGlobals();
  delete process.env.TENTACLE_SERVER_VERSION;
});
beforeEach(() => {
  h.state = freshState();
  // Le défaut d'un vrai serveur : aucun compte ne fonde de famille de lui-même.
  h.state.config.set("family_default_create_family", "false");
  h.fetch = fakeJellyfinUsersFetch(h.state.jf);
  resetCaches();
  tokens = seedUsers(h.state);
});

const FAMILIES = "/api/admin/family/families";
const compose = (body: unknown, token = tokens.damien) => send("POST", FAMILIES, token, body);
const list = async () => (await send("GET", FAMILIES, tokens.damien)).json();
const overview = async (token: string) => (await send("GET", "/api/family", token)).json();
const rows = (table: string) => h.state!.db.data[table];
const kinds = (family: { profiles: Array<{ userId: string; kind: string }> }) => family.profiles.map((profile) => [profile.userId, profile.kind]);

describe("composer une famille — l'administration choisit les comptes, le propriétaire, les rôles", () => {
  it("ce serveur déclare la capacité, et ne connaît d'abord aucune famille", async () => {
    expect(isCapabilityDeclared("family.adminFamilies")).toBe(true);
    expect(await list()).toMatchObject({ v: 2, families: [], limits: { maxProfiles: 6, maxGuests: 3 }, switches: { families: true } });
  });

  it("sans invitation : les comptes sont membres aussitôt, avec leur rôle", async () => {
    const res = await compose({
      ownerUserId: IDS.lea,
      members: [{ userId: IDS.hugo, role: "parent" }, { userId: IDS.cache, createGuests: true }],
    });
    expect(res.statusCode).toBe(200);
    const family = res.json();
    expect(family.owner).toEqual({ userId: IDS.lea, name: "Léa" });
    expect(kinds(family)).toEqual([[IDS.lea, "owner"], [IDS.hugo, "member"], [IDS.cache, "member"]]);
    expect(family.profiles[1]).toMatchObject({ parent: true, rights: { createGuests: false } });
    expect(family.profiles[2]).toMatchObject({ parent: false, rights: { createGuests: true } });
    expect(family.pendingInvitations).toEqual([]);
    // Ni invitation, ni cloche, ni push : chaque compte relit sa famille.
    expect(rows("familyInvitation")).toHaveLength(0);
    expect(rows("notification")).toHaveLength(0);
    expect(h.state!.pushes).toHaveLength(0);
    const told = h.state!.socket.filter((entry) => entry.msg.type === "family:update").map((entry) => entry.userId);
    expect(new Set(told)).toEqual(new Set([IDS.lea, IDS.hugo, IDS.cache]));
    expect((await list()).families).toHaveLength(1);
  });

  it("le propriétaire choisi n'a pas besoin du droit de fonder une famille : l'administration décide", async () => {
    // Léa ne peut pas en fonder une d'elle-même…
    expect((await send("POST", "/api/family/invitations", tokens.lea, { userId: IDS.hugo })).json().code).toBe("family.create_family_denied");
    // … mais l'administration la place propriétaire, seule d'abord.
    expect((await compose({ ownerUserId: IDS.lea, members: [] })).statusCode).toBe(200);
    expect((await overview(tokens.lea)).family).toMatchObject({ role: "owner" });
  });

  it("chaque membre voit SA famille, son rôle, et « Qui regarde ? » sur le web comme sur le bureau", async () => {
    await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo, role: "parent" }] });
    const hugo = await overview(tokens.hugo);
    expect(hugo.family).toMatchObject({ role: "member", parent: true, owner: { userId: IDS.lea } });
    expect(hugo.account).toMatchObject({ hasPin: false, personalSession: true, canJoin: false });
    for (const platform of ["web", "desktop"] as const) {
      const picker = (await pickerProfiles(app, tokens.hugo, platform)).json();
      expect(picker.pickerRequired).toBe(true);
      expect(picker.profiles.map((profile: { userId: string }) => profile.userId)).toEqual([IDS.lea, IDS.hugo]);
    }
  });

  it("les invitations reçues par un compte placé sont closes : il ne rejoindra pas d'autre famille", async () => {
    h.state!.config.set("family_default_create_family", "true");
    const id = (await send("POST", "/api/family/invitations", tokens.damien, { userId: IDS.hugo })).json().id as string;
    await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }] });
    expect(rows("familyInvitation").find((row) => row.id === id)?.status).toBe("cancelled");
    expect((await send("POST", "/api/family/invitations/accept", tokens.hugo, { id })).statusCode).toBe(409);
  });

  it("le journal ne porte ni jeton ni nom de compte autre que celui de l'administrateur", async () => {
    const log = vi.spyOn(console, "log").mockImplementation(() => undefined);
    await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }] });
    const lines = log.mock.calls.map((call) => String(call[0])).filter((line) => line.startsWith("[family]"));
    log.mockRestore();
    expect(lines.some((line) => /Damien → famille \w+ composée : 1 propriétaire, 1 membre/.test(line))).toBe(true);
    for (const line of lines) {
      expect(line).not.toContain(tokens.damien);
      expect(line).not.toMatch(/Léa|Hugo/);
      expect(line).not.toContain(IDS.hugo);
    }
  });
});

describe("UNE famille par compte — tenue par la base, dite par un code", () => {
  it("un membre déjà dans une famille : tout le geste est refusé, et le refus le nomme", async () => {
    await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }] });
    const res = await compose({ ownerUserId: IDS.cache, members: [{ userId: IDS.hugo }] });
    expect(res.statusCode).toBe(409);
    expect(res.json()).toMatchObject({ code: "family.already_in_family", userId: IDS.hugo });
    expect(rows("family")).toHaveLength(1);
    expect(rows("familyMember").some((row) => row.userId === IDS.cache)).toBe(false);
  });

  it("un propriétaire déjà propriétaire ou membre ailleurs : refusé de même", async () => {
    await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }] });
    expect((await compose({ ownerUserId: IDS.lea, members: [] })).json()).toMatchObject({ code: "family.already_in_family", userId: IDS.lea });
    expect((await compose({ ownerUserId: IDS.hugo, members: [] })).json()).toMatchObject({ code: "family.already_in_family", userId: IDS.hugo });
    expect(rows("family")).toHaveLength(1);
  });

  it("une course que seule la base voit : ce qui venait d'être écrit est retiré", async () => {
    // Hugo entre dans une famille ENTRE le contrôle et l'écriture : le contrôle ne voit rien.
    await compose({ ownerUserId: IDS.cache, members: [{ userId: IDS.hugo }] });
    const members = h.state!.db.client.familyMember;
    const original = members.findMany;
    members.findMany = (async (args: Parameters<typeof original>[0]) =>
      args?.where && "userId" in args.where && !("kind" in args.where) ? [] : original(args)) as typeof original;
    const res = await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }] });
    members.findMany = original;
    expect(res.json()).toMatchObject({ code: "family.already_in_family", userId: IDS.hugo });
    // Ni la famille de Léa, ni sa ligne de propriétaire ne restent.
    expect(rows("family")).toHaveLength(1);
    expect(rows("familyMember").some((row) => row.userId === IDS.lea)).toBe(false);
    expect((await overview(tokens.lea)).family).toBeNull();
  });

  it("comptes qui ne se placent pas : inconnu, désactivé, invité, démonstration, listé deux fois", async () => {
    const refusal = async (body: unknown) => (await compose(body)).json();
    expect(await refusal({ ownerUserId: "ab".repeat(16), members: [] })).toMatchObject({ code: "family.candidate_invalid" });
    expect(await refusal({ ownerUserId: IDS.lea, members: [{ userId: IDS.coupe }] })).toMatchObject({ code: "family.candidate_invalid", userId: IDS.coupe });
    expect(await refusal({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }, { userId: IDS.hugo }] })).toMatchObject({ code: "family.candidate_invalid", userId: IDS.hugo });
    expect(await refusal({ ownerUserId: IDS.lea, members: [{ userId: IDS.lea }] })).toMatchObject({ code: "family.candidate_invalid", userId: IDS.lea });
    await h.state!.db.client.provisioningCode.create({ data: { code: "X".repeat(12), jellyfinUserId: IDS.demo, username: "Demo" } });
    resetCaches();
    expect(await refusal({ ownerUserId: IDS.lea, members: [{ userId: IDS.demo }] })).toMatchObject({ code: "family.candidate_invalid", userId: IDS.demo });
    // Un invité de la Famille (celui de Damien) ne se place nulle part.
    h.state!.config.set("family_default_create_family", "true");
    const zoe = (await send("POST", "/api/family/guests", tokens.damien, { name: "Zoé", color: "teal" })).json().userId as string;
    expect(await refusal({ ownerUserId: IDS.lea, members: [{ userId: zoe }] })).toMatchObject({ code: "family.candidate_invalid" });
    expect(rows("family")).toHaveLength(1);
    expect((await compose({ ownerUserId: IDS.lea, members: "x" })).json().code).toBe("family.invalid_input");
  });

  it("la limite de profils de l'administration vaut aussi pour elle", async () => {
    await send("PUT", "/api/admin/family", tokens.damien, { maxProfiles: 2 });
    const res = await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }, { userId: IDS.cache }] });
    expect(res.statusCode).toBe(409);
    expect(res.json().code).toBe("family.full");
    expect(rows("family")).toHaveLength(0);
    expect((await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }] })).statusCode).toBe(200);
  });

  it("« Familles » coupé : rien ne se compose ; « Profils invités » coupé : le droit d'en créer ne se donne pas", async () => {
    await send("PUT", "/api/admin/family", tokens.damien, { guests: false });
    expect((await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo, createGuests: true }] })).json().code).toBe("family.guests_disabled");
    await send("PUT", "/api/admin/family", tokens.damien, { families: false });
    expect((await compose({ ownerUserId: IDS.lea, members: [] })).json().code).toBe("family.disabled");
    expect(rows("family")).toHaveLength(0);
  });
});

describe("les comptes que l'administration peut placer", () => {
  const candidates = async (q = "") => (await send("GET", `${FAMILIES}/candidates?q=${encodeURIComponent(q)}`, tokens.damien)).json();

  it("tous les comptes actifs, cachés compris ; jamais un désactivé ni un invité ; les placés disent leur famille", async () => {
    const created = (await compose({ ownerUserId: IDS.lea, members: [{ userId: IDS.hugo }] })).json();
    h.state!.config.set("family_default_create_family", "true");
    const zoe = (await send("POST", "/api/family/guests", tokens.lea, { name: "Zoé", color: "teal" })).json().userId as string;
    const found = await candidates();
    const ids = found.map((entry: { userId: string }) => entry.userId);
    expect(ids).toEqual(expect.arrayContaining([IDS.damien, IDS.lea, IDS.hugo, IDS.cache, IDS.demo]));
    expect(ids).not.toContain(IDS.coupe);
    expect(ids).not.toContain(zoe);
    const byId = new Map(found.map((entry: { userId: string }) => [entry.userId, entry]));
    expect(byId.get(IDS.lea)).toMatchObject({ family: { id: created.id, role: "owner", ownerName: "Léa" } });
    expect(byId.get(IDS.hugo)).toMatchObject({ family: { id: created.id, role: "member", ownerName: "Léa" } });
    expect(byId.get(IDS.damien)).toMatchObject({ family: null, isAdministrator: true });
    // Les libres d'abord.
    expect(found.findIndex((entry: { family: unknown }) => entry.family !== null)).toBe(found.length - 2);
  });

  it("affinés par la saisie, accents et casse indifférents", async () => {
    expect((await candidates("lea")).map((entry: { name: string }) => entry.name)).toEqual(["Léa"]);
    expect(await candidates("zzz")).toEqual([]);
  });
});
