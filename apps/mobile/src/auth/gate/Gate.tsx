import type { ReactNode } from "react";
import { ScrollView, StyleSheet, View, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { KeyboardAvoidingArea } from "@/components/ui/KeyboardAvoidingArea";
import { GiantTitle, SkinProvider, Txt, useKitSize, useSkin, type KitSize } from "@/kit";
import { GateMascot } from "./GateMascot";
import { useFormInReach } from "./useFormInReach";

/** Le titre d'une porte, un cran sous celui d'une page. */
const TITLE_MAX = 60;
/** Le formulaire ne s'étire pas sur une tablette. */
const FORM_WIDTH = 460;

interface GateProps {
  title: string;
  /** La phrase sous le titre : à qui on parle, ou quoi faire. */
  lead?: string;
  /** On tape un mot de passe : la mascotte ferme les yeux. */
  shy?: boolean;
  /** Un long formulaire : sur téléphone la mascotte se fait petite, pour que tout tienne à l'écran. */
  long?: boolean;
  children: ReactNode;
}

interface GateShape {
  page: ViewStyle;
  art: ViewStyle;
  mascot: number;
  body: ViewStyle;
  /** La largeur que le titre peut prendre. */
  room: number;
}

/** Trois mises en page, celles de la maquette : le téléphone, la tablette couchée (la mascotte en face), debout. */
function gateShape({ pad, wide, width, height }: KitSize, insets: { top: number; bottom: number }, long: boolean): GateShape {
  if (wide) {
    const room = Math.round((width - 2 * 80 - 40) * (1.1 / 2.1));
    return {
      page: { flexDirection: "row-reverse", alignItems: "center", gap: 40, paddingHorizontal: 80, paddingVertical: 60 },
      art: { flex: 1, alignItems: "center" },
      mascot: Math.min(height * 0.56, 460),
      body: { width: room },
      room,
    };
  }
  if (pad) {
    const room = width - 2 * 80;
    return {
      page: { justifyContent: "center", paddingHorizontal: 80, paddingTop: insets.top + 80, paddingBottom: insets.bottom + 80, gap: 40 },
      art: { width: "100%", maxWidth: FORM_WIDTH, alignItems: "center" },
      mascot: Math.min(height * 0.3, 340),
      body: {},
      room,
    };
  }
  const mascot = long ? Math.max(96, Math.min(height * 0.14, 140)) : Math.min(height * 0.3, 240);
  return {
    page: { justifyContent: "flex-end", paddingHorizontal: 20, paddingTop: insets.top, paddingBottom: insets.bottom + 24 },
    art: { flex: 1, minHeight: Math.min(mascot, 170), alignItems: "center", justifyContent: "center" },
    mascot,
    body: {},
    room: width - 40,
  };
}

/**
 * La PORTE D'ENTRÉE de l'app — serveur, connexion, inscription, mot de passe oublié : la mascotte, une phrase, un
 * formulaire. Sur téléphone le formulaire est au pouce, en bas ; clavier ouvert, il remonte jusqu'à son bouton et la
 * page défile, rien n'est coupé.
 */
export function Gate(props: GateProps) {
  return (
    <SkinProvider>
      <GatePage {...props} />
    </SkinProvider>
  );
}

function GatePage({ title, lead, shy = false, long = false, children }: GateProps) {
  const { styles } = useSkin();
  const shape = gateShape(useKitSize(), useSafeAreaInsets(), long);
  const reach = useFormInReach();
  return (
    <Animated.View style={[st.fill, styles.fill.bg]}>
      <KeyboardAvoidingArea>
        <ScrollView
          {...reach}
          contentContainerStyle={[st.page, shape.page]}
          keyboardShouldPersistTaps="handled"
          keyboardDismissMode="interactive"
          showsVerticalScrollIndicator={false}
          alwaysBounceVertical={false}
        >
          <View style={shape.art}><GateMascot size={shape.mascot} shy={shy} /></View>
          <View style={shape.body}>
            <GiantTitle size="page" max={TITLE_MAX} width={shape.room} lines={3}>{title}</GiantTitle>
            {lead ? <Txt tone="ink2" style={st.lead}>{lead}</Txt> : null}
            <View style={st.form}>{children}</View>
          </View>
        </ScrollView>
      </KeyboardAvoidingArea>
    </Animated.View>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  page: { flexGrow: 1 },
  lead: { marginTop: 12 },
  form: { marginTop: 22, gap: 16, width: "100%", maxWidth: FORM_WIDTH },
});
