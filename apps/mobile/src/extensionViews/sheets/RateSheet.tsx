/** Noter un titre qu'une vue montre : la note du compte, celle de toute l'app. Elle s'écrit au serveur Tentacle, pas chez l'extension. */
import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { askOrRefuse, useCoreQuery } from "@tentacle-tv/api-client";
import { Bone, Title } from "@/kit";
import { Sheet, SheetBody, toast } from "@/kit/shell";
import { TenStars } from "@/components/rating/TenStars";

interface RateSheetProps { rating: { title: string; label: string } | null; onClose: (changed: boolean) => void }

export const RateSheet = memo(function RateSheet({ rating, onClose }: RateSheetProps) {
  const { t } = useTranslation("extensionViews");
  const [shown, setShown] = useState(rating);
  useEffect(() => { if (rating) setShown(rating); }, [rating]);
  const served = useCoreQuery(rating ? { domain: "extensions", type: "viewScore", title: rating.title } : null);
  const [score, setScore] = useState<number | null>(null);
  const answer = served.data?.score ?? null;
  useEffect(() => setScore(answer), [answer]);
  const rate = (next: number | null) => {
    if (!rating) return;
    const before = score;
    setScore(next);
    askOrRefuse({ domain: "extensions", type: "viewRate", title: rating.title, ...(next === null ? {} : { score: next }) }).then(
      () => { toast({ text: t("ratingSaved"), icon: "check-bold" }); onClose(true); },
      () => { setScore(before); toast({ text: t("callFailed"), icon: "warning_circle-bold" }); },
    );
  };
  return (
    <Sheet visible={rating !== null} onClose={() => onClose(false)} label={t("rate")}>
      <SheetBody>
        <Title size="card" lines={3}>{shown?.label ?? t("rate")}</Title>
        {/* La note posée se lit d'abord : des étoiles vides diraient « pas noté ». */}
        <View style={st.stars}>{served.status === "loading" && rating ? <Bone width={220} height={44} radius={22} /> : <TenStars score={score} onRate={rate} size={40} />}</View>
      </SheetBody>
    </Sheet>
  );
});

const st = StyleSheet.create({ stars: { alignItems: "center", marginTop: 22, marginBottom: 10 } });
