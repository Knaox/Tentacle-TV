import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { ACCOUNT_ACCESS_SCREEN, confirmBlur, confirmPress, type AccountAccessScreenAction } from "@tentacle-tv/tv-core";
import { reopeningCopy, scheduleClock, type AccountAccessView } from "@tentacle-tv/shared";
import { PillButton } from "../../controls/PillButton";
import { NEUTRAL_SKIN } from "../../skin/skin";
import { useSkinColors } from "../../skin/SkinProvider";
import { STATE_BARE_INSET, StatePage } from "../../state/StatePage";
import { fonts, text } from "../../theme/tokens";
import { ConfirmPill } from "../settings/ConfirmPill";
import { BlockingPage } from "./BlockingPage";

/**
 * La page d'un compte BLOQUÉ (désactivé, hors plage — docs/DROITS-UTILISATEURS.md
 * § 9.1) : tout l'écran est couvert, rien ne se referme tant que l'accès n'est
 * pas rétabli. La raison ; hors plage, les heures permises en clair et l'heure
 * de réouverture. Une seule action : « Changer de profil » (session de profil de
 * la Famille), ou « Se déconnecter du serveur » — le déjumelage, à DOUBLE appui
 * comme partout (tv-core `panels/confirmPress`).
 *
 * Contrat : la vue (shared `accountAccessView`) et l'action (tv-core
 * `decideAccountAccessScreen`) viennent de l'intégration, qui tient le focus
 * dans le panneau et laisse Retour quitter l'application. Clés de focus :
 * `access:action` ; groupe `access:panel`.
 */

export interface AccountAccessOverlayProps {
  view: AccountAccessView;
  /** La principale d'abord (tv-core `decideAccountAccessScreen`). */
  actions: readonly AccountAccessScreenAction[];
  onAction?: (action: AccountAccessScreenAction) => void;
}

export const AccountAccessOverlay = memo(function AccountAccessOverlay({ view, actions, onAction }: AccountAccessOverlayProps) {
  const { t, i18n } = useTranslation(["accountAccess", "pairing"]);
  const skin = useSkinColors(NEUTRAL_SKIN);
  const [armed, setArmed] = useState<"unpair" | null>(null);

  const pressUnpair = useCallback(() => {
    const step = confirmPress(armed, "unpair");
    setArmed(step.armed);
    if (step.run) onAction?.("unpair");
  }, [armed, onAction]);
  const leaveUnpair = useCallback((focused: boolean) => {
    if (!focused) setArmed((current) => confirmBlur(current, "unpair"));
  }, []);

  const lang = i18n.language;
  const reopening = view.reopening ? reopeningCopy(view.reopening, lang) : null;

  const hours = view.lines.length > 0 ? (
    <View style={styles.hours}>
      <Text style={[text.small, { color: skin.ink3 }]}>{t("accountAccess:schedulesTitle")}</Text>
      {view.lines.map((line) => (
        <View key={`${line.day}-${line.start}-${line.end}`} style={styles.hoursRow}>
          <Text style={[styles.hoursDay, { color: skin.ink2 }]}>{t(`accountAccess:days.${line.day}`)}</Text>
          <Text style={[styles.hoursRange, { color: skin.ink }]}>
            {t("accountAccess:range", {
              from: scheduleClock(line.start, lang) ?? t("accountAccess:midnight"),
              to: scheduleClock(line.end, lang) ?? t("accountAccess:midnight"),
            })}
          </Text>
        </View>
      ))}
    </View>
  ) : null;

  return (
    <BlockingPage focusKey={ACCOUNT_ACCESS_SCREEN.group}>
      <StatePage
        title={t(`accountAccess:${view.titleKey}`)}
        note={t(`accountAccess:${view.bodyKey}`)}
        inset={STATE_BARE_INSET}
        details={hours || reopening ? (
          <>
            {hours}
            {reopening ? <Text style={[styles.reopening, { color: skin.key }]}>{t(`accountAccess:${reopening.key}`, reopening.params)}</Text> : null}
          </>
        ) : undefined}
        // Le jeton d'une TV survit à la désactivation : la page se lève seule, quel que soit le cas.
        footer={<Text style={[text.small, { color: skin.ink3 }]}>{t("accountAccess:footer")}</Text>}
      >
        {actions.map((action) =>
          action === "switchProfile" ? (
            <PillButton
              key={action}
              variant="primary"
              icon="users"
              label={t("accountAccess:actions.switchProfile")}
              focusKey={ACCOUNT_ACCESS_SCREEN.switchProfile}
              onPress={() => onAction?.("switchProfile")}
            />
          ) : (
            <ConfirmPill
              key={action}
              label={t("accountAccess:actions.unpair")}
              icon="logout"
              tone="danger"
              armed={armed !== null}
              armedLabel={t("pairing:tvUnpairConfirm")}
              focusKey={ACCOUNT_ACCESS_SCREEN.unpair}
              onPress={pressUnpair}
              onFocusChange={leaveUnpair}
            />
          ),
        )}
      </StatePage>
    </BlockingPage>
  );
});

const styles = StyleSheet.create({
  hours: { width: 680, gap: 12 },
  hoursRow: { flexDirection: "row", justifyContent: "space-between" },
  hoursDay: { ...fonts.medium, fontSize: 28, lineHeight: 38 },
  hoursRange: { ...fonts.bold, fontSize: 28, lineHeight: 38, fontVariant: ["tabular-nums"] },
  reopening: { ...fonts.semibold, fontSize: 30, lineHeight: 42, marginTop: 24 },
});
