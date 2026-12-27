import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { Gutter, PageBelow, SkinProvider, useKitSize, useLook } from "@/kit";
import { ScreenScroll, useScreenBack } from "@/kit/navigation";
import { useShellInsets } from "@/kit/shell";
import { useTranslation } from "react-i18next";
import { useCoreFeature } from "@tentacle-tv/api-client";
import { FicheBar } from "@/components/detail/FicheBar";
import { ChatPanel } from "../chat/ChatPanel";
import { ReactionBubbles } from "../chat/ReactionBubbles";
import { useRoomSession } from "../session/roomStore";
import { ClosedHall } from "./ClosedHall";
import { HallAbout } from "./HallAbout";
import { HallStage } from "./HallStage";
import { NoHall } from "./NoHall";
import { useHallProgram } from "./useHallProgram";

/** Le temps laissé à la soirée pour s'ouvrir : un lien arrive souvent avant elle. */
const PATIENCE_MS = 8_000;

/**
 * « VOTRE GROUPE » : la salle. En haut, l'écran et les fauteuils, aux couleurs du film ; dessous, le titre au programme et
 * « Lancer pour tous ». Sur tablette, la conversation est à côté. Sans groupe, la même salle attend qu'on l'ouvre.
 */
export function HallScreen() {
  const program = useHallProgram();
  const picture = program?.backdrop ?? program?.poster;
  const face = useLook(program && picture ? { id: `hall:${program.id}`, pictures: [picture] } : { id: "" });
  const { t } = useTranslation("watchTogether");
  return (
    <SkinProvider face={face}>
      <Hall program={program} />
      <FicheBar title={t("yourRoom")} face={face} />
    </SkinProvider>
  );
}

function Hall({ program }: { program: ReturnType<typeof useHallProgram> }) {
  const session = useRoomSession();
  const { pad, wide } = useKitSize();
  const insets = useShellInsets();
  const hasChat = useCoreFeature("watchTogether.chat");
  const { back } = useScreenBack();
  const [patient, setPatient] = useState(true);
  useEffect(() => {
    const timer = setTimeout(() => setPatient(false), PATIENCE_MS);
    return () => clearTimeout(timer);
  }, []);

  if (!session || session.access === null || !session.mayJoin) return <NoHall waiting={patient && (!session || session.access === null)} onBack={back} />;
  const open = session.isInGroup;
  const about = open ? <HallAbout session={session} program={program} chatBeside={pad && hasChat} /> : <ClosedHall session={session} />;
  if (!pad) {
    return (
      <>
        <ScreenScroll>
          <HallStage session={session} program={program} />
          <PageBelow><Gutter style={st.below}>{about}</Gutter></PageBelow>
        </ScreenScroll>
        {open && hasChat ? <ReactionBubbles bottom={insets.bottom + 90} /> : null}
      </>
    );
  }
  const talk = open && hasChat ? <ChatPanel style={wide ? st.talk : st.talkBelow} /> : null;
  return (
    <ScreenScroll belowHeader liftWithKeyboard>
      <Gutter style={st.pad}>
        <HallStage session={session} program={program} framed />
        <View style={wide ? st.columns : st.stacked}>
          <View style={wide ? st.left : null}>{about}</View>
          {talk ? <View style={wide ? st.right : null}>{talk}</View> : null}
        </View>
      </Gutter>
    </ScreenScroll>
  );
}

const st = StyleSheet.create({
  below: { paddingTop: 14, paddingBottom: 20 },
  pad: { paddingTop: 6, paddingBottom: 30 },
  columns: { flexDirection: "row", gap: 40, marginTop: 28 },
  stacked: { gap: 28, marginTop: 28 },
  left: { flex: 1.25, minWidth: 0 },
  right: { flex: 1, minWidth: 0 },
  talk: { flex: 0, height: 420 },
  talkBelow: { flex: 0, height: 440 },
});
