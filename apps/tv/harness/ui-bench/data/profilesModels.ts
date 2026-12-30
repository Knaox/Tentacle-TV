import { avatarGallerySections, manageSheetKey, type AvatarGalleryPhase } from "@tentacle-tv/tv-core";
import type { AvatarGalleryModel } from "../../../src/redesign/screens/avatars/AvatarGalleryView";
import type { ParentalViewModel } from "../../../src/redesign/screens/parental/ParentalView";
import type { InviteCandidateView, ManageRowView, ManageViewModel, SheetRowView } from "../../../src/redesign/screens/profiles/ManageProfilesView";
import type { PinPadModel, ProfileTileModel, ProfilesViewModel } from "../../../src/redesign/screens/profiles/ProfilesView";
import { castSource, castUri } from "./castImages";

/** Une famille de banc, telle que l'intégration la résout : des noms inventés, des portraits de la troupe. */
const tile = (id: string, name: string, extra: Partial<ProfileTileModel> = {}): ProfileTileModel => ({
  id,
  name,
  color: "violet",
  hasPin: false,
  guest: false,
  lockedLabel: null,
  ...extra,
});

export const benchProfiles = (): ProfileTileModel[] => [
  tile("nora", "Nora", { avatarUri: castUri("huit"), hasPin: true }),
  tile("malo", "Malo", { avatarUri: castUri("goupil") }),
  tile("ines", "Inès", { color: "teal" }),
  tile("theo", "Théo", { avatarUri: castUri("minuit"), hasPin: true, lockedLabel: "Bloqué jusqu'à 22:15" }),
  tile("mamie", "Mamie", { avatarUri: castUri("plaid"), guest: true }),
  tile("long", "Marie-Antoinette", { color: "amber", guest: true }),
];

export const picker = (count: number, extra: Partial<Extract<ProfilesViewModel, { kind: "picker" }>> = {}): ProfilesViewModel => ({
  kind: "picker",
  profiles: benchProfiles().slice(0, count),
  remember: false,
  canManage: true,
  notice: null,
  entering: null,
  ...extra,
});

export const pinPad = (extra: Partial<PinPadModel> = {}): PinPadModel => ({
  profile: benchProfiles()[0],
  title: "Code PIN de Nora",
  hint: null,
  typed: 2,
  phase: "typing",
  message: null,
  ...extra,
});

const row = (index: number, detail: string, extra: Partial<ManageRowView> = {}): ManageRowView => {
  const profile = benchProfiles()[index];
  return { id: profile.id, name: profile.name, color: profile.color, avatarUri: profile.avatarUri, detail, invitation: false, action: null, opens: true, ...extra };
};

export function manageList(extra: Partial<Extract<ManageViewModel, { kind: "list" }>> = {}): ManageViewModel {
  return {
    kind: "list",
    subtitle: "Famille de Nora · 5 profils sur 6",
    rows: [
      row(0, "Propriétaire", { opens: false }),
      row(1, "Parent"),
      row(2, "Membre"),
      row(4, "Invité · ajouté par vous"),
      row(3, "Invitation envoyée · expire le 6 janvier", { invitation: true, opens: false, action: { kind: "cancel", hint: "L'invitation de Théo ne vaudra plus." } }),
    ],
    canCreateGuest: true,
    canInvite: true,
    blocked: null,
    armedId: null,
    notice: null,
    ...extra,
  };
}

export function manageSheet(armed = false): ManageViewModel {
  const mamie = benchProfiles()[4];
  const remove = manageSheetKey("delete");
  const rows: SheetRowView[] = [
    { key: manageSheetKey("photo"), kind: "action", icon: "image", title: "Changer la photo", description: "Un personnage de la galerie.", opens: true },
    { key: manageSheetKey("pin", "create"), kind: "action", icon: "lock", title: "Poser un code PIN", description: "Demandé pour ouvrir ce profil sur les TV.", state: "Aucun code", opens: true },
    { key: manageSheetKey("requestTitles"), kind: "toggle", icon: "hourglass", title: "Peut demander des films", description: "Il demande à son propre nom.", value: true },
    { key: manageSheetKey("parental"), kind: "action", icon: "shield", title: "Contrôle parental", description: "Les bibliothèques et l'âge autorisés.", opens: true },
    {
      key: remove,
      kind: "action",
      icon: "trash",
      title: armed ? "Confirmer la suppression" : "Supprimer le profil",
      description: armed ? "Le profil de Mamie et sa lecture seront supprimés." : "Son compte et sa lecture seront supprimés.",
      tone: "danger",
      armed,
    },
  ];
  return { kind: "profile", sheet: { id: mamie.id, name: mamie.name, color: mamie.color, avatarUri: mamie.avatarUri, detail: "Invité · ajouté par vous", rows, notice: null } };
}

const candidate = (id: string, name: string, extra: Partial<InviteCandidateView> = {}): InviteCandidateView => ({ id, name, sent: false, status: "available", ...extra });

export const invite = (): ManageViewModel => ({
  kind: "invite",
  query: "a",
  candidates: [
    candidate("ada", "Ada", { avatarUri: castUri("licorne") }),
    candidate("sam", "Samir", { sent: true, avatarUri: castUri("bulle") }),
    candidate("lea", "Léa"),
    candidate("yan", "Yann", { status: "invited" }),
    candidate("zoe", "Zoé", { status: "in_family", avatarUri: castUri("goupil") }),
  ],
  more: true,
  notice: null,
});

export function parental(extra: Partial<Extract<ParentalViewModel, { kind: "ready" }>> = {}): ParentalViewModel {
  const ages = ["Tout public", "10 ans", "12 ans", "14 ans", "16 ans", "18 ans", "Sans limite"];
  const theo = benchProfiles()[3];
  return {
    kind: "ready",
    name: theo.name,
    color: theo.color,
    avatarUri: theo.avatarUri,
    role: "Membre de la famille",
    age: { options: ages.map((label, index) => ({ key: String(index), label, selected: index === 2 })), summary: "Les titres jusqu'à 12 ans.", ceilingNote: null },
    libraries: {
      summary: "3 sur 4",
      rows: [
        { id: "films", name: "Films", icon: "film", checked: true },
        { id: "courts", name: "Courts métrages", icon: "filmStrip", checked: true },
        { id: "series", name: "Séries", icon: "tv", checked: true },
        { id: "docs", name: "Documentaires", icon: "globe", checked: false },
      ],
    },
    notice: null,
    ...extra,
  };
}

export function gallery(phase: AvatarGalleryPhase = { kind: "browsing", failedId: null }, guestName: string | null = null): AvatarGalleryModel {
  let rank = 0;
  return {
    guestName,
    phase,
    sections: avatarGallerySections().map((section) => ({
      collection: section.collection,
      characters: section.characters.map((character) => {
        const source = castSource(character.id, rank++);
        return { id: character.id, tone: character.tone, temperament: character.temperament, thumb: source, portrait: source };
      }),
    })),
  };
}
