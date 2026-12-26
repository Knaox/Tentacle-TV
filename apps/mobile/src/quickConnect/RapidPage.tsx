import { useCallback, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { ClockVeil } from "@/auth/gate/ClockVeil";
import { GateMascot } from "@/auth/gate/GateMascot";
import { GateButtonPlace, useFormInReach } from "@/auth/gate/useFormInReach";
import { KeyboardAvoidingArea } from "@/components/ui/KeyboardAvoidingArea";
import { Button, GiantTitle, Gutter, SkinProvider, Txt, useGutters, useKitSize, useSkin } from "@/kit";
import { PullGuard, useScreenScroll } from "@/kit/navigation";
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
  const { wide, height } = useKitSize();
  const { styles } = useSkin();
  const top = Math.max(safe.top, 16);
  /** Le bas du bouton de retour : ce qui défile s'efface avant de passer dessous. */
  const head = top + BACK.gap + BACK.height;
  const { ref, onScroll, scrollEventThrottle, scrollY } = useScreenScroll();
  const { button, scroll } = useFormInReach(head);
  const { ref: own, ...reach } = scroll;
  const both = useCallback((view: Animated.ScrollView | null) => {
    ref(view as Animated.ScrollView);
    own.current = view;
  }, [ref, own]);
  return (
    // Le fond va jusque sous le clavier : ses coins ronds laissent voir ce qu'il y a derrière.
    <Animated.View style={[st.fill, styles.fill.bg]}>
      <View style={[st.back, { top: top + BACK.gap, left: left - 4 }]}>
        <Button kind="glass" size="small" icon="arrow_left-bold" onPress={back.onPress} style={st.pill}>{back.label}</Button>
      </View>
      <KeyboardAvoidingArea>
        <PullGuard>
          <Animated.ScrollView
            {...reach}
            ref={both}
            onScroll={onScroll}
            scrollEventThrottle={scrollEventThrottle}
            showsVerticalScrollIndicator={false}
            keyboardShouldPersistTaps="handled"
            keyboardDismissMode="on-drag"
            style={st.fill}
            contentContainerStyle={{ paddingTop: head + BACK.foot, paddingBottom: alone ? safe.bottom + 32 : shell.bottom }}
          >
            <GateButtonPlace.Provider value={button}>
              <Gutter>
                <GiantTitle size="page">{title}</GiantTitle>
                {lead ? <Txt tone="ink2" style={st.lead}>{lead}</Txt> : null}
                {wide && (beside || alone) ? (
                  <View style={st.columns}>
                    <View style={st.first}>{children}</View>
                    {/* À l'entrée, la mascotte se tient en face, comme sur la connexion. */}
                    {alone ? <View style={st.art}><GateMascot size={Math.min(height * 0.5, 420)} shy={false} /></View> : <View style={st.second}>{beside}</View>}
                  </View>
                ) : <View style={st.body}>{children}{beside}</View>}
              </Gutter>
            </GateButtonPlace.Provider>
          </Animated.ScrollView>
        </PullGuard>
      </KeyboardAvoidingArea>
      <ClockVeil top={head} scrollY={scrollY} typing={false} />
    </Animated.View>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  lead: { marginTop: 10, maxWidth: 560 },
  body: { marginTop: 24, gap: 22 },
  columns: { marginTop: 24, flexDirection: "row", gap: 44 },
  first: { width: 400, flexShrink: 1, gap: 22 },
  second: { flex: 1, maxWidth: 560 },
  art: { flex: 1, alignItems: "center", justifyContent: "center" },
  back: { position: "absolute", zIndex: 2 },
  pill: { height: BACK.height, borderRadius: BACK.height / 2 },
});
