import { memo, useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { Linking, StyleSheet } from "react-native";
import Animated, { cancelAnimation, Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withRepeat, withTiming } from "react-native-reanimated";
import { CameraView, useCameraPermissions, type BarcodeScanningResult } from "expo-camera";
import { useTranslation } from "react-i18next";
import { Button, Icon, SkinFade, Txt, useSkin, type IconName } from "@/kit";
import { useAppInFront } from "@/core/appInFront";

/** Le même texte relu ne redit rien avant ce délai : l'appareil photo lit plusieurs fois par seconde. */
const SAME_TEXT_PAUSE_MS = 2_500;
/** Ni image ni erreur au bout de ce temps : l'appareil photo n'existe pas ici, ou une autre app le tient. */
const SILENT_MS = 4_000;
const QR = { barcodeTypes: ["qr" as const] };

/** Le côté du viseur, sur téléphone comme sur tablette. */
export const VIEWFINDER = 280;

interface ViewfinderProps {
  size: number;
  /** Faux pendant une vérification : le viseur garde son image, et ne lit plus rien. */
  reading: boolean;
  onText: (text: string) => void;
  /** Quoi faire sans appareil photo : taper le code dessous, ou aller donner l'adresse du serveur. */
  instead: string;
}

/**
 * LE VISEUR : l'appareil photo, et une ligne qui le parcourt tant qu'il lit. Refusé, absent ou tenu par une autre app, il
 * le dit à sa place et rend la main au code tapé. L'app passe derrière : l'appareil photo s'éteint.
 */
export const Viewfinder = memo(function Viewfinder({ size, reading, onText, instead }: ViewfinderProps) {
  const { t } = useTranslation("quickConnect");
  const { styles } = useSkin();
  const [permission, ask] = useCameraPermissions();
  const active = useAppInFront();
  const last = useRef({ text: "", at: 0 });
  const [ready, setReady] = useState(false);
  const [silent, setSilent] = useState(false);
  const granted = permission?.granted === true;
  const watching = granted && active;

  // L'app revient devant : l'appareil photo se rallume, et on l'attend de nouveau.
  useEffect(() => { if (!watching) { setReady(false); setSilent(false); } }, [watching]);
  useEffect(() => {
    if (!watching || ready) return undefined;
    const timer = setTimeout(() => setSilent(true), SILENT_MS);
    return () => clearTimeout(timer);
  }, [watching, ready]);

  const seen = useCallback(({ data }: BarcodeScanningResult) => {
    const now = Date.now();
    if (data === last.current.text && now - last.current.at < SAME_TEXT_PAUSE_MS) return;
    last.current = { text: data, at: now };
    onText(data);
  }, [onText]);
  const started = useCallback(() => { setReady(true); setSilent(false); }, []);
  const failed = useCallback(() => { setReady(false); setSilent(true); }, []);

  const frame = { width: size, height: size };
  if (permission && !granted) {
    return permission.canAskAgain ? (
      <Aside size={size} icon="camera-regular" text={t("cameraWhy")}>
        <Button kind="plain" onPress={() => void ask()}>{t("allowCamera")}</Button>
      </Aside>
    ) : (
      <Aside size={size} icon="camera-regular" text={`${t("phone.cameraOff")} ${instead}`}>
        <Button kind="plain" onPress={() => void Linking.openSettings()}>{t("openSettings")}</Button>
      </Aside>
    );
  }
  if (silent && !ready) return <Aside size={size} icon="camera-regular" text={`${t("phone.cameraBusy")} ${instead}`} />;
  return (
    <Animated.View style={[st.frame, frame, styles.fill.bg3]} accessible accessibilityRole="image" accessibilityLabel={t("scanAim")}>
      {watching ? (
        <CameraView
          style={StyleSheet.absoluteFill} facing="back" barcodeScannerSettings={QR}
          onBarcodeScanned={reading ? seen : undefined} onCameraReady={started} onMountError={failed}
        />
      ) : null}
      {watching && reading ? <Sweep size={size} /> : null}
    </Animated.View>
  );
});

/** À la place de l'image : ce qui manque, et quoi faire. */
function Aside({ size, icon, text, children }: { size: number; icon: IconName; text: string; children?: ReactNode }) {
  const { styles } = useSkin();
  return (
    <Animated.View style={[st.frame, st.aside, { width: size, minHeight: size }, styles.fill.bg1]}>
      <Icon name={icon} size={34} tone="key" />
      <Txt tone="ink2" center>{text}</Txt>
      {children}
    </Animated.View>
  );
}

/** La lueur autour de la ligne : pleine au milieu, rien aux bords. */
const GLOW = [0, 0.34, 0] as const;
const GLOW_AT = [0, 0.5, 1] as const;

/** La ligne qui parcourt le viseur : elle dit qu'il lit. Immobile, au milieu, en mouvement réduit. */
function Sweep({ size }: { size: number }) {
  const { styles } = useSkin();
  const still = useReducedMotion();
  const at = useSharedValue(0);
  useEffect(() => {
    if (still) return undefined;
    at.value = withRepeat(withTiming(1, { duration: 2_200, easing: Easing.inOut(Easing.quad) }), -1, true);
    return () => cancelAnimation(at);
  }, [at, still]);
  const travel = useAnimatedStyle(() => ({ transform: [{ translateY: (still ? 0.5 : 0.08 + at.value * 0.84) * size }] }), [still, size]);
  return (
    <Animated.View pointerEvents="none" style={[st.sweep, travel]}>
      <SkinFade role="key" alphas={GLOW} at={GLOW_AT} style={st.glow} />
      <Animated.View style={[st.line, styles.fill.key]} />
    </Animated.View>
  );
}

const st = StyleSheet.create({
  frame: { borderRadius: 34, overflow: "hidden" },
  aside: { alignItems: "center", justifyContent: "center", gap: 14, padding: 22 },
  sweep: { position: "absolute", left: 0, right: 0, top: 0, height: 3 },
  line: { height: 3 },
  glow: { position: "absolute", left: 0, right: 0, top: -26, height: 55 },
});
