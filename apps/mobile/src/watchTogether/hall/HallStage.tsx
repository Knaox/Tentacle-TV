import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import type { WtPlace } from "@tentacle-tv/core/generated/WtPlace";
import type { WtSessionView } from "@tentacle-tv/core/generated/WtSessionView";
import { DarkSkin, SkinFade, Txt, useContentWidth, useGutters, useKitSize, useSettledColor } from "@/kit";
import { useShellInsets } from "@/kit/shell";
import { setRoomSheet } from "../session/roomSheets";
import { PlaceSheet } from "./PlaceSheet";
import { InviteSeat, MemberSeat } from "./Seat";
import { seatPlan, SEAT_GAP } from "./seatPlan";
import type { HallProgram } from "./useHallProgram";

/** La nuit de la salle : la couleur du film s'y mêle, elle ne la remplace pas. */
const NIGHT = "#050403";

/** LA SALLE : l'écran qui éclaire, et une place par personne. Toujours sombre, même en clair : c'est une salle de cinéma. */
export const HallStage = memo(function HallStage(props: { session: WtSessionView; program: HallProgram | null | undefined; framed?: boolean }) {
  return <DarkSkin><Stage {...props} /></DarkSkin>;
});

function Stage({ session, program, framed }: { session: WtSessionView; program: HallProgram | null | undefined; framed?: boolean }) {
  const { t } = useTranslation("watchTogether");
  const insets = useShellInsets();
  const gutters = useGutters();
  const { height } = useKitSize();
  const width = useContentWidth() - (framed ? 60 : 0);
  const glow = useSettledColor("key");
  const [held, setHeld] = useState<WtPlace | null>(null);
  // L'écran laisse de la place à ce qui se dit dessous : sur une tablette, et sur un petit téléphone.
  const screen = Math.min(width, height * (framed ? 0.56 : 0.4));
  const seats = session.places.length + (session.mayInvite ? 1 : 0);
  const plan = seatPlan(Math.max(1, seats), framed ? Math.min(width, 700) : width, framed ? 112 : 96);
  const seat = { width: plan.width };
  return (
    <View style={[st.hall, framed ? st.framed : { paddingTop: insets.top + 6, paddingLeft: gutters.left, paddingRight: gutters.right }]}>
      <SkinFade role="bg3" at={LIGHT_AT} alphas={LIGHT} style={StyleSheet.absoluteFill} />
      <View style={[st.screen, { width: screen, height: Math.round((screen * 9) / 16), boxShadow: `0px 0px 90px 4px ${glow}4d` }]}>
        {program?.backdrop ? <Image source={program.backdrop} style={StyleSheet.absoluteFill} contentFit="cover" transition={260} accessible={false} />
          : program?.poster ? <Image source={program.poster} style={StyleSheet.absoluteFill} contentFit="contain" transition={260} accessible={false} />
          : program === null ? <Txt tone="ink3" center style={st.off}>{session.waitingHidden ? "" : t("hallNoProgram")}</Txt> : null}
      </View>
      <View style={[st.seats, { width: plan.perRow * plan.width + (plan.perRow - 1) * SEAT_GAP }]}>
        {session.places.map((place) => <MemberSeat key={place.userId} place={place} style={seat} onKick={place.canKick ? setHeld : undefined} />)}
        {session.places.length === 0 ? <MemberSeat place={me(session, t("you"))} style={seat} /> : null}
        {session.mayInvite ? <InviteSeat style={seat} onPress={openInvite} /> : null}
      </View>
      <PlaceSheet place={held} onClose={() => setHeld(null)} />
    </View>
  );
}

const openInvite = () => setRoomSheet("invite");

/** Ma place dans une salle fermée. */
const me = (session: WtSessionView, name: string): WtPlace => ({
  userId: session.selfId ?? "me", name: session.selfName ?? name, isSelf: true, isHost: false, status: "none", stateKey: "seatReady",
  face: { color: "", initial: "" }, invited: false, away: false, canKick: false,
});

/** La lueur de l'écran : au milieu de la salle, éteinte vers les bords. */
const LIGHT_AT = [0, 0.4, 0.75, 1] as const;
const LIGHT = [0.1, 0.62, 0.2, 0] as const;

const st = StyleSheet.create({
  hall: { backgroundColor: NIGHT, overflow: "hidden", alignItems: "center" },
  framed: { borderRadius: 26, borderCurve: "continuous", paddingTop: 24, paddingHorizontal: 30 },
  screen: { borderRadius: 6, overflow: "visible", backgroundColor: "#0b0a09", alignItems: "center", justifyContent: "center" },
  off: { paddingHorizontal: 24 },
  seats: { flexDirection: "row", flexWrap: "wrap", justifyContent: "center", gap: SEAT_GAP, marginTop: 18 },
});
