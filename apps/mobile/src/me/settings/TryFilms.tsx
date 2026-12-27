import { useCallback, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { AppearanceFilmMode } from "@tentacle-tv/core/generated/AppearanceFilmMode";
import type { AppearanceLookAsk } from "@tentacle-tv/core/generated/AppearanceLookAsk";
import type { WhatsNewScenePoster } from "@tentacle-tv/core/generated/WhatsNewScenePoster";
import { aimLook, Button, Picture, Press, Rail, useLook, useSkin } from "@/kit";

/** Essayer sur ses propres films : la page se met aux couleurs de l'affiche touchée, sans rien garder. */
export function TryFilms({ filmMode, onTry }: { filmMode: AppearanceFilmMode; onTry: (ask: AppearanceLookAsk) => unknown }) {
  const { t } = useTranslation("mueSettings");
  const { data } = useCoreQuery({ domain: "library", type: "whatsNewMedia" } as const);
  const [film, setFilm] = useState<WhatsNewScenePoster | null>(null);
  const back = useCallback(() => { setFilm(null); onTry({ place: "own" }); }, [onTry]);
  const render = useCallback((poster: WhatsNewScenePoster) => (
    <Press label={t("film.try", { title: poster.title })} scale={0.95} onPressIn={() => aimLook({ id: `try:${poster.id}:${filmMode}`, pictures: [poster.url] })} onPress={() => setFilm(poster)}>
      <Picture source={poster.url} name={poster.title} style={st.poster} />
    </Press>
  ), [t, filmMode]);
  if (!data || data.posters.length === 0) return null;
  return (
    <View style={st.block}>
      <Rail items={data.posters} keyOf={(poster) => poster.id} render={render} itemWidth={84} />
      {film ? <Button size="small" icon="arrow_counter_clockwise-bold" onPress={back} style={st.back}>{t("film.back")}</Button> : null}
      {film ? <Worn film={film} filmMode={filmMode} /> : null}
    </View>
  );
}

/** Les couleurs de l'affiche passent par la chaîne du kit : elle lit l'image si le moteur ne la connaît pas encore. */
function Worn({ film, filmMode }: { film: WhatsNewScenePoster; filmMode: AppearanceFilmMode }) {
  const { wear } = useSkin();
  const face = useLook({ id: `try:${film.id}:${filmMode}`, pictures: [film.url] });
  useEffect(() => { if (face) wear(face); }, [face, wear]);
  return null;
}

const st = StyleSheet.create({ block: { marginTop: 16, gap: 12 }, poster: { width: 84 }, back: { alignSelf: "flex-start" } });
