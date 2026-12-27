/** VOS COULEURS : un thème prêt ou le sien, vu en direct sur la page qu'on tient ; et ce qu'un film a le droit d'en faire. Tout se calcule au moteur. */
import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { AppearanceReadyTheme } from "@tentacle-tv/core/generated/AppearanceReadyTheme";
import type { AppearanceSkin } from "@tentacle-tv/core/generated/AppearanceSkin";
import type { AppearanceThemes } from "@tentacle-tv/core/generated/AppearanceThemes";
import { Bone, Panel, Press, Segmented, Slider, Title, Txt, useKitSize, useSkin } from "@/kit";
import { NoPull } from "@/kit/navigation";
import { haptic } from "@/utils/haptics";
import { ThemeCode } from "./ThemeCode";
import { TryFilms } from "./TryFilms";
import { sameSkin, useThemeChoice } from "./useThemeChoice";
import Animated from "react-native-reanimated";

/** Une couleur vive presque grise n'a pas de teinte à montrer : lui en choisir une la réveille (la règle du bureau). */
const WAKES_UNDER = 0.05;
const AWAKE = 0.15;

export function ColorsSection() {
  const { t } = useTranslation(["settingsMobile", "mueSettings", "mue"]);
  const { data: themes } = useCoreQuery({ domain: "appearance", type: "themes" } as const);
  const { choice, preview, keep, setFilmMode } = useThemeChoice();
  // Le thème tenu en ce moment : celui du doigt, puis celui que le moteur a gardé.
  const [held, setHeld] = useState<AppearanceSkin | null>(null);
  const skin = held ?? choice?.theme.skin;
  const wearIt = useCallback((next: AppearanceSkin) => { setHeld(next); void preview({ place: "own", theme: next }); }, [preview]);
  const keepIt = useCallback((next: AppearanceSkin) => { wearIt(next); void keep(next).then(() => setHeld(null)); }, [wearIt, keep]);
  if (!themes || !skin || !choice) return <View style={st.waiting}>{[0, 1].map((i) => <Bone key={i} height={104} radius={18} rank={i} />)}</View>;
  return (
    <>
      <View style={st.themes}>
        {themes.ready.map((theme) => (
          <ReadyTheme key={theme.code} theme={theme} name={t(`mue:theme.${theme.ready ?? "custom"}` as "mue:theme.ink")} on={sameSkin(theme.skin, skin)} onPress={keepIt} />
        ))}
      </View>
      <Panel loose>
        <View style={st.sliders}>
          <Hue name={t("mueSettings:theme.ground")} value={skin.hue} track={themes.hueTrack} edit={(hue) => ({ ...skin, hue })} onMove={wearIt} onDone={keepIt} />
          <Hue
            name={t("mueSettings:theme.key")} value={skin.keyHue} track={themes.hueTrack} onMove={wearIt} onDone={keepIt}
            edit={(keyHue) => ({ ...skin, keyHue, keyChroma: skin.keyChroma < WAKES_UNDER ? AWAKE : skin.keyChroma })}
          />
          <Level name={t("mueSettings:theme.strength")} value={skin.chroma} min={0} max={themes.maxChroma} edit={(chroma) => ({ ...skin, chroma })} onMove={wearIt} onDone={keepIt} />
          <Level name={t("mueSettings:theme.light")} value={skin.keyLight} min={themes.minKeyLight} max={themes.maxKeyLight} edit={(keyLight) => ({ ...skin, keyLight })} onMove={wearIt} onDone={keepIt} />
        </View>
        <ThemeCode code={choice.theme.code} example={themes.ready[0]?.code ?? ""} onUse={keepIt} />
      </Panel>
      <Title size="section" style={st.film}>{t("mueSettings:entries.filmColors.label")}</Title>
      <Txt tone="ink2" style={st.filmNote}>{t(`me.film_${choice.filmMode}`)}</Txt>
      <Segmented
        label={t("mueSettings:entries.filmColors.label")} value={choice.filmMode} onChange={setFilmMode}
        options={[{ key: "keep", label: t("me.filmKeep") }, { key: "blend", label: t("mue:film.blend") }, { key: "take", label: t("me.filmTake") }]}
      />
      <TryFilms filmMode={choice.filmMode} onTry={preview} />
    </>
  );
}

interface EditProps {
  name: string;
  value: number;
  edit: (value: number) => AppearanceSkin;
  onMove: (skin: AppearanceSkin) => void;
  onDone: (skin: AppearanceSkin) => void;
}

function Hue({ track, ...rest }: EditProps & { track: AppearanceThemes["hueTrack"] }) {
  return <Edit {...rest} min={0} max={359} track={track as unknown as [string, string, ...string[]]} />;
}

const Level = (props: EditProps & { min: number; max: number }) => <Edit {...props} />;

function Edit({ name, value, min, max, track, edit, onMove, onDone }: EditProps & { min: number; max: number; track?: [string, string, ...string[]] }) {
  const { pad } = useKitSize();
  return (
    <View style={pad ? st.half : st.whole}>
      <Txt kind="chip" tone="ink2">{name}</Txt>
      <NoPull><Slider value={value} min={min} max={max} label={name} track={track} onChange={(next) => onMove(edit(next))} onDone={(next) => onDone(edit(next))} /></NoPull>
    </View>
  );
}

/** Un thème prêt, dans SES couleurs : sa page, un bouton, deux lignes. */
const ReadyTheme = memo(function ReadyTheme({ theme, name, on, onPress }: { theme: AppearanceReadyTheme; name: string; on: boolean; onPress: (skin: AppearanceSkin) => void }) {
  const { mode, styles } = useSkin();
  const colors = theme[mode];
  return (
    <Press role="radio" state={{ checked: on }} label={name} scale={0.96} onPress={() => { haptic("select"); onPress(theme.skin); }} style={st.theme}>
      <Animated.View key={String(on)} style={[st.ring, on ? styles.edge.key : st.noRing]}>
        <LinearGradient colors={[colors.surface3, colors.surface0]} style={st.mini}>
          <View style={[st.key, { backgroundColor: colors.accent }]} />
          <View style={[st.line, { width: "82%", backgroundColor: colors.fillMedium }]} />
          <View style={[st.line, { width: "54%", backgroundColor: colors.fillMedium }]} />
        </LinearGradient>
      </Animated.View>
      <Txt kind="cardNote" tone={on ? "ink" : "ink2"} center lines={1}>{name}</Txt>
    </Press>
  );
});

const st = StyleSheet.create({
  waiting: { gap: 14 },
  themes: { flexDirection: "row", flexWrap: "wrap", marginHorizontal: -4, rowGap: 12, marginBottom: 16 },
  theme: { width: "25%", paddingHorizontal: 4, gap: 5 },
  ring: { borderRadius: 18, borderWidth: 2.5, padding: 3 },
  noRing: { borderColor: "transparent" },
  mini: { height: 66, borderRadius: 12, padding: 9, justifyContent: "flex-end", gap: 5 },
  key: { width: "68%", height: 11, borderRadius: 6 },
  line: { height: 4, borderRadius: 2 },
  sliders: { flexDirection: "row", flexWrap: "wrap", columnGap: 24, rowGap: 6 },
  whole: { width: "100%" },
  half: { flexGrow: 1, flexBasis: "44%" },
  film: { marginTop: 30 },
  filmNote: { marginTop: 8, marginBottom: 14, maxWidth: 560 },
});
