import { useCallback, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useSharedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { ClockVeil } from "@/auth/gate/ClockVeil";
import { KeyboardAvoidingArea } from "@/components/ui/KeyboardAvoidingArea";
import { Button, GiantTitle, Gutter, SkinProvider, Txt, useGutters, useKitSize } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { useShellInsets } from "@/kit/shell";

interface RapidPageProps {
  title: string;
  lead?: string;
  back: { label: string; onPress: () => void };
  children: ReactNode;
  /** Ce qui suit la page sur téléphone, et se met à côté sur une tablette couchée. */
  beside?: ReactNode;
  /** L'entrée de l'app : ni barre ni colonne autour. */
  alone?: boolean;
}

/** Une page de la connexion rapide : un retour, un titre, une phrase, puis ce qu'on y fait. */
export function RapidPage(props: RapidPageProps) {
  return <SkinProvider><Page {...props} /></SkinProvider>;
}

/** Du bord de l'heure au bouton de retour, et du bouton au titre. */
const BACK = { gap: 6, height: 40, foot: 16 } as const;

function Page({ title, lead, back, children, beside, alone = false }: RapidPageProps) {
  const safe = useSafeAreaInsets();
  const shell = useShellInsets();
  const { left } = useGutters();
  const { wide } = useKitSize();
  const top = Math.max(safe.top, 16);
  const scrollY = useSharedValue(0);
  const follow = useCallback((y: number) => {
    "worklet";
    scrollY.value = y;
  }, [scrollY]);
  return (
    <>
      <KeyboardAvoidingArea>
        <View style={st.fill}>
          <ScreenScroll
            onScrollY={follow}
            contentContainerStyle={{ paddingTop: top + BACK.gap + BACK.height + BACK.foot, paddingBottom: alone ? safe.bottom + 32 : shell.bottom }}
          >
            <Gutter>
              <GiantTitle size="page">{title}</GiantTitle>
              {lead ? <Txt tone="ink2" style={st.lead}>{lead}</Txt> : null}
              {wide && beside ? (
                <View style={st.columns}>
                  <View style={st.first}>{children}</View>
                  <View style={st.second}>{beside}</View>
                </View>
              ) : <View style={st.body}>{children}{beside}</View>}
            </Gutter>
          </ScreenScroll>
        </View>
      </KeyboardAvoidingArea>
      <ClockVeil top={top} scrollY={scrollY} typing={false} />
      <View style={[st.back, { top: top + BACK.gap, left: left - 4 }]}>
        <Button kind="glass" size="small" icon="arrow_left-bold" onPress={back.onPress} style={st.pill}>{back.label}</Button>
      </View>
    </>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  lead: { marginTop: 10, maxWidth: 560 },
  body: { marginTop: 24, gap: 22 },
  columns: { marginTop: 24, flexDirection: "row", gap: 44 },
  first: { width: 400, flexShrink: 1, gap: 22 },
  second: { flex: 1, maxWidth: 560 },
  back: { position: "absolute" },
  pill: { height: BACK.height, borderRadius: BACK.height / 2 },
});
