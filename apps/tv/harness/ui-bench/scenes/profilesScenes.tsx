import {
  AVATAR_GALLERY_LATER_KEY,
  GUEST_CREATE_KEY,
  GUEST_NAME_KEY,
  INVITE_SEARCH_KEY,
  MANAGE_CREATE_KEY,
  PIN_ERASE_KEY,
  PROFILES_BACK_KEY,
  PROFILES_MANAGE_KEY,
  PROFILES_STAY_KEY,
  avatarTileKey,
  guestColorKey,
  inviteCandidateKey,
  manageRowKey,
  manageSheetKey,
  parentalAgeOptionKey,
  parentalLibraryRowKey,
  pinDigitKey,
  profileTileKey,
} from "@tentacle-tv/tv-core";
import { AvatarGalleryView } from "../../../src/redesign/screens/avatars/AvatarGalleryView";
import { ParentalView } from "../../../src/redesign/screens/parental/ParentalView";
import { ManageProfilesView, type ManageViewModel } from "../../../src/redesign/screens/profiles/ManageProfilesView";
import { ProfilesView, type ProfilesViewModel } from "../../../src/redesign/screens/profiles/ProfilesView";
import { benchProfiles, gallery, invite, manageList, manageSheet, parental, picker, pinPad } from "../data/profilesModels";
import { demoImage } from "../data/demo/demoData";
import type { BenchScene } from "./types";

/**
 * La Famille sur la TV : « Qui regarde ? » (d'un à six profils, l'entrée, un
 * refus), le pavé du code PIN, « Gérer les profils » et ses pages, le contrôle
 * parental, la galerie des avatars.
 */

const profiles = (id: string, label: string, model: () => ProfilesViewModel, focusKeys: string[]): BenchScene => ({
  id: `profils/${id}`,
  group: "Profils",
  label,
  focusKeys,
  settleMs: 1300,
  render: () => <ProfilesView model={model()} />,
});

const manage = (id: string, label: string, model: () => ManageViewModel, focusKeys: string[]): BenchScene => ({
  id: `gerer/${id}`,
  group: "Gérer les profils",
  label,
  focusKeys,
  settleMs: 1300,
  render: () => <ManageProfilesView model={model()} />,
});

/** Des images un peu plus lourdes que la photo de 1080 que l'app demande à Jellyfin (`AVATAR_SOURCE_PX`) ; les personnages du banc n'en font que 512. */
const PHOTOS = ["cam3", "spring", "cosmos", "cosmos2", "tos", "sprite"];

export const PROFILES_SCENES: BenchScene[] = [
  profiles("cinq", "Qui regarde ? — cinq profils", () => picker(5), [profileTileKey(0), profileTileKey(2), profileTileKey(3), PROFILES_STAY_KEY, PROFILES_MANAGE_KEY]),
  profiles("un", "Qui regarde ? — un seul profil", () => picker(1), [profileTileKey(0)]),
  profiles("deux", "Qui regarde ? — deux profils", () => picker(2, { remember: true }), [profileTileKey(1)]),
  profiles("six", "Qui regarde ? — six profils, un nom long, un refus", () => picker(6, { notice: "Ce profil n'est plus disponible sur cette TV." }), [profileTileKey(5), profileTileKey(4)]),
  profiles("nom-tres-long", "Qui regarde ? — un prénom très long, désigné puis non", () => picker(6, { profiles: [...benchProfiles().slice(0, 5), { ...benchProfiles()[5], name: "Marie-Antoinette de Saint-Exupéry" }] }), [profileTileKey(5), profileTileKey(0)]),
  profiles("photos", "Qui regarde ? — six vraies photos, en grand : le pire cas du rendu", () => picker(6, { profiles: benchProfiles().map((profile, index) => ({ ...profile, avatarUri: demoImage(PHOTOS[index]) })) }), [profileTileKey(0), profileTileKey(3)]),
  profiles("haut", "Qui regarde ? — le focus en haut", () => picker(5, { entry: null }), [PROFILES_MANAGE_KEY, PROFILES_STAY_KEY]),
  profiles("retenu", "Qui regarde ? — « Ne plus proposer » est coché", () => picker(5, { remember: true }), [profileTileKey(0)]),
  profiles("direct", "Sans serveur — deux comptes Jellyfin, l'un à reconnecter", () => picker(2, { lead: "addAccount", profiles: benchProfiles().slice(0, 2).map((profile, index) => (index === 1 ? { ...profile, hasPin: false, guest: false, note: "Se reconnecter" } : profile)) }), [profileTileKey(1), PROFILES_MANAGE_KEY]),
  profiles("direct-seul", "Sans serveur — un seul compte, rien à retenir", () => picker(1, { lead: "addAccount", remember: null, entry: null }), [PROFILES_MANAGE_KEY]),
  profiles("entree", "L'entrée dans un profil", () => picker(5, { entering: { index: 1, label: "Ouverture de Malo…" } }), [profileTileKey(1)]),
  profiles("code", "Code PIN — la saisie", () => ({ kind: "pin", pad: pinPad() }), [pinDigitKey("5"), PIN_ERASE_KEY]),
  profiles("code-faux", "Code PIN — un code faux", () => ({ kind: "pin", pad: pinPad({ typed: 0, phase: "wrong", message: "Code incorrect — 4 essais avant blocage." }) }), [pinDigitKey("1")]),
  profiles("code-bloque", "Code PIN — bloqué", () => ({ kind: "pin", pad: pinPad({ typed: 0, phase: "locked", message: "Trop d'essais. Réessayez à 22:15." }) }), [PROFILES_BACK_KEY]),
  manage("liste", "La famille", () => manageList(), [MANAGE_CREATE_KEY, manageRowKey(1), manageRowKey(4)]),
  manage("liste-arme", "Une invitation à annuler, armée", () => manageList({ armedId: "theo", canCreateGuest: false, canInvite: false, blocked: "La famille est complète : six profils au plus." }), [manageRowKey(4), manageRowKey(1)]),
  manage("fiche", "La fiche d'un proche", () => manageSheet(), [manageSheetKey("photo"), manageSheetKey("requestTitles")]),
  manage("fiche-arme", "La suppression, armée", () => manageSheet(true), [manageSheetKey("delete"), manageSheetKey("photo")]),
  manage("invite", "Un nouvel invité", () => ({ kind: "guest", name: "Lou", color: "teal", creating: false, error: null }), [GUEST_CREATE_KEY, guestColorKey("red"), GUEST_NAME_KEY]),
  manage("inviter", "Inviter un membre", invite, [inviteCandidateKey(0), INVITE_SEARCH_KEY]),
  {
    id: "parental/membre",
    group: "Contrôle parental",
    label: "Un membre",
    focusKeys: [parentalAgeOptionKey("2"), parentalLibraryRowKey(3)],
    settleMs: 1300,
    render: () => <ParentalView model={parental()} />,
  },
  {
    id: "parental/plafond",
    group: "Contrôle parental",
    label: "Un plafond plus strict, un enregistrement",
    focusKeys: [parentalAgeOptionKey("4")],
    settleMs: 1300,
    render: () => {
      const model = parental({ notice: { text: "Enregistré — Jellyfin l'applique.", tone: "success" } });
      if (model.kind === "ready" && model.age) model.age.ceilingNote = "L'administrateur limite déjà ce compte à « 12 » : rien au-delà.";
      return <ParentalView model={model} />;
    },
  },
  {
    id: "avatars/galerie",
    group: "Votre photo",
    label: "La troupe",
    focusKeys: [avatarTileKey("huit"), AVATAR_GALLERY_LATER_KEY],
    settleMs: 1500,
    render: () => <AvatarGalleryView model={gallery()} />,
  },
  {
    id: "avatars/envoi",
    group: "Votre photo",
    label: "La photo d'un invité part",
    focusKeys: [avatarTileKey("huit")],
    settleMs: 1500,
    render: () => <AvatarGalleryView model={gallery({ kind: "sending", id: "huit" }, "Mamie")} />,
  },
];
