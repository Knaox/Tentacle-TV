import { useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { findProfile, manageEntryProfile, pickerEntryIndex, profilesBackAction, profilesEntryKey, resumesHeldSession } from "@tentacle-tv/tv-core";
import type { RootStackParamList } from "../../navigation/types";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";
import { useProfilesFocus, useProfilesGroups, useProfilesTilesEntry } from "../../platform/tvos/screens/profiles";
import { FocusBindingProvider } from "../../redesign/focus/focusBinding";
import { ProfilesView, type ProfilesViewModel } from "../../redesign/screens/profiles/ProfilesView";
import { greetingKey } from "../../redesign/screens/shared/greeting";
import { heldProfileSession, lastLeftProfileId } from "../../auth/profileSession";
import { startupRouteAfter, startupStackRoute } from "../../navigation/startupWindows";
import { useBackLayer } from "../back/BackScope";
import { pinMessageOf, refusalMessage, tileModelOf } from "./profilesModel";
import { useProfilesFlow } from "./useProfilesFlow";
import { useReportScreenToBootIntro } from "@tentacle-tv/brand-intro-native";

type Props = NativeStackScreenProps<RootStackParamList, "Profiles">;

/**
 * « Qui regarde ? » de la refonte (Apple TV) : l'automate (`useProfilesFlow`)
 * rendu par `ProfilesView`. Le focus, que la vue ne décide pas : l'entrée de
 * chaque phase (`profilesEntryKey`, tv-core) — le profil qu'on vient de
 * quitter, le milieu du pavé, « Réessayer » —, et le profil où ramène BAS depuis
 * les boutons du haut. Menu : le pavé recule vers les profils ; sur la rangée, il reste à
 * UIKit, qui quitte l'application (`profilesBackAction`) — « Qui regarde ? »
 * est toujours la seule page de la pile.
 */
export function ProfilesRedesign({ navigation, route }: Props) {
  const { t, i18n } = useTranslation(["familyTv", "family", "pairing", "common", "settingsMobile"]);
  const { storage } = useTentacleConfig();
  const go = useMemo(
    () => ({
      // L'accueil fond par-dessus « Qui regarde ? » (`entrance`, AppNavigator) : il charge pendant le fondu.
      // Les fenêtres du démarrage passent avant (la préconfiguration de la barre), quand elles sont dues.
      home: () => navigation.reset({ index: 0, routes: [startupStackRoute(startupRouteAfter())] }),
      manage: () => navigation.reset({ index: 0, routes: [{ name: "ManageProfiles", params: { origin: "profiles" } }] }),
    }),
    [navigation],
  );
  const flow = useProfilesFlow(route.params?.intent ?? "launch", go);
  const { listing, phase, remember, notice, entry, unpairArmed, entering } = flow;
  // L'ouverture du démarrage attend la rangée pour allumer l'écran du poulpe dessus.
  useReportScreenToBootIntro("Profiles", phase.kind === "loading" ? "loading" : phase.kind === "error" ? "failed" : "ready");

  // Le profil qui avait ouvert le pavé, sinon celui qu'on vient de quitter, sinon le premier : le
  // compte de la TV, mis en tête par l'automate (tv-core `pickerOrder`).
  const tileIndex = listing ? pickerEntryIndex(listing, flow.lastPicked ?? lastLeftProfileId()) : 0;
  const canManage = listing ? manageEntryProfile(listing) !== null : false;
  // De retour de « Gérer les profils », le focus y revient — jusqu'au premier geste dans la rangée.
  const returnTo = flow.lastPicked ? null : (route.params?.returnTo ?? null);
  const fromAbove = returnTo === "manage" && canManage;

  const now = Date.now();
  const serverUrl = storage.getItem("tentacle_server_url");
  const model = useMemo<ProfilesViewModel>(() => {
    if (phase.kind === "loading") {
      return { kind: "loading", label: phase.opening ? t("familyTv:opening", { name: phase.opening }) : t("familyTv:loading") };
    }
    if (phase.kind === "error") {
      return {
        kind: "error",
        message: refusalMessage(phase.refusal, t),
        secondary: { label: unpairArmed ? t("pairing:tvUnpairConfirm") : t("pairing:tvUnpairDevice"), armed: unpairArmed },
      };
    }
    // Sans cadenas : le profil retenu, et celui qu'on vient de quitter (il se reprend sans PIN).
    const resumable = (listing?.profiles ?? []).find((profile) => resumesHeldSession(heldProfileSession(), profile, remember, now));
    const opensWithoutPin = [listing?.stickyProfileId ?? null, resumable?.userId ?? null];
    const profiles = (listing?.profiles ?? []).map((profile) => tileModelOf(profile, serverUrl, now, i18n.language, t, opensWithoutPin));
    const pinned = phase.kind === "pin" && listing ? findProfile(listing, phase.profileId) : null;
    const tile = pinned ? profiles.find((candidate) => candidate.id === pinned.userId) : undefined;
    if (phase.kind === "pin" && tile) {
      return {
        kind: "pin",
        pad: {
          profile: tile,
          title: t(greetingKey(new Date(now)), { name: tile.name }),
          hint: null,
          typed: entry.digits.length,
          phase: entry.phase,
          message: pinMessageOf(entry, i18n.language, now, t),
        },
      };
    }
    const enteringIndex = entering ? profiles.findIndex((candidate) => candidate.id === entering) : -1;
    return {
      kind: "picker",
      profiles,
      entry: fromAbove ? null : Math.max(0, tileIndex),
      remember,
      canManage,
      notice: notice ? refusalMessage(notice, t) : null,
      entering: enteringIndex >= 0 ? { index: enteringIndex, label: t("familyTv:opening", { name: profiles[enteringIndex].name }) } : null,
    };
    // `now` relu à chaque rendu : un blocage se dit à jour.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [phase, listing, remember, notice, entry, unpairArmed, entering, canManage, serverUrl, i18n.language, t]);

  const store = useFocusStore();
  useProfilesGroups(store);
  const entryKey = profilesEntryKey({
    phase: phase.kind,
    tileIndex,
    pinLocked: entry.phase === "locked",
    returnTo,
    canManage,
  });
  useProfilesFocus(store, { entryKey });
  const [lastTile, setLastTile] = useState<number | null>(null);
  useProfilesTilesEntry(store, lastTile ?? Math.max(0, tileIndex));

  const back = profilesBackAction(phase.kind);
  const { closePin } = flow;
  useBackLayer("page", back === "closePin", closePin);

  return (
    <View style={styles.fill}>
      <FocusBindingProvider bind={store.binder}>
        <ProfilesView
          model={model}
          onRetry={flow.retry}
          onErrorSecondary={flow.unpairFromError}
          onPick={flow.pick}
          onFocusProfile={setLastTile}
          onToggleRemember={flow.toggleRemember}
          onManage={flow.manage}
          onDigit={flow.digit}
          onErase={flow.erase}
          onBack={closePin}
        />
      </FocusBindingProvider>
    </View>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1 },
});
