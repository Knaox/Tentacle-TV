/**
 * Connexion rapide (mobile, S1205) — le VISEUR : l'appareil photo (expo-camera, QR seulement), sa permission dite
 * sans détour (à quoi il sert, rien n'est enregistré), et ce qui arrive quand elle est refusée (le code se tape juste
 * dessous ; « Ouvrir les Réglages » si iOS ne la redemandera plus). Un QR qui n'est pas une connexion rapide le dit,
 * sans quitter le viseur. Le simulateur n'a pas d'appareil photo : la saisie du code, dessous, reste le repli.
 */

import { memo, useCallback, useRef, useState } from "react";
import { Linking, StyleSheet, Text, View } from "react-native";
import { CameraView, useCameraPermissions, type BarcodeScanningResult } from "expo-camera";
import { Feather } from "@expo/vector-icons";
import { useTranslation } from "react-i18next";
import { quickConnectTargetOfScan, type QuickConnectTarget } from "@tentacle-tv/shared";
import { RADIUS, spacing, typography, useTheme, useThemedStyles, type AppTheme } from "@/theme";
import { AuthLink, AuthNotice, AuthPrimaryButton } from "@/components/auth/AuthControls";

interface Props {
  /** Faux pendant une vérification ou la confirmation : le viseur ne lit plus rien. */
  active: boolean;
  onTarget: (target: QuickConnectTarget) => void;
}

/** Le même texte relu ne redit rien avant ce délai (la caméra lit plusieurs fois par seconde). */
const SAME_TEXT_PAUSE_MS = 2_500;

export const QuickConnectScanner = memo(function QuickConnectScanner({ active, onTarget }: Props) {
  const { t } = useTranslation("quickConnect");
  const theme = useTheme();
  const st = useThemedStyles(makeStyles);
  const [permission, requestPermission] = useCameraPermissions();
  const [foreign, setForeign] = useState(false);
  const last = useRef({ text: "", at: 0 });

  const onScanned = useCallback(
    ({ data }: BarcodeScanningResult) => {
      const now = Date.now();
      if (data === last.current.text && now - last.current.at < SAME_TEXT_PAUSE_MS) return;
      last.current = { text: data, at: now };
      const target = quickConnectTargetOfScan(data);
      setForeign(target === null);
      if (target) onTarget(target);
    },
    [onTarget],
  );

  if (!permission) return <View style={st.frame} />;

  if (!permission.granted) {
    return (
      <View style={[st.frame, st.ask]}>
        <Feather name="camera" size={28} color={theme.colors.brand.light} />
        <Text style={st.askText}>{permission.canAskAgain ? t("cameraWhy") : t("cameraDenied")}</Text>
        {permission.canAskAgain ? (
          <AuthPrimaryButton label={t("allowCamera")} onPress={() => void requestPermission()} style={st.askButton} />
        ) : (
          <AuthLink label={t("openSettings")} accessibilityRole="button" onPress={() => void Linking.openSettings()} />
        )}
      </View>
    );
  }

  return (
    <View>
      <View style={st.frame} accessibilityLabel={t("scanAim")} accessible>
        <CameraView
          style={StyleSheet.absoluteFill}
          facing="back"
          barcodeScannerSettings={{ barcodeTypes: ["qr"] }}
          onBarcodeScanned={active ? onScanned : undefined}
        />
        <View pointerEvents="none" style={st.reticle} />
      </View>
      <Text style={st.aim}>{t("scanAim")}</Text>
      {foreign ? (
        <AuthNotice tone="error" style={st.notice}>
          {t("notQuickConnectQr")}
        </AuthNotice>
      ) : null}
    </View>
  );
});

const makeStyles = (t: AppTheme) =>
  StyleSheet.create({
    frame: {
      width: "100%",
      aspectRatio: 1,
      maxHeight: 360,
      alignSelf: "center",
      borderRadius: RADIUS.xl,
      overflow: "hidden",
      backgroundColor: t.colors.surface.s2,
    },
    reticle: {
      position: "absolute",
      top: "18%",
      left: "18%",
      right: "18%",
      bottom: "18%",
      borderRadius: RADIUS.lg,
      borderWidth: 2,
      borderColor: t.colors.brand.light,
    },
    ask: { alignItems: "center", justifyContent: "center", gap: spacing.md, padding: spacing.lg },
    askText: { ...typography.body, color: t.colors.text.secondary, textAlign: "center" },
    askButton: { alignSelf: "stretch" },
    aim: { ...typography.small, color: t.colors.text.tertiary, textAlign: "center", marginTop: spacing.sm },
    notice: { marginTop: spacing.md },
  });
