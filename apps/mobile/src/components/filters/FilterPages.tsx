/** Les pages de « Trier et filtrer » : un réglage à beaucoup de choix, dans la même feuille. */
import { type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { LibraryBrowseState } from "@tentacle-tv/core/generated/LibraryBrowseState";
import type { PlatformOption } from "@tentacle-tv/core/generated/PlatformOption";
import type { WallLanguage } from "@tentacle-tv/core/generated/WallLanguage";
import type { WallLanguages } from "@tentacle-tv/core/generated/WallLanguages";
import { Button, Lines, OptionRow, RoundButton, Slider, Title, Txt } from "@/kit";
import type { Browse } from "./useBrowse";

interface PageProps {
  state: LibraryBrowseState;
  apply: Browse["apply"];
  platforms: readonly PlatformOption[];
  languages: WallLanguages | null;
  onBack: () => void;
}

/** Les années d'un curseur : le cinéma parlant, puis cette année. */
const OLDEST = 1920;
const thisYear = () => new Date().getFullYear();
/** Les notes offertes ; en dessous, le filtre ne retire presque rien. */
const RATINGS = [5, 6, 7, 8, 9] as const;

function Frame({ title, onBack, children }: { title: string; onBack: () => void; children: ReactNode }) {
  const { t } = useTranslation("common");
  return (
    <>
      <View style={st.head}>
        <RoundButton size={40} icon="caret_left-bold" label={t("back")} onPress={onBack} />
        <Title size="card" lines={2} style={st.grow}>{title}</Title>
      </View>
      {children}
    </>
  );
}

function LanguageChoice({ title, options, value, onPick, onBack }: {
  title: string; options: readonly WallLanguage[]; value: string | null; onPick: (code: string | null) => void; onBack: () => void;
}) {
  const { t } = useTranslation("common");
  const pick = (code: string | null) => { onPick(code); onBack(); };
  return (
    <Frame title={title} onBack={onBack}>
      <Lines>
        <OptionRow title={t("allFilter")} on={!value} onPress={() => pick(null)} />
        {options.map((one) => <OptionRow key={one.code} title={one.name} on={value === one.code} onPress={() => pick(one.code)} />)}
      </Lines>
    </Frame>
  );
}

export function AudioPage({ state, apply, languages, onBack }: PageProps) {
  const { t } = useTranslation("common");
  return (
    <LanguageChoice
      title={t("filterAudioLanguage")} options={languages?.audio ?? []} value={state.audioLang} onBack={onBack}
      onPick={(value) => apply({ kind: "setAudioLang", value })}
    />
  );
}

export function SubtitlesPage({ state, apply, languages, onBack }: PageProps) {
  const { t } = useTranslation("common");
  return (
    <LanguageChoice
      title={t("filterSubtitleLanguage")} options={languages?.subtitle ?? []} value={state.subtitleLang} onBack={onBack}
      onPick={(value) => apply({ kind: "setSubtitleLang", value })}
    />
  );
}

/** Plusieurs plateformes à la fois : on reste sur la page. */
export function PlatformsPage({ state, apply, platforms, onBack }: PageProps) {
  const { t } = useTranslation("common");
  return (
    <Frame title={t("platforms")} onBack={onBack}>
      <Lines>
        {platforms.map((one) => (
          <OptionRow key={one.id} title={one.name} on={state.platformIds.includes(one.id)} onPress={() => apply({ kind: "togglePlatform", id: one.id })} />
        ))}
      </Lines>
    </Frame>
  );
}

export function RatingPage({ state, apply, onBack }: PageProps) {
  const { t } = useTranslation(["common", "library"]);
  const pick = (value: number | null) => { apply({ kind: "setRatingMin", value }); onBack(); };
  return (
    <Frame title={t("common:ratingMin")} onBack={onBack}>
      <Lines>
        <OptionRow title={t("common:ratingAny")} on={state.ratingMin === null} onPress={() => pick(null)} />
        {RATINGS.map((one) => <OptionRow key={one} title={`${one} ${t("library:ratingAndUp")}`} on={state.ratingMin === one} onPress={() => pick(one)} />)}
      </Lines>
    </Frame>
  );
}

export function YearsPage({ state, apply, onBack }: PageProps) {
  const { t } = useTranslation("common");
  const newest = thisYear();
  const from = state.yearFrom ?? OLDEST;
  const to = state.yearTo ?? newest;
  // Au bout de sa course, un curseur ne borne plus rien ; l'un ne dépasse jamais l'autre.
  const setFrom = (value: number) => apply({ kind: "setYearFrom", value: value <= OLDEST ? null : Math.min(value, to) });
  const setTo = (value: number) => apply({ kind: "setYearTo", value: value >= newest ? null : Math.max(value, from) });
  return (
    <Frame title={t("sortYear")} onBack={onBack}>
      <YearSlider label={t("yearFrom")} value={from} newest={newest} onDone={setFrom} />
      <YearSlider label={t("yearTo")} value={to} newest={newest} onDone={setTo} />
      <Button onPress={() => { apply({ kind: "clearYears" }); onBack(); }} style={st.all}>{t("allYears")}</Button>
    </Frame>
  );
}

function YearSlider({ label, value, newest, onDone }: { label: string; value: number; newest: number; onDone: (value: number) => void }) {
  return (
    <View style={st.year}>
      <View style={st.yearHead}>
        <Txt kind="row">{label}</Txt>
        <Txt kind="strong" num>{String(value)}</Txt>
      </View>
      <Slider label={label} spoken={String(value)} value={value} min={OLDEST} max={newest} step={1} onDone={onDone} />
    </View>
  );
}

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 12, marginBottom: 14 },
  grow: { flex: 1 },
  year: { marginTop: 16 },
  yearHead: { flexDirection: "row", justifyContent: "space-between", marginBottom: 6 },
  all: { marginTop: 26, alignSelf: "flex-start" },
});
