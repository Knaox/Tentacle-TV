import { describe, expect, it } from "vitest";
import { MOBILE_PROFILE_STAY_KEY, readMobileStay, type KeyValueStore, type PickedProfileDto, type PickerProfileDto } from "@tentacle-tv/shared";
import { commitMobilePick, endMobileProfileSession, forgetMobileStay, returnToAccountOffline } from "./switchSession";
import { adoptListedProfilePhoto } from "./listedProfilePhoto";
import { readActiveProfile } from "./profileSessionCore";
import { subscribeStoredUser } from "../../auth/storedUser";

function memory(initial: Record<string, string> = {}): KeyValueStore & { dump(): Record<string, string> } {
  const map = new Map(Object.entries(initial));
  return {
    getItem: (key) => map.get(key) ?? null,
    setItem: (key, value) => void map.set(key, value),
    removeItem: (key) => void map.delete(key),
    dump: () => Object.fromEntries(map),
  };
}

const SERVER = "https://tv.exemple.fr";
const DAMIEN = JSON.stringify({ Id: "damien", Name: "Damien", Policy: { IsAdministrator: true } });

function pickerProfile(userId: string, extra: Partial<PickerProfileDto> = {}): PickerProfileDto {
  return { userId, kind: "guest", name: userId, color: "teal", hasPin: false, imageTag: null, lockedUntil: null, createdBy: "damien", personal: false, ...extra };
}

const ZOE: PickedProfileDto = { personal: false, token: "jeton-zoe", user: { id: "zoe", name: "Zoé" }, profile: pickerProfile("zoe") };
const SELF: PickedProfileDto = { personal: true, profile: pickerProfile("damien", { kind: "owner", personal: true, hasPin: true, createdBy: null }) };

function deps(storage: KeyValueStore) {
  let cleared = 0;
  return { storage, serverUrl: SERVER, clearCache: () => void (cleared += 1), cleared: () => cleared };
}

describe("les bascules de session du mobile", () => {
  it("son propre profil depuis la session personnelle : rien ne bascule, le choix est retenu", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    const d = deps(store);
    expect(commitMobilePick(SELF, d)).toBe("stay");
    expect(d.cleared()).toBe(0);
    expect(store.dump().tentacle_token).toBe("perso");
    expect(readMobileStay(store.getItem(MOBILE_PROFILE_STAY_KEY), SERVER, "damien")).toEqual({ profileId: "damien", hasPin: true });
  });

  it("un autre profil : son jeton devient celui de l'app, la session du compte est mise de côté, l'app repart", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    const d = deps(store);
    expect(commitMobilePick(ZOE, d)).toBe("switched");
    expect(store.dump().tentacle_token).toBe("jeton-zoe");
    expect(readActiveProfile(store)).toMatchObject({ id: "zoe", kind: "guest" });
    expect(JSON.parse(store.dump().tentacle_account_session!).token).toBe("perso");
    expect(d.cleared()).toBe(1);
    // Le choix est gardé au nom du COMPTE de l'appareil, jamais du profil.
    expect(readMobileStay(store.getItem(MOBILE_PROFILE_STAY_KEY), SERVER, "damien")).toEqual({ profileId: "zoe", hasPin: false });
  });

  it("la réserve du compte perd `Configuration` (trousseau borné), jamais `Policy`", () => {
    const big = JSON.stringify({ Id: "damien", Name: "Damien", Policy: { IsAdministrator: true }, Configuration: { OrderedViews: ["x".repeat(3000)] } });
    const store = memory({ tentacle_token: "perso", tentacle_user: big });
    commitMobilePick(ZOE, deps(store));
    const stash = JSON.parse(store.dump().tentacle_account_session!);
    expect(JSON.parse(stash.user)).toEqual({ Id: "damien", Name: "Damien", Policy: { IsAdministrator: true } });
    expect(store.dump().tentacle_account_session!.length).toBeLessThan(2048);
  });

  it("ceux qui affichent le compte stocké (la puce de l'en-tête, déjà montée) sont prévenus de la bascule", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    let calls = 0;
    const stop = subscribeStoredUser(() => void (calls += 1));
    commitMobilePick(ZOE, deps(store));
    stop();
    expect(calls).toBeGreaterThan(0);
    expect(JSON.parse(store.dump().tentacle_user!).Id).toBe("zoe");
  });

  it("revenir à son profil depuis celui d'un autre : la session personnelle reprend", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(ZOE, deps(store));
    expect(commitMobilePick(SELF, deps(store))).toBe("switched");
    expect(store.dump().tentacle_token).toBe("perso");
    expect(readActiveProfile(store)).toBeNull();
    expect(store.dump().tentacle_account_session).toBeUndefined();
  });

  it("la session d'un profil prend fin : retour en coulisse au compte, jamais une déconnexion", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(ZOE, deps(store));
    expect(endMobileProfileSession(deps(store), "ended")).toBe(true);
    expect(store.dump().tentacle_token).toBe("perso");
    // Hors d'une session de profil, rien n'est fait.
    expect(endMobileProfileSession(deps(store), "ended")).toBe(false);
  });

  it("le temps réel suit chaque bascule, au jeton de la NOUVELLE session (Watch Together, socket)", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    const followed: (string | null)[] = [];
    const follow = { followSession: (token: string | null) => void followed.push(token) };
    commitMobilePick(SELF, { ...deps(store), ...follow }); // rien ne bascule : rien ne suit
    commitMobilePick(ZOE, { ...deps(store), ...follow });
    commitMobilePick(SELF, { ...deps(store), ...follow });
    commitMobilePick(ZOE, { ...deps(store), ...follow });
    endMobileProfileSession({ ...deps(store), ...follow }, "ended");
    expect(followed).toEqual(["jeton-zoe", "perso", "jeton-zoe", "perso"]);
  });

  it("« Changer de profil » oublie le choix retenu", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(SELF, deps(store));
    forgetMobileStay({ storage: store, serverUrl: SERVER });
    expect(readMobileStay(store.getItem(MOBILE_PROFILE_STAY_KEY), SERVER, "damien")).toBeNull();
  });

  it("plus de connexion pendant un profil : retour au compte de l'appareil, le choix de « Qui regarde ? » intact", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(ZOE, deps(store));
    const d = deps(store);
    expect(returnToAccountOffline(d)).toBe("Damien");
    expect(store.dump().tentacle_token).toBe("perso");
    expect(readActiveProfile(store)).toBeNull();
    expect(store.dump().tentacle_account_session).toBeUndefined();
    expect(d.cleared()).toBe(1);
    // Rien n'est rouvert au nom du profil : le choix retenu suivra sa règle au prochain démarrage.
    expect(readMobileStay(store.getItem(MOBILE_PROFILE_STAY_KEY), SERVER, "damien")).toEqual({ profileId: "zoe", hasPin: false });
    // Déjà sur le compte : rien.
    expect(returnToAccountOffline(deps(store))).toBeNull();
  });
});

describe("la photo d'un profil ouvert suit « Qui regarde ? »", () => {
  /** La liste du sélecteur, lue avec le jeton du compte : Damien et Zoé avec leurs étiquettes. */
  const listing = (zoeTag: string | null, damienTag: string | null = "d9") => ({
    profiles: [pickerProfile("damien", { kind: "owner", personal: true, imageTag: damienTag }), pickerProfile("zoe", { imageTag: zoeTag })],
  });
  const zoeWithPhoto = (tag: string | null): PickedProfileDto => ({ ...ZOE, profile: pickerProfile("zoe", { imageTag: tag }) });
  const storedTag = (store: KeyValueStore) => JSON.parse(store.getItem("tentacle_user")!).PrimaryImageTag;

  it("une photo changée ailleurs remplace l'étiquette figée au choix du profil, marque comprise, et l'écran est prévenu", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(zoeWithPhoto("z1"), deps(store));
    let calls = 0;
    const stop = subscribeStoredUser(() => void (calls += 1));
    expect(adoptListedProfilePhoto(store, listing("z2"))).toBe(true);
    stop();
    expect(storedTag(store)).toBe("z2");
    expect(readActiveProfile(store)?.imageTag).toBe("z2");
    expect(calls).toBeGreaterThan(0);
    // Le compte mis de côté n'est pas touché.
    expect(JSON.parse(JSON.parse(store.dump().tentacle_account_session!).user).Id).toBe("damien");
  });

  it("une photo ajoutée après le choix du profil apparaît", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(zoeWithPhoto(null), deps(store));
    expect(storedTag(store)).toBeUndefined();
    expect(adoptListedProfilePhoto(store, listing("z1"))).toBe(true);
    expect(storedTag(store)).toBe("z1");
  });

  it("une photo retirée disparaît : l'étiquette s'efface du compte stocké et de la marque", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(zoeWithPhoto("z1"), deps(store));
    expect(adoptListedProfilePhoto(store, listing(null))).toBe(true);
    const user = JSON.parse(store.getItem("tentacle_user")!);
    expect(user).not.toHaveProperty("PrimaryImageTag");
    expect(user.Policy).toEqual({ IsAdministrator: false });
    expect(readActiveProfile(store)?.imageTag).toBeNull();
  });

  it("la même étiquette n'écrit rien et ne prévient personne (les extensions ne se rechargent pas)", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(zoeWithPhoto("z1"), deps(store));
    const before = store.dump();
    let calls = 0;
    const stop = subscribeStoredUser(() => void (calls += 1));
    expect(adoptListedProfilePhoto(store, listing("z1"))).toBe(false);
    stop();
    expect(store.dump()).toEqual(before);
    expect(calls).toBe(0);
  });

  it("une marque déjà à jour (photo posée sur l'appareil) : le compte stocké suit quand même, et l'écran est prévenu", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(zoeWithPhoto("z1"), deps(store));
    store.setItem("tentacle_profile_session", JSON.stringify({ ...JSON.parse(store.getItem("tentacle_profile_session")!), imageTag: "z2" }));
    let calls = 0;
    const stop = subscribeStoredUser(() => void (calls += 1));
    expect(adoptListedProfilePhoto(store, listing("z2"))).toBe(true);
    stop();
    expect(storedTag(store)).toBe("z2");
    expect(calls).toBe(1);
  });

  it("en session personnelle, rien : `/Users/Me` fait foi pour le compte", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    expect(adoptListedProfilePhoto(store, listing("z2", "d9"))).toBe(false);
    expect(store.getItem("tentacle_user")).toBe(DAMIEN);
  });

  it("un profil absent de la liste, une étiquette non dite ou une liste illisible ne touchent à rien", () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    commitMobilePick(zoeWithPhoto("z1"), deps(store));
    const before = store.dump();
    expect(adoptListedProfilePhoto(store, { profiles: [pickerProfile("damien", { kind: "owner", personal: true })] })).toBe(false);
    const unsaid = { ...pickerProfile("zoe"), imageTag: undefined } as unknown as PickerProfileDto;
    expect(adoptListedProfilePhoto(store, { profiles: [unsaid] })).toBe(false);
    expect(adoptListedProfilePhoto(store, undefined)).toBe(false);
    expect(adoptListedProfilePhoto(store, { profiles: null } as unknown as { profiles: PickerProfileDto[] })).toBe(false);
    expect(store.dump()).toEqual(before);
  });
});
