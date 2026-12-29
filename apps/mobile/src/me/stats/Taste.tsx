/** CE QUE VOUS AIMEZ : les titres qui pèsent dans les recommandations et pourquoi, les avis donnés, et ce qui attend dans Ma liste. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeature } from "@tentacle-tv/api-client";
import type { SheetTaste } from "@tentacle-tv/core/generated/SheetTaste";
import { Button, Tag, Txt } from "@/kit";
import { useSay } from "@/utils/said";
import { Block } from "./parts";
import { TitleRow } from "./Titles";

export const Taste = memo(function Taste({ taste: { loved, signals }, waiting }: { taste: SheetTaste; waiting: number | null }) {
  const { t } = useTranslation("stats");
  const { sayAll } = useSay();
  const router = useRouter();
  const refines = useCoreFeature("discovery.refine");
  const refine = refines ? <Button size="small" icon="sliders_horizontal-regular" onPress={() => router.push({ pathname: "/for-you", params: { section: "refine" } })} style={st.refine}>{t("tasteRefine")}</Button> : null;
  return (
    <>
      {loved.length === 0 ? (
        <Block title={t("tasteTitle")}><Txt tone="ink2">{t("tasteUnavailable")}</Txt>{refine}</Block>
      ) : (
        <Block title={t("tasteTitle")} note={t("tasteHint")}>
          <TitleRow titles={loved} />
          <View style={st.signals}>{signals.map((signal, i) => <Tag key={i}>{sayAll(signal)}</Tag>)}</View>
          {refine}
        </Block>
      )}
      {waiting !== null ? (
        <Block title={t("potentialTitle")} note={t("potentialBody", { count: waiting })}>
          <Button size="small" icon="bookmark_simple-regular" onPress={() => router.push("/watchlist")} style={st.list}>{t("potentialCta")}</Button>
        </Block>
      ) : null}
    </>
  );
});

const st = StyleSheet.create({ signals: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 16 }, refine: { alignSelf: "flex-start", marginTop: 16 }, list: { alignSelf: "flex-start" } });
