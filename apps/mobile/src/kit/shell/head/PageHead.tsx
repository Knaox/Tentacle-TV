/**
 * `<PageHead>` : le haut d'une page qui défile. Le retour à gauche, les gestes à droite dans une pilule de verre, et le nom de la
 * page entre les deux quand son grand titre est passé dessous. Il se pose APRÈS ce qui défile, et ne défile pas.
 *
 *   <ScreenScroll contentContainerStyle={{ paddingTop: usePageHeadRoom() }}>…</ScreenScroll>
 *   <PageHead title={name} actions={[{ key: "like", icon: "heart-regular", label: t("like"), onPress }]} more={items} />
 *
 * Titre et gestes ne peuvent pas se chevaucher : leur partage se calcule (`headGeometry`), il ne dépend d'aucun nom.
 */
import { memo, useRef, useState, type ReactNode } from "react";
import { StyleSheet, useWindowDimensions, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { Glass } from "../../components/Glass";
import { Press } from "../../components/Press";
import { RoundButton } from "../../components/RoundButton";
import { Spinner } from "../../components/Waiting";
import { Icon, type IconName } from "../../icons/Icon";
import { clamp } from "../../motion";
import { useScreenBack } from "../../navigation/useScreenBack";
import { Txt } from "../../text/Txt";
import { NO_SCENE, SkinProvider, useGutters, useKitSize, useSkin, type SkinFace } from "../../theme";
import { HeaderVeil } from "../HeaderVeil";
import { Menu } from "../menu/Menu";
import type { MenuItem } from "../menu/menuTypes";
import { useInkOver, useOwnPage } from "../pageUnder";
import { HEADER, headerFootprint } from "../useShellInsets";
import { actionsWidth, HEAD_ACTIONS, HEAD_PAD, splitActions, titleBox } from "./headGeometry";

export interface HeadAction {
  key: string;
  icon: IconName;
  /** VoiceOver, et la ligne du menu quand la place manque. */
  label: string;
  /** Une bascule : l'icône prend la couleur vive. */
  on?: boolean;
  busy?: boolean;
  disabled?: boolean;
  onPress: () => void;
}

export interface PageHeadProps {
  title: string;
  /** Du plus utile au moins utile : trois se voient sur un téléphone, « ⋯ » compris ; les suivants vont dedans. */
  actions?: readonly HeadAction[];
  /** Ce qui ne vit que sous « ⋯ ». */
  more?: readonly MenuItem[];
  /** Où l'on revient, quand ce n'est pas l'écran d'avant. `null` : pas de retour. */
  onBack?: (() => void) | null;
  /** La hauteur du grand titre dans la page : passé elle, le nom paraît ici. D'office, la fin de l'image, ou 60 points. */
  from?: number;
  /** Le défilement, quand la page n'emploie ni `ScreenScroll` ni `useScreenScroll`. */
  scrollY?: SharedValue<number>;
  /** Les couleurs de la page (un film, un album). */
  face?: SkinFace;
  /** À la place du titre : un champ, un segment. Il a la largeur entre le retour et les gestes. */
  children?: ReactNode;
}

/** Du haut de l'écran au premier contenu d'une page qui porte un `PageHead`. */
export function usePageHeadRoom(): number {
  return headerFootprint(useSafeAreaInsets().top, false) + 4;
}

export const PageHead = memo(function PageHead({ title, actions = NONE, more = NONE_MORE, onBack, from, scrollY, face, children }: PageHeadProps) {
  const { t } = useTranslation(["common", "cards"]);
  const { mode } = useSkin();
  const { pad } = useKitSize();
  const gutters = useGutters();
  const screen = useWindowDimensions().width;
  const { canGoBack, back } = useScreenBack();
  const own = useOwnPage();
  const page = scrollY ? { scrollY, edge: own.edge } : own;
  const height = headerFootprint(useSafeAreaInsets().top, false);
  const over = useInkOver(page, height - HEADER.foot - HEADER.height / 2) === "light" && mode === "light";

  const goBack = onBack === undefined ? (canGoBack ? back : null) : onBack;
  const left = pad ? gutters.left - 8 : 16;
  const right = pad ? gutters.right - 8 : 16;
  // La place vraie : une page d'hier est posée À CÔTÉ de la colonne d'iPad, une page refaite passe dessous.
  const [width, setWidth] = useState(screen - left - right);
  const { shown, tucked } = splitActions(actions, more.length, HEAD_ACTIONS[pad ? "pad" : "phone"]);
  const hidden = tucked.length > 0 || more.length > 0;
  const actionsRoom = actionsWidth(shown.length + (hidden ? 1 : 0));
  const [natural, setNatural] = useState(0);
  const box = titleBox(width, goBack ? HEADER.height : 0, actionsRoom, children ? width : natural);

  const { scrollY: scrolled, edge } = page;
  const name = useAnimatedStyle(() => {
    const at = from ?? (edge.value.at === NO_SCENE ? 60 : edge.value.at - height - 24);
    return { opacity: clamp((scrolled.value - at) / 40) };
  }, [scrolled, edge, from, height]);

  return (
    <>
      <HeaderVeil page={page} />
      <SkinProvider mode={over ? "dark" : mode} face={face}>
        <View pointerEvents="box-none" onLayout={(event) => setWidth(event.nativeEvent.layout.width)} style={[st.row, { top: height - HEADER.height - HEADER.foot, left, right }]}>
          {goBack ? <RoundButton kind="glass" size={HEADER.height} icon="arrow_left-bold" label={t("back")} onPress={goBack} /> : null}
          {children ? (
            <View style={[st.title, { left: box.left, width: box.width }]}>{children}</View>
          ) : (
            <>
              {/* Sa largeur naturelle, mesurée à part : celle qu'on voit dépend de la place. */}
              <View pointerEvents="none" style={st.ruler} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
                <View onLayout={(event) => setNatural(Math.ceil(event.nativeEvent.layout.width) + 1)}><Txt kind="strong" lines={1}>{title}</Txt></View>
              </View>
              <Animated.View
                pointerEvents="none" style={[st.title, { left: box.left, width: box.width }, name]}
                accessibilityElementsHidden importantForAccessibility="no-hide-descendants"
              >
                <Txt kind="strong" lines={1} center>{title}</Txt>
              </Animated.View>
            </>
          )}
          {actionsRoom > 0 ? <Actions shown={shown} tucked={tucked} more={more} hidden={hidden} width={actionsRoom} label={t("cards:moreActions")} /> : null}
        </View>
      </SkinProvider>
    </>
  );
});

const NONE: readonly HeadAction[] = [];
const NONE_MORE: readonly MenuItem[] = [];

function Actions({ shown, tucked, more, hidden, width, label }: { shown: HeadAction[]; tucked: HeadAction[]; more: readonly MenuItem[]; hidden: boolean; width: number; label: string }) {
  const button = useRef<View>(null);
  const [open, setOpen] = useState(false);
  const alone = shown.length + (hidden ? 1 : 0) === 1;
  const items: MenuItem[] = [
    ...tucked.map(({ key, icon, label: title, disabled, onPress }) => ({ key, icon, title, disabled, onPress })),
    ...more.map((item, i) => (i === 0 && tucked.length > 0 ? { ...item, apart: true } : item)),
  ];
  return (
    <View style={[st.actions, { width, paddingHorizontal: alone ? 0 : HEAD_PAD }]}>
      <Glass radius={HEADER.height / 2} interactive />
      {shown.map((one) => (
        <Press key={one.key} label={one.label} state={one.on === undefined ? undefined : { selected: one.on }} busy={one.busy} disabled={one.disabled} onPress={one.onPress} scale={0.9} style={st.action}>
          {one.busy ? <Spinner size={18} tone="ink" /> : <Icon name={one.icon} size={20} tone={one.on ? "key" : "ink"} />}
        </Press>
      ))}
      {hidden ? (
        <>
          <Press ref={button} label={label} state={{ expanded: open }} onPress={() => setOpen(true)} scale={0.9} style={st.action}><Icon name="dots_three-bold" size={20} /></Press>
          <Menu anchor={button} visible={open} onClose={() => setOpen(false)} label={label} items={items} />
        </>
      ) : null}
    </View>
  );
}

const st = StyleSheet.create({
  row: { position: "absolute", zIndex: 21, height: HEADER.height },
  title: { position: "absolute", top: 0, bottom: 0, justifyContent: "center" },
  ruler: { position: "absolute", left: 0, width: 2000, opacity: 0, alignItems: "flex-start" },
  actions: { position: "absolute", right: 0, top: 0, flexDirection: "row", height: HEADER.height, borderRadius: HEADER.height / 2 },
  action: { width: HEADER.height, height: HEADER.height, alignItems: "center", justifyContent: "center" },
});
