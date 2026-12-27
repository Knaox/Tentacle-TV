import { useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import type { ExtensionSection } from "@/hooks/useExtensionSections";
import { HEADER_COLLAPSE_SHIFT, useHeaderHeight } from "@/components/PersistentHeader";
import { useExpandChromeOnFocus, useScrollChromeValue } from "@/components/navigation/scrollChrome";
import { useThemedStyles, type AppTheme } from "@/theme";
import { ExtensionPane } from "./ExtensionPane";
import { SectionStrip } from "./SectionStrip";

/** Hauteur du bandeau avant sa première mesure (pilules de 44 pt + marges). */
const STRIP_FALLBACK_H = 52;

interface LegacyPanesProps {
  /** Les pages de l'extension montrée, et celle qu'on regarde. */
  sections: ExtensionSection[];
  active: ExtensionSection;
  /** Son nom, quand l'onglet ne le porte pas (plusieurs extensions). */
  pluginName?: string;
  onSelect: (id: string) => void;
}

/**
 * LE REPLI : les pages d'une extension qui ne sert pas de vues (ou d'un serveur qui ne les relaie pas), en WebView, telles
 * qu'avant. Un volet par page, conservé une fois visité.
 *
 * Le bandeau suit le repli du chrome : quand la page défile vers le bas, il glisse sous l'en-tête et les volets montent
 * prendre sa place, plus les huit points dont l'en-tête lui-même remonte, en TRANSLATION seulement. Les volets sont posés en
 * absolu, de la hauteur du bandeau jusqu'à autant SOUS le bord bas : la WebView ne se redimensionne jamais, et la page
 * réserve cette hauteur en plus de la barre (`chromeBottomExtra`).
 */
export function LegacyPanes({ sections, active, pluginName, onSelect }: LegacyPanesProps) {
  const headerH = useHeaderHeight();
  const st = useThemedStyles(makeStyles);
  useExpandChromeOnFocus();
  const fallback = useSharedValue(0);
  const collapsed = useScrollChromeValue() ?? fallback;
  const hasStrip = sections.length > 1;
  const [stripH, setStripH] = useState(STRIP_FALLBACK_H);
  const stripSlot = hasStrip ? stripH : 0;
  const slide = stripSlot + HEADER_COLLAPSE_SHIFT;
  const slideStyle = useAnimatedStyle(() => ({ transform: [{ translateY: -collapsed.value * slide }] }), [slide]);
  const fadeStyle = useAnimatedStyle(() => ({ opacity: 1 - collapsed.value }));
  const [visited, setVisited] = useState<readonly ExtensionSection[]>([active]);
  useEffect(() => setVisited((was) => (was.some(({ id }) => id === active.id) ? was : [...was, active])), [active]);
  return (
    <View style={[st.root, { paddingTop: headerH }]}>
      <View style={st.body}>
        {hasStrip && (
          <Animated.View style={[st.strip, slideStyle, fadeStyle]} onLayout={(e) => setStripH(Math.round(e.nativeEvent.layout.height))}>
            <SectionStrip sections={sections} activeId={active.id} pluginName={pluginName} onSelect={onSelect} />
          </Animated.View>
        )}
        <Animated.View style={[st.panes, { top: stripSlot, bottom: -slide }, slideStyle]}>
          {(visited.some(({ id }) => id === active.id) ? visited : [...visited, active]).map((section) => (
            <ExtensionPane key={section.id} section={section} active={section.id === active.id} chromeBottomExtra={slide} />
          ))}
        </Animated.View>
      </View>
    </View>
  );
}

const makeStyles = (t: AppTheme) =>
  StyleSheet.create({
    root: { flex: 1, backgroundColor: t.colors.surface.s0 },
    body: { flex: 1, overflow: "hidden" as const },
    strip: { position: "absolute" as const, top: 0, left: 0, right: 0, zIndex: 1 },
    panes: { position: "absolute" as const, left: 0, right: 0, overflow: "hidden" as const },
  });
