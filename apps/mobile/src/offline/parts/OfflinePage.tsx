import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { GiantTitle, Gutter, RoundButton, SkinProvider, useGutters, useKitSize } from "@/kit";
import { ScreenScroll, useScreenBack } from "@/kit/navigation";
import { HeaderVeil } from "@/kit/shell/HeaderVeil";
import { useOwnPage } from "@/kit/shell/pageUnder";
import { HEADER, headerFootprint } from "@/kit/shell/useShellInsets";

/** Une page du hors ligne : son nom en grand, un retour quand on y est venu, et ce qui défile dessous. */
export const OfflinePage = memo(function OfflinePage({ title, children }: { title: string; children: ReactNode }) {
  return <SkinProvider><Page title={title}>{children}</Page></SkinProvider>;
});

function Page({ title, children }: { title: string; children: ReactNode }) {
  const { t } = useTranslation("common");
  const safe = useSafeAreaInsets().top;
  const { pad } = useKitSize();
  const { left } = useGutters();
  const { canGoBack, back } = useScreenBack();
  const page = useOwnPage();
  const head = headerFootprint(safe, pad && !canGoBack);
  return (
    <View style={st.fill}>
      <ScreenScroll contentContainerStyle={{ paddingTop: head + (pad ? 14 : 4) }}>
        <Gutter>
          <GiantTitle size="page">{title}</GiantTitle>
          {children}
        </Gutter>
      </ScreenScroll>
      <HeaderVeil page={page} />
      {canGoBack ? (
        <View pointerEvents="box-none" style={[st.back, { top: head - HEADER.height - HEADER.foot, left: pad ? left - 8 : 16 }]}>
          <RoundButton kind="glass" size={HEADER.height} icon="arrow_left-bold" label={t("back")} onPress={back} />
        </View>
      ) : null}
    </View>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  back: { position: "absolute", zIndex: 21 },
});
