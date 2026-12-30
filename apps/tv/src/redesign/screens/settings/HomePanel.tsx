import { memo } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { heroModeHintKey, heroModeLabelKey, recoHeroKindOf, type HeroMode } from "@tentacle-tv/shared";
import { SETTINGS_HERO_CHANGE_FIXED, settingsHeroKey } from "@tentacle-tv/tv-core";
import { ListRow } from "../../list/ListRow";
import { GroupTitle, Hint, PanelTitle, PillChoices } from "./settingsParts";
import { ToggleRow } from "./ToggleRow";
import type { SettingsHome } from "./settingsTypes";

/**
 * L'onglet « Accueil » des réglages (Apple TV et Android TV) : la section
 * « Bandeau principal ». Une pastille par source, la retenue cochée — le motif
 * des autres choix uniques des réglages (mode du lecteur, taille des cartes) —,
 * et dessous, en clair, ce que la source MET dans le bandeau ; « Un titre
 * choisi » dit en plus le titre à l'affiche et offre « Changer de titre »
 * (la liste de choix des réglages, sur les favoris). Les sources « Pour
 * vous » rappellent leur repli : sans recommandation, la reprise.
 *
 * Dessous, la section « Pour vous » : « Tendances actuelles », la première
 * rangée de la page, allumée ou non — réglage du COMPTE, absent face à un
 * serveur qui ne déclare pas `reco.trending`.
 *
 * Ce que fait OK : tv-core `hero/heroSourceSettings.ts`. Clés de focus :
 * `settings:hero:<source>`, `settings:hero:changeFixed`, `settings:trendingNow`.
 */

export const HomePanel = memo(function HomePanel({ home, onSelectHeroMode, onChangeFixedTitle, onToggleTrendingNow }: {
  home: SettingsHome;
  onSelectHeroMode?: (mode: HeroMode) => void;
  onChangeFixedTitle?: () => void;
  onToggleTrendingNow?: (next: boolean) => void;
}) {
  const { t } = useTranslation("homeSettings");
  const { t: tPrefs } = useTranslation("preferences");
  const { t: tReco } = useTranslation("reco");
  const { current } = home;
  const fixed = current === "fixed";
  return (
    <View>
      <PanelTitle title={t("tabTitle")} />
      <GroupTitle title={t("heroTitle")} note={t("heroCaption")} />
      <PillChoices
        choices={home.modes.map((mode) => ({
          key: mode,
          label: t(heroModeLabelKey(mode)),
          selected: mode === current,
          focusKey: settingsHeroKey(mode),
          onPress: onSelectHeroMode ? () => onSelectHeroMode(mode) : undefined,
        }))}
      />
      <Hint>{t(heroModeHintKey(current))}</Hint>
      {recoHeroKindOf(current) ? <Hint>{t("heroFallbackNote")}</Hint> : null}
      {home.noFavorites ? <Hint strong>{t("heroFixedNoFavorites")}</Hint> : null}
      {fixed ? (
        <ListRow
          title={t("heroFixedChange")}
          note={home.fixedTitle ? t("heroFixedCurrent", { title: home.fixedTitle }) : undefined}
          chevron
          focusKey={SETTINGS_HERO_CHANGE_FIXED}
          onPress={onChangeFixedTitle}
        />
      ) : null}
      {home.trendingNow !== undefined ? (
        <>
          <GroupTitle title={tReco("rowForYou")} />
          <ToggleRow
            title={tPrefs("persoRecoTrending")}
            description={tPrefs("persoRecoTrendingHint")}
            value={home.trendingNow}
            onLabel={tPrefs("reglageActive")}
            offLabel={tPrefs("reglageDesactive")}
            focusKey="settings:trendingNow"
            onToggle={onToggleTrendingNow}
          />
        </>
      ) : null}
    </View>
  );
});
