import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Chip } from "../../controls/Chip";
import { PillButton } from "../../controls/PillButton";
import { Icon } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { JOIN_WIDTH, JoinColumn } from "./JoinColumn";
import { LANGUAGES } from "./languages";
import type { PairingLanguage } from "./pairingTypes";

/**
 * L'accueil du jumelage — le premier écran de l'application : ce qu'on attend
 * de l'utilisateur, en très grand, le chemin principal (le code à viser avec le
 * téléphone) et le recours (l'adresse du serveur, puis un mot de passe).
 * Dessous, la langue. La mascotte, à droite, tient l'écran où le code viendra.
 */
export const WelcomeStep = memo(function WelcomeStep({ language, onShowCode, onManualSetup, onChangeLanguage }: {
  language: PairingLanguage;
  onShowCode?: () => void;
  onManualSetup?: () => void;
  onChangeLanguage?: (language: PairingLanguage) => void;
}) {
  const { t } = useTranslation(["pairing", "auth"]);
  const skin = useSkin();
  return (
    <JoinColumn bare>
      <DisplayTitle max={176} width={JOIN_WIDTH} lines={3}>{t("pairing:tvWelcomeTitle")}</DisplayTitle>
      <Text style={[styles.subtitle, { color: skin.ink2 }]}>{t("pairing:tvWelcomeSubtitle")}</Text>
      <View style={styles.actions}>
        <PillButton variant="brand" icon="phone" label={t("pairing:showPairingCode")} focusKey="pairing:showCode" onPress={onShowCode} />
        <PillButton icon="key" label={t("pairing:tvUsePassword")} focusKey="pairing:manual" onPress={onManualSetup} />
      </View>
      <View style={styles.language} accessibilityLabel={t("auth:language")}>
        <Icon name="translate" size={34} color={skin.ink3} />
        {LANGUAGES.map((entry) => (
          <Chip
            key={entry.code}
            label={entry.label}
            selected={entry.code === language}
            focusKey={`pairing:lang:${entry.code}`}
            onPress={onChangeLanguage ? () => onChangeLanguage(entry.code) : undefined}
          />
        ))}
      </View>
    </JoinColumn>
  );
});

const styles = StyleSheet.create({
  subtitle: { ...fonts.medium, fontSize: 33, lineHeight: 46, marginTop: 30 },
  actions: { flexDirection: "row", gap: 16, marginTop: 52 },
  language: { flexDirection: "row", alignItems: "center", gap: 14, marginTop: 52 },
});
