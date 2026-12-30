import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { PROFILES_BACK_BAR_KEY, PROFILES_BACK_KEY } from "@tentacle-tv/tv-core";
import { MOTION_ENABLED } from "../../motion/motion";
import { colors } from "../../theme/tokens";
import { StatusPanel } from "../shared/StatusPanel";
import { DuoBack } from "./DuoStage";
import { PinPad } from "./PinPad";
import { ProfilesPicker } from "./ProfilesPicker";
import type { ProfilesViewProps } from "./profilesTypes";

export type { PinPadModel, ProfileTileModel, ProfilesViewModel, ProfilesViewProps } from "./profilesTypes";

/**
 * « Qui regarde ? » (`Profiles`, Apple TV, Famille) — la page qui ouvre l'app
 * (sauf un profil retenu), et à laquelle on revient en changeant de profil.
 * Quatre visages, que l'intégration choisit (`model`) :
 * - `loading` : la lecture des profils, ou l'ouverture de l'un d'eux ;
 * - `error` : les profils illisibles — Réessayer, et un second geste ;
 * - `picker` : les portraits plein cadre côte à côte, la case « Ne plus
 *   proposer à l'ouverture » et « Gérer les profils » dessous ;
 * - `pin` : le pavé du code du profil choisi, son portrait à droite, sa croix
 *   Retour en haut à gauche, comme partout.
 *
 * Clés : `profiles:tile:<i>`, `profiles:stay`, `profiles:manage`,
 * `profiles:back` ; groupes `profiles:tiles`, `profiles:actions`,
 * `profiles:top` ; le pavé (`PinPad`) ; `status:primary` / `status:secondary`.
 */
export const ProfilesView = memo(function ProfilesView(props: ProfilesViewProps) {
  const { model } = props;
  const { t } = useTranslation(["familyTv", "common"]);
  const { onFocusProfile } = props;
  const onTileFocus = useCallback((index: number, focused: boolean) => {
    if (focused) onFocusProfile?.(index);
  }, [onFocusProfile]);

  return (
    <View style={styles.root}>
      <Animated.View key={model.kind} entering={MOTION_ENABLED ? FadeIn.duration(260) : undefined} style={styles.fill}>
        {model.kind === "loading" ? <StatusPanel kind="loading" title={model.label} inset={0} /> : null}
        {model.kind === "error" ? (
          <StatusPanel
            kind="error"
            title={t("familyTv:loadFailed")}
            message={model.message}
            inset={0}
            primary={{ label: t("common:retry"), icon: "refresh", onPress: props.onRetry }}
            secondary={model.secondary ? { label: model.secondary.label, icon: "logout", onPress: props.onErrorSecondary } : undefined}
          />
        ) : null}
        {model.kind === "picker" ? (
          <ProfilesPicker
            model={model}
            onPick={props.onPick}
            onTileFocus={onTileFocus}
            onToggleRemember={props.onToggleRemember}
            onManage={props.onManage}
          />
        ) : null}
        {model.kind === "pin" ? (
          <>
            <PinPad pad={model.pad} onDigit={props.onDigit} onErase={props.onErase} />
            <DuoBack barKey={PROFILES_BACK_BAR_KEY} backKey={PROFILES_BACK_KEY} onBack={props.onBack} />
          </>
        ) : null}
      </Animated.View>
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: colors.bgTop },
  fill: { flex: 1 },
});
