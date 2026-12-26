import { memo, useCallback, useEffect, useRef, useState } from "react";
import {
  FlatList, StyleSheet, View,
  type NativeScrollEvent, type NativeSyntheticEvent,
} from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import { runOnJS, useAnimatedReaction, type SharedValue } from "react-native-reanimated";
import { useFocusEffect } from "expo-router";
import { GradientOverlay } from "@/components/ui";
import { useTheme, useThemedStyles, withAlpha, type AppTheme } from "@/theme";
import { useDeferredMount } from "@/hooks/useDeferredMount";
import { HeroAmbilight } from "./HeroAmbilight";
import { useHeroMetrics } from "./heroMetrics";
import { HERO_ROTATE_MS, HeroBackdropStack } from "./hero/HeroBackdropStack";
import { slideHalo, slideVisual, type HeroSlide } from "./hero/heroSlides";
import { Origin } from "@/kit/navigation/Origin";

interface HeroBannerProps {
  /** Les diapositives — voir `hero/heroSlides` ; mémoïsées par l'appelant. */
  slides: HeroSlide[];
  /**
   * Le héros est-il dans la vue de sa page (`useHeroInView`, 1 ou 0) ? Hors
   * de la vue, la rotation se suspend — ni fondu, ni nouveau halo, ni rendu
   * — et reprend où elle s'était arrêtée. Lu sur le fil UI : basculer ne
   * coûte aucun rendu. Absent : toujours dans la vue.
   */
  inView?: SharedValue<number>;
}

/**
 * Hero Billboard cinématique — désormais une CARTE, comme sur le bureau :
 * gouttières latérales, rayon 20, liseré de marque (--hero-frame-ring).
 * Swipe pagingEnabled + Ken Burns synchronisé sur l'auto-rotation. Le bandeau
 * ne sait pas ce qu'il montre : chaque diapositive rend son propre contenu.
 */
export const HeroBanner = memo(function HeroBanner({ slides, inView }: HeroBannerProps) {
  const theme = useTheme();
  const st = useThemedStyles(makeStyles);
  const { bannerH, slideW, margin, radius, portrait } = useHeroMetrics();
  // Le flou SVG du halo est cher à rastériser : monté une fois l'écran
  // interactif, son fondu de 1,4 s absorbe le décalage.
  const haloReady = useDeferredMount();
  const listRef = useRef<FlatList<HeroSlide>>(null);
  const timerRef = useRef<ReturnType<typeof setInterval> | undefined>(undefined);
  const [index, setIndex] = useState(0);
  const indexRef = useRef(index);
  useEffect(() => { indexRef.current = index; }, [index]);
  // Une diapositive retirée sous le doigt (note posée, « ne plus me
  // proposer ») ne laisse pas l'index pointer dans le vide.
  useEffect(() => {
    if (slides.length && index > slides.length - 1) setIndex(slides.length - 1);
  }, [slides.length, index]);
  const safeIndex = Math.min(index, Math.max(0, slides.length - 1));
  const userScrollingRef = useRef(false);

  // Un AUTRE jeu de diapositives (filtre changé, reprise renouvelée) repart de
  // la première : sinon la liste retombe à zéro pendant que l'index reste où
  // il était — image d'une diapositive, texte d'une autre.
  const signature = slides.map((s) => s.id).join("|");
  const signatureRef = useRef(signature);
  useEffect(() => {
    if (signatureRef.current === signature) return;
    signatureRef.current = signature;
    setIndex(0);
    listRef.current?.scrollToOffset({ offset: 0, animated: false });
  }, [signature]);

  const startTimer = useCallback(() => {
    if (timerRef.current) clearInterval(timerRef.current);
    if (slides.length <= 1) return;
    timerRef.current = setInterval(() => {
      if (userScrollingRef.current) return;
      setIndex((p) => {
        const next = (p + 1) % slides.length;
        listRef.current?.scrollToOffset({ offset: next * slideW, animated: true });
        return next;
      });
    }, HERO_ROTATE_MS);
  }, [slides.length, slideW]);

  // La rotation tourne quand l'écran a le focus ET que le héros est dans la
  // vue ; sinon elle s'arrête là où elle est.
  const focusedRef = useRef(false);
  const visibleRef = useRef(true);
  const syncTimer = useCallback(() => {
    if (focusedRef.current && visibleRef.current) {
      startTimer();
    } else if (timerRef.current) {
      clearInterval(timerRef.current);
      timerRef.current = undefined;
    }
  }, [startTimer]);
  const onVisibility = useCallback((visible: boolean) => {
    visibleRef.current = visible;
    syncTimer();
  }, [syncTimer]);
  useAnimatedReaction(
    () => (inView ? inView.value : 1),
    (visible, previous) => {
      if (previous !== null && visible !== previous) runOnJS(onVisibility)(visible === 1);
    },
    [inView, onVisibility],
  );

  // Resync scroll on focus via indexRef — reading `index` directly would re-run
  // this effect on every auto-advance, killing the FlatList's animated scroll.
  useFocusEffect(useCallback(() => {
    const raf = requestAnimationFrame(() => listRef.current?.scrollToOffset({ offset: indexRef.current * slideW, animated: false }));
    focusedRef.current = true;
    syncTimer();
    return () => {
      focusedRef.current = false;
      cancelAnimationFrame(raf);
      if (timerRef.current) clearInterval(timerRef.current);
      timerRef.current = undefined;
    };
  }, [syncTimer, slideW]));

  // Des props stables pour la liste des diapositives : seule l'active change.
  const renderSlide = useCallback(({ item, index: i }: { item: HeroSlide; index: number }) => (
    <View style={[st.slide, { width: slideW, height: bannerH }]}>
      <View style={st.contentInner}>{item.render(i === safeIndex)}</View>
    </View>
  ), [st, slideW, bannerH, safeIndex]);
  const slideLayout = useCallback((_: unknown, i: number) => ({ length: slideW, offset: slideW * i, index: i }), [slideW]);

  const onScrollEnd = (e: NativeSyntheticEvent<NativeScrollEvent>) => {
    const newIndex = Math.round(e.nativeEvent.contentOffset.x / slideW);
    setIndex(newIndex);
    userScrollingRef.current = false;
    syncTimer();
  };

  if (!slides.length) return <View style={{ height: bannerH }} />;

  const activeSlide = slides[safeIndex];
  const haloUri = activeSlide ? slideHalo(activeSlide, portrait) : null;

  return (
    <View style={{ paddingHorizontal: margin }}>
      {/* L'AMBILIGHT du desktop, par le pipeline de la TV : l'affiche active
          floutée au filtre SVG derrière la carte — le débordement gaussien EST
          l'extinction, aucun fondu par-dessus. Frère PRÉCÉDENT de la carte :
          peint dessous. */}
      {haloReady && (
        <HeroAmbilight uri={haloUri} inset={margin} cardW={slideW} cardH={bannerH} />
      )}
      {/* La carte : un SEUL masque arrondi, sans bordure. Une `borderWidth`
          ici décalait d'un point tout enfant absolu (voiles compris) alors que
          l'image zoomée (Ken Burns) débordait dessous : un liseré CLAIR,
          l'image nue, courait tout autour du voile sombre. */}
      <Origin
        id={activeSlide?.mediaId ? `media:${activeSlide.mediaId}` : null}
        image={activeSlide ? slideVisual(activeSlide, portrait) : null}
        radius={radius}
        style={{
          width: slideW,
          height: bannerH,
          borderRadius: radius,
          overflow: "hidden",
          backgroundColor: theme.colors.surface.s0,
        }}
      >
        <HeroBackdropStack slides={slides} activeIndex={safeIndex} portrait={portrait} />
        {/* Les voiles du bureau (scrims.css) : la « bande noire » venait de la
            FORME de la rampe (pente qui retombait à 70 %), pas de sa couleur —
            la rampe corrigée vit dans GradientOverlay. En SOMBRE le bas rejoint
            la page (surface.s0, défaut) ; en CLAIR il plafonne à 0,70 de noir
            PUR (le plafond est dans la rampe, jamais dans la couleur). */}
        {/* L'affiche porte souvent son titre imprimé : un voile UNI, léger, la
            recule d'un cran pour que le texte de la carte passe devant. Uni,
            donc sans rampe — aucune bande ne peut s'y dessiner. */}
        {portrait && <View pointerEvents="none" style={[StyleSheet.absoluteFillObject, st.posterDim]} />}
        <GradientOverlay direction="top" height={110} intensity="soft" color="rgba(0, 0, 0, 0.65)" />
        {/* En portrait l'affiche porte souvent son propre titre, imprimé en
            bas : le voile monte plus haut pour que le texte de la carte reste
            lisible par-dessus. Même rampe, seule sa hauteur change. */}
        <GradientOverlay
          direction="bottom"
          height={bannerH * (portrait ? 0.74 : 0.62)}
          intensity="strong"
          color={theme.isDark ? undefined : `rgb(${theme.colors.onMedia.scrimRgb})`}
        />
        <FlatList
          ref={listRef}
          data={slides}
          keyExtractor={(slide) => slide.id}
          horizontal
          pagingEnabled
          showsHorizontalScrollIndicator={false}
          decelerationRate="fast"
          onScrollBeginDrag={() => { userScrollingRef.current = true; if (timerRef.current) clearInterval(timerRef.current); }}
          onMomentumScrollEnd={onScrollEnd}
          getItemLayout={slideLayout}
          style={StyleSheet.absoluteFillObject}
          renderItem={renderSlide}
        />

        {slides.length > 1 && (
          <View style={[st.dots, { bottom: bannerH * 0.04 }]} pointerEvents="none">
            {slides.map((slide, i) =>
              i === safeIndex ? (
                // La pastille active porte le dégradé de marque et son halo
                // rose — la même encre que la barre de progression du bureau.
                <LinearGradient
                  key={slide.id}
                  colors={[theme.colors.brand.violet, theme.colors.brand.accent]}
                  start={{ x: 0, y: 0 }}
                  end={{ x: 1, y: 0 }}
                  style={[st.dot, st.dotOn]}
                />
              ) : (
                <View key={slide.id} style={[st.dot, st.dotOff]} />
              ),
            )}
          </View>
        )}
        {/* Le liseré du cadre desktop (--hero-frame-ring : rgba(brand, 0.22))
            peint PAR-DESSUS l'image et les voiles : il teinte le bord de la
            carte, rien ne passe dessous. */}
        <View
          pointerEvents="none"
          style={[
            StyleSheet.absoluteFillObject,
            {
              borderRadius: radius,
              borderWidth: 1,
              borderColor: withAlpha(theme.colors.brand.violet, 0.22, theme.colors.border.strong),
            },
          ]}
        />
      </Origin>
    </View>
  );
});

const makeStyles = (t: AppTheme) => StyleSheet.create({
  slide: { justifyContent: "flex-end" as const, paddingHorizontal: 20, paddingTop: 28, paddingBottom: 52 },
  contentInner: { width: "100%" as const, maxWidth: 640 },
  dots: { position: "absolute" as const, left: 0, right: 0, flexDirection: "row" as const, justifyContent: "center" as const, alignItems: "center" as const, gap: 5 },
  dot: { height: 3, borderRadius: 2 },
  dotOn: { width: 22, shadowColor: t.colors.brand.accent, shadowOffset: { width: 0, height: 0 }, shadowOpacity: 0.7, shadowRadius: 8 },
  dotOff: { width: 6, backgroundColor: t.colors.text.quaternary },
  posterDim: { backgroundColor: "rgba(0, 0, 0, 0.22)" },
});
