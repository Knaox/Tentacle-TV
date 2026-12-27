import { memo, useEffect, useState } from "react";
import { AccessibilityInfo, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import type { ProblemActionKey } from "@tentacle-tv/core/generated/ProblemActionKey";
import type { ProblemModel } from "@tentacle-tv/core/generated/ProblemModel";
import { Button, GiantTitle, RoundButton, Txt } from "@/kit";
import { useProblemText } from "@/components/problems/useProblemText";
import { recordProblem } from "@/problems/problemJournalStore";
import { copyToClipboard } from "@/utils/clipboard";
import { DarkButton } from "../chrome/DarkButton";
import type { PlayerLayout } from "../screenTokens";
import { Backdrop } from "./Backdrop";
import { CenterPage } from "./CenterPage";

interface Props {
  layout: PlayerLayout;
  problem: ProblemModel;
  item: PlaybackWatchItem | null;
  onAction: (key: ProblemActionKey) => void;
  onClose: () => void;
}

/** Ça n'a pas marché : quoi, pourquoi, quoi faire — et les détails à transmettre, repliés. */
export const ProblemPage = memo(function ProblemPage({ layout, problem, item, onAction, onClose }: Props) {
  const { t } = useTranslation(["errors", "player"]);
  const text = useProblemText(problem);
  const [open, setOpen] = useState(false);
  const [copied, setCopied] = useState(false);
  useEffect(() => { AccessibilityInfo.announceForAccessibility(text.announcement); }, [text.announcement]);
  // Chaque message montré entre au journal de l'app (« Signaler un problème »).
  useEffect(() => { recordProblem(problem, { detailLines: text.details }); }, [problem, text.details]);
  return (
    <View style={StyleSheet.absoluteFill}>
      <Backdrop image={item?.posterUrl ?? null} light={0.3} />
      <CenterPage layout={layout}>
        <GiantTitle size="page" max={48} lines={3} center>{text.title}</GiantTitle>
        <Txt center color="rgba(255, 255, 255, 0.88)" style={st.reason}>{text.reason}</Txt>
        {text.hint ? <Txt kind="note" center color="rgba(255, 255, 255, 0.7)">{text.hint}</Txt> : null}
        <View style={st.actions}>
          {text.actions.map(({ key, label }, rank) => (rank === 0
            ? <Button key={key} kind="white" onPress={() => onAction(key)}>{label}</Button>
            : <DarkButton key={key} onPress={() => onAction(key)}>{label}</DarkButton>
          ))}
        </View>
        {text.details.length > 0 ? (
          <Button kind="quiet" size="small" onPress={() => setOpen((was) => !was)}>{t(open ? "errors:detailsHide" : "errors:details")}</Button>
        ) : null}
        {open ? (
          <View style={st.details}>
            {[...text.details, text.code].map((line) => <Txt key={line} kind="note" selectable color="rgba(255, 255, 255, 0.75)">{line}</Txt>)}
            <Button size="small" icon={copied ? "check-bold" : "copy-regular"} onPress={() => { void copyToClipboard(text.copy); setCopied(true); }} style={st.copy}>
              {t(copied ? "errors:detailsCopied" : "errors:copyDetails")}
            </Button>
          </View>
        ) : null}
      </CenterPage>
      <View style={[st.close, { top: layout.top, left: layout.left - 12 }]}>
        <RoundButton icon="caret_down-bold" label={t("player:mobile.close")} kind="quiet" onPress={onClose} />
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  reason: { marginTop: 12, marginBottom: 6 },
  actions: { flexDirection: "row", flexWrap: "wrap", justifyContent: "center", gap: 10, marginTop: 20, marginBottom: 12 },
  details: { alignSelf: "stretch", gap: 4, padding: 16, borderRadius: 18, backgroundColor: "rgba(255, 255, 255, 0.08)", marginTop: 6 },
  copy: { alignSelf: "flex-start", marginTop: 8 },
  close: { position: "absolute" },
});
