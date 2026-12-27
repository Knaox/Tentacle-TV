/** La suite d'une collection : demandée un peu avant qu'on arrive au bout ; un bouton reste si elle ne vient pas. */
import { memo, useEffect } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button } from "@/kit";
import { useViewScope } from "../act/ViewScope";
import type { ViewMore } from "../types";
import { useNear } from "../view/scrollSteps";

interface MoreFootProps { next: ViewMore | null; loading: boolean; at: string; kind: "list" | "grid" }

export const MoreFoot = memo(function MoreFoot({ next, loading, at, kind }: MoreFootProps) {
  const { t } = useTranslation("extensionViews");
  const { more } = useViewScope();
  const { near, ref, check } = useNear(false, 0.6);
  useEffect(() => { if (near && next && !loading) more(at, next, kind); }, [near, next, loading, more, at, kind]);
  if (!next) return null;
  return (
    <View ref={ref} collapsable={false} onLayout={check} style={st.foot}>
      <Button busy={loading} onPress={() => more(at, next, kind)}>{t("more")}</Button>
    </View>
  );
});

const st = StyleSheet.create({ foot: { alignItems: "center", marginTop: 24 } });
