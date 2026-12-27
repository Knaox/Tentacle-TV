/** Une note demandée par la vue : ses bornes, son pas, son envoi. Sur dix, ce sont les étoiles de l'app ; sinon un curseur. */
import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Slider, TextLink, Txt } from "@/kit";
import { TenStars } from "@/components/rating/TenStars";
import { useViewScope } from "../act/ViewScope";
import { shownNumber } from "../fields/values";
import type { NodeOf } from "../types";

export const RatingNode = memo(function RatingNode({ node, at }: { node: NodeOf<"rating">; at: string }) {
  const { t, i18n } = useTranslation("extensionViews");
  const { act } = useViewScope();
  const { label, value, min, max, step, submit, clear } = node;
  const [held, setHeld] = useState(value);
  useEffect(() => setHeld(value), [value]);
  const send = (score: number | null) => {
    setHeld(score);
    if (score !== null) act(submit, { at, values: { value: score } });
    else if (clear) act(clear, { at });
  };
  const stars = max === 10 && step >= 1;
  const shown = held ?? min;
  return (
    <View style={st.rating}>
      <View style={st.head}>
        <Txt kind="strong" style={st.grow}>{label ?? t("rate")}</Txt>
        {!stars && held !== null ? <Txt kind="strong" num>{shownNumber(held, i18n.language)}</Txt> : null}
      </View>
      {stars ? <TenStars score={held} onRate={send} />
        : <Slider value={shown} min={min} max={max} step={step} label={label ?? t("rate")} spoken={shownNumber(shown, i18n.language)} onChange={setHeld} onDone={send} />}
      {!stars && clear && held !== null ? <TextLink onPress={() => send(null)}>{t("clearRating")}</TextLink> : null}
    </View>
  );
});

const st = StyleSheet.create({ rating: { gap: 10 }, head: { flexDirection: "row", alignItems: "center", gap: 12 }, grow: { flex: 1 } });
