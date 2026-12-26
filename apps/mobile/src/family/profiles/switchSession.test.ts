import { describe, expect, it } from "vitest";
import { MOBILE_PROFILE_STAY_KEY, readMobileStay, type KeyValueStore, type PickedProfileDto, type PickerProfileDto } from "@tentacle-tv/shared";
import { commitMobilePick, endMobileProfileSession, forgetMobileStay, returnToAccountOffline } from "./switchSession";
import { listedPhotoToAdopt } from "./listedProfilePhoto";
import { readActiveProfile } from "./profileSessionCore";
import { fakeProfileGestures } from "./fakeProfileGestures";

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
  return { storage, serverUrl: SERVER, session: fakeProfileGestures(storage) };
}

describe("les bascules de session du mobile", () => {
  it("son propre profil depuis la session personnelle : rien ne bascule, le choix est retenu", async () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    expect(await commitMobilePick(SELF, deps(store))).toBe("stay");
    expect(store.dump().tentacle_token).toBe("perso");
    expect(readMobileStay(store.getItem(MOBILE_PROFILE_STAY_KEY), SERVER, "damien")).toEqual({ profileId: "damien", hasPin: true });
  });

  it("un autre profil : son jeton devient celui de l'app, la session du compte est mise de côté, l'app repart", async () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    expect(await commitMobilePick(ZOE, deps(store))).toBe("switched");
    expect(store.dump().tentacle_token).toBe("jeton-zoe");
    expect(readActiveProfile(store)).toMatchObject({ id: "zoe", kind: "guest" });
    expect(JSON.parse(store.dump().tentacle_account_session!).token).toBe("perso");
    // Le choix est gardé au nom du COMPTE de l'appareil, jamais du profil.
    expect(readMobileStay(store.getItem(MOBILE_PROFILE_STAY_KEY), SERVER, "damien")).toEqual({ profileId: "zoe", hasPin: false });
  });

  it("revenir à son profil depuis celui d'un autre : la session personnelle reprend", async () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    await commitMobilePick(ZOE, deps(store));
    expect(await commitMobilePick(SELF, deps(store))).toBe("switched");
    expect(store.dump().tentacle_token).toBe("perso");
    expect(readActiveProfile(store)).toBeNull();
    expect(store.dump().tentacle_account_session).toBeUndefined();
  });

  it("la session d'un profil prend fin : retour en coulisse au compte, jamais une déconnexion", async () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    await commitMobilePick(ZOE, deps(store));
    expect(await endMobileProfileSession(deps(store), "ended")).toBe(true);
    expect(store.dump().tentacle_token).toBe("perso");
    // Hors d'une session de profil, rien n'est fait.
    expect(await endMobileProfileSession(deps(store), "ended")).toBe(false);
  });

  it("« Changer de profil » oublie le choix retenu", async () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    await commitMobilePick(SELF, deps(store));
    forgetMobileStay({ storage: store, serverUrl: SERVER });
    expect(readMobileStay(store.getItem(MOBILE_PROFILE_STAY_KEY), SERVER, "damien")).toBeNull();
  });

  it("plus de connexion pendant un profil : retour au compte de l'appareil, le choix de « Qui regarde ? » intact", async () => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    await commitMobilePick(ZOE, deps(store));
    expect(await returnToAccountOffline(deps(store))).toBe("Damien");
    expect(store.dump().tentacle_token).toBe("perso");
    expect(readActiveProfile(store)).toBeNull();
    expect(store.dump().tentacle_account_session).toBeUndefined();
    // Rien n'est rouvert au nom du profil : le choix retenu suivra sa règle au prochain démarrage.
    expect(readMobileStay(store.getItem(MOBILE_PROFILE_STAY_KEY), SERVER, "damien")).toEqual({ profileId: "zoe", hasPin: false });
    // Déjà sur le compte : rien.
    expect(await returnToAccountOffline(deps(store))).toBeNull();
  });
});

describe("la photo d'un profil ouvert suit « Qui regarde ? »", () => {
  /** La liste du sélecteur, lue avec le jeton du compte : Damien et Zoé avec leurs étiquettes. */
  const listing = (zoeTag: string | null, damienTag: string | null = "d9") => ({
    profiles: [pickerProfile("damien", { kind: "owner", personal: true, imageTag: damienTag }), pickerProfile("zoe", { imageTag: zoeTag })],
  });
  const asZoe = async (tag: string | null) => {
    const store = memory({ tentacle_token: "perso", tentacle_user: DAMIEN });
    await commitMobilePick({ ...ZOE, profile: pickerProfile("zoe", { imageTag: tag }) } as PickedProfileDto, deps(store));
    return store;
  };

  it("changée, ajoutée ou retirée ailleurs : l'étiquette est à reprendre", async () => {
    expect(listedPhotoToAdopt(await asZoe("z1"), listing("z2"))).toEqual({ tag: "z2" });
    expect(listedPhotoToAdopt(await asZoe(null), listing("z1"))).toEqual({ tag: "z1" });
    expect(listedPhotoToAdopt(await asZoe("z1"), listing(null))).toEqual({ tag: null });
  });

  it("la même : rien à écrire (les extensions ne se rechargent pas) ; une seule des deux clés à jour : à reprendre", async () => {
    const store = await asZoe("z1");
    expect(listedPhotoToAdopt(store, listing("z1"))).toBeNull();
    store.setItem("tentacle_profile_session", JSON.stringify({ ...JSON.parse(store.getItem("tentacle_profile_session")!), imageTag: "z2" }));
    expect(listedPhotoToAdopt(store, listing("z2"))).toEqual({ tag: "z2" });
  });

  it("en session personnelle, rien : `/Users/Me` fait foi pour le compte", () => {
    expect(listedPhotoToAdopt(memory({ tentacle_token: "perso", tentacle_user: DAMIEN }), listing("z2", "d9"))).toBeNull();
  });

  it("un profil absent de la liste, une étiquette non dite ou une liste illisible ne disent rien", async () => {
    const store = await asZoe("z1");
    const unsaid = { ...pickerProfile("zoe"), imageTag: undefined } as unknown as PickerProfileDto;
    for (const read of [{ profiles: [pickerProfile("damien")] }, { profiles: [unsaid] }, undefined, { profiles: null } as unknown as { profiles: PickerProfileDto[] }]) {
      expect(listedPhotoToAdopt(store, read)).toBeNull();
    }
  });
});
