import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import {
  GUEST_CREATE_KEY, PAIRING_CHECK_KEY, PAIRING_CONTINUE_KEY, PAIRING_NEW_CODE_KEY, PAIRING_SIGN_IN_KEY, PIN_SETUP_CREATE_KEY,
  avatarGalleryRows, avatarTileKey, inviteCandidateKey, manageRowKey, manageSheetKey, parentalAgeOptionKey, pinDigitKey, profileTileKey,
} from "@tentacle-tv/tv-core";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import { AvatarGalleryView, type AvatarGalleryCharacter } from "../../../../src/redesign/screens/avatars/AvatarGalleryView";
import { HomeView } from "../../../../src/redesign/screens/home/HomeView";
import { BootView } from "../../../../src/redesign/screens/overlays/BootView";
import { NoteStack } from "../../../../src/redesign/screens/overlays/NoteStack";
import { OfflineOverlay } from "../../../../src/redesign/screens/overlays/OfflineOverlay";
import { ScreenErrorView } from "../../../../src/redesign/screens/overlays/ScreenErrorView";
import { ScreenSkeleton } from "../../../../src/redesign/screens/overlays/ScreenSkeleton";
import type { PairingStep } from "../../../../src/redesign/screens/pairing/PairingView";
import { ParentalView } from "../../../../src/redesign/screens/parental/ParentalView";
import { PinSetupView } from "../../../../src/redesign/screens/pinSetup/PinSetupView";
import { ManageProfilesView, type ManageRowView, type ManageViewModel } from "../../../../src/redesign/screens/profiles/ManageProfilesView";
import { ProfilesView, type ProfileTileModel } from "../../../../src/redesign/screens/profiles/ProfilesView";
import { DEMO_LISTS, demoFace } from "../../data/demo/demoData";
import { demoNav } from "../../data/demo/demoNav";
import { activeCode, manualLogin, manualServer, relayCode, serverCode } from "../../data/pairingModels";
import { PairingScene } from "../pairingScenes";
import type { BenchScene } from "../types";
import { HERO, ROWS } from "./accueil";
import { lettre } from "./lettreScene";

/** Les pages 01 à 10, 13, 51 à 55, 64, 66 à 68 : entrer, la famille, les pannes. */

const pairing = (id: string, label: string, focus: string, step: PairingStep, images: string[] = []): BenchScene =>
  lettre(id, label, { focus, images, settleMs: 1500, render: () => <PairingScene step={step} /> });

const MAISON = { kind: "near", name: "Maison" } as const;

/** La famille de Nora, avec les visages de l'artefact. */
const tile = (who: string, name: string, extra: Partial<ProfileTileModel> = {}): ProfileTileModel => ({
  id: who, name, color: "violet" as FamilyProfileColor, avatarUri: demoFace(who), hasPin: false, guest: false, lockedLabel: null, ...extra,
});
const FAMILY = [tile("nora", "Nora", { hasPin: true }), tile("malo", "Malo"), tile("ines", "Inès"), tile("theo", "Théo"), tile("gigi", "Mamie", { guest: true })];
const FACES = FAMILY.map((profile) => profile.avatarUri!);

const row = (index: number, detail: string): ManageRowView => {
  const { id, name, color, avatarUri } = FAMILY[index];
  return { id, name, color, avatarUri, detail, invitation: false, action: null, opens: true };
};

const manage = (id: string, label: string, focus: string, model: ManageViewModel, images: string[]): BenchScene =>
  lettre(id, label, { focus, images, render: () => <ManageProfilesView model={model} /> });

const LIST: ManageViewModel = {
  kind: "list",
  subtitle: "Famille de Nora, 5 profils sur 6",
  rows: [row(0, "Propriétaire"), row(1, "Parent"), row(2, "Membre"), row(3, "Membre"), row(4, "Invitée, ajoutée par vous")],
  entryId: "malo",
  canCreateGuest: true,
  canInvite: true,
  blocked: null,
  armedId: null,
  notice: null,
};

const SHEET: ManageViewModel = {
  kind: "profile",
  sheet: {
    id: "gigi",
    name: "Mamie",
    color: "violet",
    avatarUri: demoFace("gigi"),
    detail: "Invitée, ajoutée par vous",
    notice: null,
    rows: [
      { key: manageSheetKey("photo"), kind: "action", icon: "image", title: "Changer la photo", opens: true },
      { key: manageSheetKey("pin", "create"), kind: "action", icon: "lock", title: "Poser un code PIN", description: "Demandé pour ouvrir ce profil sur les TV.", state: "Aucun code", opens: true },
      { key: manageSheetKey("requestTitles"), kind: "toggle", icon: "hourglass", title: "Peut demander des films", description: "À son propre nom.", value: true },
      { key: manageSheetKey("parental"), kind: "action", icon: "shield", title: "Contrôle parental", description: "Les bibliothèques et l'âge autorisés.", opens: true },
      { key: manageSheetKey("delete"), kind: "action", icon: "trash", title: "Supprimer le profil", description: "Son compte et sa lecture seront supprimés.", tone: "danger" },
    ],
  },
};

const INVITE: ManageViewModel = {
  kind: "invite",
  query: "a",
  more: false,
  notice: null,
  candidates: [
    { id: "ada", name: "Ada", avatarUri: demoFace("ada"), sent: false, status: "available" },
    { id: "sam", name: "Sam", avatarUri: demoFace("sam"), sent: true, status: "available" },
    { id: "yan", name: "Yan", avatarUri: demoFace("yan"), sent: false, status: "in_family" },
  ],
};

const AGES = ["Tout public", "10 ans", "12 ans", "16 ans", "Sans limite"];
const LIBRARIES = [["films", "Films", "film"], ["courts", "Courts métrages", "filmStrip"], ["series", "Séries", "tv"], ["docs", "Documentaires", "globe"]] as const;

/** Les quatorze que montre l'artefact ont leur image ; les autres, dessous, celle d'un des quatorze. */
const DRAWN = avatarGalleryRows().slice(0, 3).flat();
const TROUPE: AvatarGalleryCharacter[][] = avatarGalleryRows().map((line, at) =>
  line.map((character, i) => {
    const source = { uri: demoFace(at < 3 ? character.id : DRAWN[(at * 5 + i) % DRAWN.length].id) };
    return { id: character.id, tone: character.tone, temperament: character.temperament, thumb: source, portrait: source };
  }),
);

function OverHome({ children }: { children: ReactNode }) {
  return (
    <View style={styles.fill}>
      <HomeView nav={demoNav("Home")} hero={HERO} rows={ROWS} palette={HERO.palette} />
      {children}
    </View>
  );
}

export const ENTRER: BenchScene[] = [
  lettre("ouverture", "L'ouverture", { focus: "aucun", render: () => <BootView /> }),
  pairing("jumelage", "Jumelage par QR code", PAIRING_NEW_CODE_KEY, serverCode(activeCode("482913"), MAISON)),
  pairing("jumelage-distance", "Jumelage, serveur ailleurs", PAIRING_NEW_CODE_KEY, relayCode(activeCode("K7M4PQ2X"))),
  pairing("jumelage-refus", "Jumelage refusé", PAIRING_NEW_CODE_KEY, serverCode(activeCode("706154", true), MAISON)),
  pairing("serveur", "Adresse du serveur", PAIRING_CHECK_KEY, manualServer("tentacle.exemple.fr")),
  pairing("identifiants", "Identifiants", PAIRING_SIGN_IN_KEY, manualLogin("https://tentacle.exemple.fr", { username: "Nora", password: "banc-banc-" })),
  pairing("jumele", "Jumelage réussi", PAIRING_CONTINUE_KEY, { kind: "success", title: "Bonsoir Nora", userName: "Nora", avatarUri: demoFace("nora") }, [demoFace("nora")]),
  lettre("qui-regarde", "Qui regarde ?", {
    focus: profileTileKey(0),
    images: FACES,
    render: () => <ProfilesView model={{ kind: "picker", profiles: FAMILY, entry: 0, remember: false, canManage: true, notice: null, entering: null }} />,
  }),
  lettre("code-pin", "Code PIN", {
    focus: pinDigitKey("5"),
    images: [demoFace("nora")],
    render: () => <ProfilesView model={{ kind: "pin", pad: { profile: FAMILY[0], title: "Bonsoir Nora", hint: null, typed: 2, phase: "typing", message: null } }} />,
  }),
  lettre("pin-conseille", "Code PIN conseillé", {
    focus: PIN_SETUP_CREATE_KEY,
    images: [demoFace("nora")],
    render: () => <PinSetupView model={{ kind: "offer", profile: { name: "Nora", color: "violet", avatarUri: demoFace("nora") }, reason: "protectAndManage" }} />,
  }),
  lettre("votre-photo", "Votre photo", {
    focus: avatarTileKey("huit"),
    images: DRAWN.map((character) => demoFace(character.id)),
    render: () => <AvatarGalleryView model={{ guestName: null, rows: TROUPE, entryId: "huit", phase: { kind: "browsing", failedId: null } }} />,
  }),
  manage("profils-gerer", "Gérer les profils", manageRowKey(1), LIST, FACES),
  manage("profil", "Le profil d'un proche", manageSheetKey("photo"), SHEET, [demoFace("gigi")]),
  // L'artefact y montre un personnage ; l'app, l'initiale de l'invité sur sa couleur : il n'a pas encore de photo.
  manage("profil-invite", "Nouvel invité", GUEST_CREATE_KEY, { kind: "guest", name: "Lou", color: "violet", creating: false, error: null }, []),
  manage("profil-inviter", "Inviter un membre", inviteCandidateKey(0), INVITE, ["ada", "sam", "yan"].map(demoFace)),
  lettre("profil-parental", "Contrôle parental", {
    focus: parentalAgeOptionKey("2"),
    images: [demoFace("theo")],
    render: () => (
      <ParentalView
        model={{
          kind: "ready",
          name: "Théo",
          color: "violet",
          avatarUri: demoFace("theo"),
          role: "Membre de la famille",
          age: { options: AGES.map((label, index) => ({ key: String(index), label, selected: index === 2 })), summary: "", ceilingNote: null },
          libraries: { summary: "", rows: LIBRARIES.map(([id, name, icon], index) => ({ id, name, icon, checked: index !== 0 })) },
          notice: null,
        }}
      />
    ),
  }),
  lettre("attente", "Une page qui arrive", { focus: "nav:Home", images: [demoFace("nora")], render: () => <ScreenSkeleton nav={demoNav("Home")} /> }),
  lettre("hors-ligne", "Le serveur ne répond pas", { focus: "offline:retry", render: () => <OfflineOverlay /> }),
  lettre("erreur", "Un écran en erreur", { focus: "screenError:retry", render: () => <ScreenErrorView onBack={() => undefined} /> }),
  lettre("avis", "Les avis", {
    focus: "hero:primary",
    titles: DEMO_LISTS.resume,
    render: () => (
      <OverHome>
        <NoteStack messages={[{ id: 1, header: "Message de l'administrateur", text: "Le serveur redémarre à 23 h, cinq minutes." }]} pairingExpired />
      </OverHome>
    ),
  }),
];

const styles = StyleSheet.create({ fill: { flex: 1 } });
