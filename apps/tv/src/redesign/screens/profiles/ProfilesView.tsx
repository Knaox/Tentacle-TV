import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { PROFILES_BACK_KEY } from "@tentacle-tv/tv-core";
import { useSkin } from "../../skin/SkinProvider";
import { PageArrival } from "../shared/PageArrival";
import { StatusPanel } from "../shared/StatusPanel";
import { PinPad } from "./PinPad";
import { ProfilesPicker } from "./ProfilesPicker";
import type { ProfilesViewProps } from "./profilesTypes";

export type { PinPadModel, ProfileTileModel, ProfilesViewModel, ProfilesViewProps } from "./profilesTypes";

/**
 * « Qui regarde ? » (`Profiles`, Famille) — la page qui ouvre l'app (sauf un
 * profil retenu), et à laquelle on revient en changeant de profil. Quatre
 * visages, que l'intégration choisit (`model`) :
 * - `loading` : la lecture des profils, ou l'ouverture de l'un d'eux ;
 * - `error` : les profils illisibles — Réessayer, et un second geste ;
 * - `picker` : les portraits plein cadre côte à côte, « Gérer les profils » en
 *   haut à gauche ;
 * - `pin` : le pavé du code du profil choisi, son portrait à droite ; Retour
 *   revient aux profils.
 *
 * Clés : `profiles:tile:<i>`, `profiles:stay`, `profiles:manage`,
 * `profiles:back` (un pavé bloqué) ; groupes `profiles:tiles`,
 * `profiles:actions` ; le pavé (`PinPad`) ; `status:primary` / `status:secondary`.
 */
export const ProfilesView = memo(function ProfilesView(props: ProfilesViewProps) {
  const { model } = props;
  const { t } = useTranslation(["familyTv", "common"]);
  const skin = useSkin();
  const { onFocusProfile } = props;
  const onTileFocus = useCallback((index: number, focused: boolean) => {
    if (focused) onFocusProfile?.(index);
  }, [onFocusProfile]);

  return (
    <View style={[styles.root, { backgroundColor: skin.bg }]}>
      <PageArrival key={model.kind}>
        {model.kind === "loading" ? <StatusPanel kind="loading" title={model.label} inset={0} /> : null}
        {model.kind === "error" ? (
          <StatusPanel
            kind="error"
            title={t("familyTv:loadFailed")}
            message={model.message}
            inset={0}
            primary={{ label: t("common:retry"), icon: "refresh", onPress: props.onRetry }}
            secondary={model.secondary ? { label: model.secondary.label, onPress: props.onErrorSecondary } : undefined}
          />
        ) : null}
        {model.kind === "picker" ? (
          <ProfilesPicker model={model} onPick={props.onPick} onTileFocus={onTileFocus} onToggleRemember={props.onToggleRemember} onManage={props.onManage} />
        ) : null}
        {model.kind === "pin" ? <PinPad pad={model.pad} exitKey={PROFILES_BACK_KEY} onDigit={props.onDigit} onErase={props.onErase} onExit={props.onBack} /> : null}
      </PageArrival>
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
});
