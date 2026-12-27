import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { WtPlace } from "@tentacle-tv/core/generated/WtPlace";
import { Face, Icon, Press, SkinFade, Txt, useKitSize, useSkin } from "@/kit";

/** Le mot d'une place : « Hôte », « Hôte · Charge… », « Prêt ». */
export function placeWords(place: WtPlace, t: (key: string) => string): string {
  const word = place.stateKey ? t(place.stateKey) : null;
  return place.isHost ? [t("host"), word].filter(Boolean).join(" · ") : word ?? "";
}

/** Une personne dans la salle : son visage au-dessus de son fauteuil, son nom, ce qu'elle fait. L'hôte peut lui rendre sa place. */
export const MemberSeat = memo(function MemberSeat({ place, style, onKick }: { place: WtPlace; style: StyleProp<ViewStyle>; onKick?: (place: WtPlace) => void }) {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const name = place.isSelf ? t("you") : place.name;
  const state = placeWords(place, t);
  const size = pad ? 74 : 58;
  const trouble = place.status === "error";
  const seat = (
    <View style={[st.seat, place.away && st.away]}>
      <Face picture={place.face.photo} name={place.name} size={size} style={st.face} />
      <Animated.View style={[st.back, styles.fill.bg3]}>
        <SkinFade role="bg" at={SHADE_AT} alphas={SHADE} style={StyleSheet.absoluteFill} />
        <Txt kind="card" center lines={1} maxFontSizeMultiplier={SEAT_SCALE}>{name}</Txt>
        <Txt kind="cardNote" tone={trouble ? "bad" : "ink2"} center lines={2} maxFontSizeMultiplier={SEAT_SCALE} style={st.state}>{state}</Txt>
      </Animated.View>
    </View>
  );
  if (!onKick) return <View accessible accessibilityLabel={`${name}, ${state}`} style={style} testID={`wt-member-${place.userId}`}>{seat}</View>;
  return <Press label={`${name}, ${state}`} hint={t("kick")} onPress={() => onKick(place)} style={style} testID={`wt-member-${place.userId}`}>{seat}</Press>;
});

/** Le fauteuil d'à côté : inviter. */
export const InviteSeat = memo(function InviteSeat({ style, onPress }: { style: StyleProp<ViewStyle>; onPress: () => void }) {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const size = pad ? 74 : 58;
  return (
    <Press label={t("inviteMembers")} onPress={onPress} style={style} testID="wt-invite">
      <Animated.View style={[st.plus, { width: size, height: size, borderRadius: size / 2 }, styles.fill.bg3]}><Icon name="plus-bold" size={20} /></Animated.View>
      <Animated.View style={[st.back, styles.fill.fill]}>
        <Txt kind="card" center lines={1} maxFontSizeMultiplier={SEAT_SCALE}>{t("invite")}</Txt>
        <Txt kind="cardNote" tone="ink2" center lines={2} maxFontSizeMultiplier={SEAT_SCALE} style={st.state}>{" "}</Txt>
      </Animated.View>
    </Press>
  );
});

/** Un fauteuil a la largeur d'un prénom : ses mots n'y grandissent pas, ils se couperaient. La liste du groupe, elle, suit la taille du texte. */
const SEAT_SCALE = 1.06;
const SHADE_AT = [0, 1] as const;
const SHADE = [0, 0.75] as const;

const st = StyleSheet.create({
  // Une rangée tient sa hauteur du fauteuil le plus bavard : tous descendent jusqu'au bas de la salle.
  seat: { flexGrow: 1 },
  away: { opacity: 0.55 },
  face: { alignSelf: "center", zIndex: 1 },
  plus: { alignSelf: "center", zIndex: 1, alignItems: "center", justifyContent: "center" },
  // Le dossier : le visage dépasse au-dessus, le bas de la salle le coupe.
  back: { flexGrow: 1, marginTop: -16, paddingTop: 22, paddingHorizontal: 3, paddingBottom: 12, borderTopLeftRadius: 16, borderTopRightRadius: 16, overflow: "hidden" },
  state: { fontSize: 12.5, lineHeight: 16, minHeight: 35 },
});
