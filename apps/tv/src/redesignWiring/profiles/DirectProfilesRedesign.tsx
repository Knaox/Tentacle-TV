import { useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import { profilesBackAction, profilesEntryKey } from "@tentacle-tv/tv-core";
import { useReportScreenToBootIntro } from "@tentacle-tv/brand-intro-native";
import { lastLeftDirectAccount } from "../../auth/directAccounts";
import type { RootStackParamList } from "../../navigation/types";
import { startupRouteAfter, startupStackRoute } from "../../navigation/startupWindows";
import { useFocusStore } from "../../platform/tvos/focus/focusStore";
import { useProfilesFocus, useProfilesGroups, useProfilesTilesEntry } from "../../platform/tvos/screens/profiles";
import { FocusBindingProvider } from "../../redesign/focus/focusBinding";
import { ProfilesView, type ProfilesViewModel } from "../../redesign/screens/profiles/ProfilesView";
import { useBackLayer } from "../back/BackScope";
import { directPad, directTile, said } from "./directProfilesModel";
import { useDirectProfilesFlow, type DirectProfilesGo } from "./useDirectProfilesFlow";

type Props = NativeStackScreenProps<RootStackParamList, "Profiles">;

/**
 * « Qui regarde ? » de la TV SANS serveur Tentacle : la même vue que la Famille (`ProfilesView`), nourrie par le moteur
 * (`useDirectProfilesFlow`) — les comptes Jellyfin de cette TV, leur famille, leur code PIN. À la place de « Gérer les
 * profils », « Ajouter un compte ». Focus et Retour suivent les règles de la Famille (tv-core `focus/profilesFocus`,
 * `nav/profilesBack`).
 */
export function DirectProfilesRedesign({ navigation, route }: Props) {
  const { t, i18n } = useTranslation(["familyTv", "family", "familyDirect", "profilePicker", "pairing", "common", "settingsMobile"]);
  const go = useMemo<DirectProfilesGo>(() => ({
    home: () => navigation.reset({ index: 0, routes: [startupStackRoute(startupRouteAfter())] }),
    signIn: (jellyfin, adding) => navigation.reset({ index: 0, routes: [{ name: "PairCode", params: jellyfin || adding ? { jellyfin, adding } : undefined }] }),
  }), [navigation]);
  const flow = useDirectProfilesFlow(route.params?.intent ?? "launch", go);
  const { phase, board, pad, stay, notice, entering, unpairArmed } = flow;
  // L'ouverture du démarrage attend la rangée pour allumer l'écran du poulpe dessus — ou l'accueil, si le compte se reprend.
  useReportScreenToBootIntro("Profiles", phase === "loading" ? "loading" : phase === "error" ? "failed" : "ready");

  const now = Date.now();
  const language = i18n.language;
  const tiles = board?.tiles;
  // Le compte qui avait ouvert le pavé, sinon celui qu'on vient de quitter, sinon le premier.
  const leftId = lastLeftDirectAccount();
  const tileIndex = Math.max(0, tiles?.findIndex((tile) => (flow.lastPicked ? tile.id === flow.lastPicked : tile.userId === leftId)) ?? 0);
  const model = useMemo<ProfilesViewModel>(() => {
    if (phase === "loading") return { kind: "loading", label: t("familyTv:loading") };
    if (phase === "error" || !tiles) {
      return {
        kind: "error",
        message: t("profilePicker:direct.failed"),
        secondary: { label: unpairArmed ? t("pairing:tvUnpairConfirm") : t("pairing:tvUnpairDevice"), armed: unpairArmed },
      };
    }
    if (pad) return { kind: "pin", pad: directPad(pad.tile, pad.entry, pad.message, t, language, now) };
    const enteringIndex = tiles.findIndex((tile) => tile.id === entering);
    return {
      kind: "picker",
      profiles: tiles.map((tile) => directTile(tile, t, language, now)),
      entry: tileIndex,
      remember: stay,
      canManage: true,
      lead: "addAccount",
      notice: notice ? said(notice, t, language, now) : null,
      entering: enteringIndex >= 0 ? { index: enteringIndex, label: t("familyTv:opening", { name: tiles[enteringIndex].name }) } : null,
    };
    // `now` relu à chaque rendu : un blocage se dit à jour.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [phase, tiles, pad, stay, notice, entering, unpairArmed, tileIndex, language, t]);

  const store = useFocusStore();
  useProfilesGroups(store);
  useProfilesFocus(store, { entryKey: profilesEntryKey({ phase, tileIndex, pinLocked: pad?.entry.phase === "locked", canManage: true }) });
  const [lastTile, setLastTile] = useState<number | null>(null);
  useProfilesTilesEntry(store, lastTile ?? tileIndex);
  useBackLayer("page", profilesBackAction(phase) === "closePin", flow.closePin);

  return (
    <View style={styles.fill}>
      <FocusBindingProvider bind={store.binder}>
        <ProfilesView
          model={model}
          onRetry={flow.retry}
          onErrorSecondary={flow.unpairFromError}
          onPick={flow.pick}
          onFocusProfile={setLastTile}
          onToggleRemember={flow.toggleStay}
          onManage={flow.addAccount}
          onDigit={flow.digit}
          onErase={flow.erase}
          onBack={flow.closePin}
        />
      </FocusBindingProvider>
    </View>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1 },
});
