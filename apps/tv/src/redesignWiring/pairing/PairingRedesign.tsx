import { useCallback, useMemo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useQueryClient } from "@tanstack/react-query";
import { useJellyfinClient, useTentacleConfig } from "@tentacle-tv/api-client";
import { pairingBackAction, pairingEntryKey, type PairingBackAction } from "@tentacle-tv/tv-core";
import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import type { RootStackParamList } from "../../navigation/types";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";
import { useLoginErrorFocus, usePairingFocus, usePairingGroups } from "../../platform/tvos/screens/pairing";
import { FocusBindingProvider } from "../../redesign/focus/focusBinding";
import { KeyboardEntryProvider } from "../../redesign/screens/pairing/keyboardOpener";
import { PairingView, type PairingStep } from "../../redesign/screens/pairing/PairingView";
import { usePairingFlow, type PairingFlow } from "../../hooks/usePairingFlow";
import { useVerifiedImage } from "../../hooks/useVerifiedImage";
import { useBackLayer } from "../back/BackScope";
import { enrollIfAnnounced, openOnLaunch } from "../../auth/profileEnrollment";
import { startupRouteAfter } from "../../navigation/startupWindows";
import { useCodeState, useGreetingStep, usePairingStep } from "./pairingModel";
import { useHiddenKeyboard } from "./useHiddenKeyboard";
import { useJellyfinEntry } from "./useJellyfinEntry";
import { useKnownServerCode } from "./useKnownServerCode";
import { useWelcomeCode } from "./useWelcomeCode";

type Props = NativeStackScreenProps<RootStackParamList, "PairCode">;

/** Le portrait de l'écran de succès est plein cadre : la hauteur de l'écran, en pixels demandés à Jellyfin. */
const PORTRAIT_PX = 1080;

/** La sortie d'une étape, que porte le bouton Retour (`pairingBackAction`, tv-core). */
function exitOf(flow: PairingFlow, toProfiles: (() => void) | null): (() => void) | null {
  const exits: Record<PairingBackAction, () => void> = {
    toCode: flow.backToCode,
    toServer: flow.backToServer,
    toLogin: flow.backToLogin,
    toProfiles: toProfiles ?? flow.backToCode,
  };
  const action = pairingBackAction(flow.step, toProfiles !== null);
  return action ? exits[action] : null;
}

/** L'étape arrive déjà remplie : une adresse, ou le nom d'un compte Jellyfin à reconnecter (il ne manque que son mot de passe). */
function isFilled(step: PairingStep): boolean {
  if (step.kind === "manualServer") return step.url.trim() !== "";
  return step.kind === "manualLogin" && step.jellyfin !== undefined && step.username.trim() !== "";
}

/**
 * Le jumelage, premier écran d'une TV neuve : l'automate (`usePairingFlow`,
 * `usePairingCode`) rendu par `PairingView`. L'app s'ouvre DROIT sur le QR code
 * du relais ; le serveur saisi à la main mène à l'identifiant et au mot de
 * passe, et le QR code de ce serveur reste leur recours.
 *
 * Chaque code a son QR code, que le téléphone vise : il ouvre l'app mobile sur la page qui autorise la TV
 * (`useWelcomeCode` au premier écran, `useKnownServerCode` une fois le serveur connu). Les deux décomptes changent chaque
 * seconde ; ce que la vue reçoit, lui, garde son identité (`pairingModel`).
 *
 * Le focus, que la vue ne décide pas : à chaque étape, ou quand une connexion
 * est refusée, il va à l'action principale (`pairingEntryKey`, tv-core).
 * Retour recule d'une étape (la couche « page ») ; sur le premier QR code et le
 * succès, il reste à la plateforme, qui quitte l'application — le jumelage n'est
 * jamais une page poussée : tout chemin qui y mène remet la pile à lui seul
 * (`auth/unpair.ts`).
 *
 * Jumelée sur un serveur qui annonce la Famille, la TV passe aux profils dès
 * « Continuer » (l'échange, `auth/profileEnrollment.ts`) : le propriétaire seul et
 * sans PIN entre dans l'app, sinon « Qui regarde ? ».
 *
 * Sans serveur Tentacle (`useJellyfinEntry`) : l'étape du serveur propose un
 * Jellyfin en direct, là où le moteur sait le faire. Les étapes, les clés de
 * focus et Retour sont les mêmes.
 *
 * Décidé par tv-core (`focus/pairingFocus.ts`, `session/loginForm.ts`,
 * `nav/screenBack.ts`), posé par l'applicateur `platform/tvos/screens/pairing.ts`
 * — qui fournit aussi aux champs le geste natif d'ouverture du clavier.
 */
export function PairingRedesign({ navigation, route }: Props) {
  const { storage } = useTentacleConfig();
  const client = useJellyfinClient();
  const queryClient = useQueryClient();
  const onPaired = useCallback(() => {
    void (async () => {
      const context = { jfClient: client, storage, queryClient };
      // Une session de profil ouverte d'emblée : l'accueil ; sinon « Qui regarde ? » s'est déjà ouvert.
      if ((await enrollIfAnnounced(context)) === "enrolled" && !(await openOnLaunch(context))) return;
      // Les fenêtres du démarrage d'abord (la préconfiguration de la barre), quand elles sont dues.
      navigation.replace(startupRouteAfter());
    })();
  }, [navigation, client, storage, queryClient]);
  const asked = route.params;
  const flow = usePairingFlow(onPaired, asked ? "manualServer" : undefined);
  const jellyfin = useJellyfinEntry(flow, asked?.jellyfin ?? null);
  const relay = useWelcomeCode(flow.step === "relayCode", flow.onRelayConfirmed);
  const server = useKnownServerCode(flow.step === "manualCode", flow.onServerConfirmed);

  // Le serveur retenu par la vérification (les identifiants et l'écran du code l'affichent).
  const serverUrl = flow.step === "manualCode" || flow.step === "manualLogin"
    ? storage.getItem("tentacle_server_url") ?? flow.serverUrl
    : "";
  // Le portrait du compte accueilli, s'il en a un (sinon, son nom seul).
  const accountId = (jellyfin.account ?? flow.account)?.id;
  const portrait = useVerifiedImage(
    accountId ? `${client.getBaseUrl()}/Users/${accountId}/Images/Primary?maxWidth=${PORTRAIT_PX}&quality=90` : null,
  );

  const paired = usePairingStep(flow, { relay: useCodeState(relay), server: useCodeState(server) }, serverUrl, portrait);
  const greeting = useGreetingStep(jellyfin.account?.name ?? null, portrait);
  const step = greeting ?? jellyfin.step ?? paired;

  // Un compte Jellyfin ouvert ici : ni échange de jumelage ni famille à lire, les fenêtres du démarrage puis l'accueil.
  const enterDirect = useCallback(() => navigation.replace(startupRouteAfter()), [navigation]);

  const store = useFocusStore();

  const keyboardEntry = useHiddenKeyboard(store);
  usePairingGroups(store);
  // Rempli EN ARRIVANT sur l'étape : une adresse qu'on est en train de taper ne déplace pas l'entrée.
  const arrival = useRef<{ kind: PairingStep["kind"] | null; filled: boolean }>({ kind: null, filled: false });
  if (arrival.current.kind !== step.kind) arrival.current = { kind: step.kind, filled: isFilled(step) };
  usePairingFocus(store, pairingEntryKey({ kind: step.kind, filled: arrival.current.filled, error: step.kind === "manualLogin" ? step.error : null }));
  useLoginErrorFocus(store, step.kind === "manualLogin" ? step.error : null);

  const newCode = flow.step === "manualCode" ? server.regenerate : relay.regenerate;
  const adding = asked?.adding === true;
  const toProfiles = useMemo(
    () => (adding ? () => navigation.reset({ index: 0, routes: [{ name: "Profiles", params: { intent: "switch" } }] }) : null),
    [adding, navigation],
  );
  const exit = greeting ? null : jellyfin.leave ?? exitOf(flow, toProfiles);
  useBackLayer("page", exit !== null, () => exit?.());

  return (
    <View style={styles.fill}>
      <FocusBindingProvider bind={store.binder}>
        <KeyboardEntryProvider value={keyboardEntry}>
        <PairingView
          step={step}
          language={flow.language}
          onChangeLanguage={flow.changeLanguage}
          onNewCode={newCode}
          onManualSetup={flow.manualSetup}
          serverKinds={jellyfin.kinds}
          onChangeUrl={jellyfin.changeUrl ?? flow.changeUrl}
          onSubmitUrl={jellyfin.submitUrl ?? flow.submitServer}
          onChangeUsername={jellyfin.login?.changeUsername ?? flow.login.changeUsername}
          onChangePassword={jellyfin.login?.changePassword ?? flow.login.changePassword}
          onSubmitLogin={jellyfin.login?.submitLogin ?? flow.login.submit}
          onUseCode={flow.showServerCode}
          onContinue={greeting ? enterDirect : flow.enter}
        />
        </KeyboardEntryProvider>
      </FocusBindingProvider>
    </View>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1 },
});
