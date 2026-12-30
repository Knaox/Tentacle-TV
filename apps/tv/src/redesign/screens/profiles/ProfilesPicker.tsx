import { memo, useEffect, useLayoutEffect, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import {
  OPENING_HINT_DELAY_MS,
  PROFILES_ACTIONS_GROUP,
  PROFILES_MANAGE_KEY,
  PROFILES_STAY_KEY,
  PROFILES_TILES_GROUP,
  profileTileKey,
} from "@tentacle-tv/tv-core";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { PillButton } from "../../controls/PillButton";
import { FocusSection } from "../../focus/FocusSection";
import { FocusTarget } from "../../focus/FocusTarget";
import { useEntrance, useMotion } from "../../motion/useMotion";
import { colors, fonts, text } from "../../theme/tokens";
import { ProfileName, ProfilePanel } from "./ProfilePanel";
import { StayToggle } from "./StayToggle";
import type { ProfilesViewModel, ProfileTileModel } from "./profilesTypes";
import { usePanelEdges } from "./usePanelEdges";

type PickerModel = Extract<ProfilesViewModel, { kind: "picker" }>;

/**
 * « Qui regarde ? » : les portraits plein cadre, côte à côte ; dessous, la case
 * « Ne plus proposer à l'ouverture » et « Gérer les profils ». Les portraits
 * sont un DÉCOR qui suit le focus (`ProfilePanel`) ; les cibles, elles, sont
 * des colonnes égales et immobiles, une par profil : la géométrie du focus ne
 * bouge pas pendant qu'un portrait s'élargit.
 *
 * L'ENTRÉE dans un profil (`model.entering`) : son portrait prend tout l'écran,
 * le reste s'efface pendant que la session s'ouvre ; refusée, tout revient.
 * Seul le choisi reste une cible pendant ce temps. Si le serveur tarde,
 * « Ouverture de Léa… » paraît.
 */
export const ProfilesPicker = memo(function ProfilesPicker({ model, onPick, onTileFocus, onToggleRemember, onManage }: {
  model: PickerModel;
  onPick?: (index: number) => void;
  onTileFocus: (index: number, focused: boolean) => void;
  onToggleRemember?: () => void;
  onManage?: () => void;
}) {
  const { t } = useTranslation(["familyTv", "preferences"]);
  const { profiles } = model;
  const count = profiles.length;
  const enteringIndex = model.entering?.index ?? null;
  const entering = enteringIndex !== null;
  // Le dernier désigné garde sa place quand le focus descend sur les actions.
  const [designated, setDesignated] = useState<number | null>(null);
  const lit = enteringIndex ?? (designated !== null && designated < count ? designated : null);
  const edges = usePanelEdges(count, lit, entering);

  const rest = useMotion(!entering, "reveal");
  const chrome = useAnimatedStyle(() => ({ opacity: rest.value }));
  const slot = STAGE_SIZE.width / Math.max(1, count);

  return (
    <View style={StyleSheet.absoluteFill}>
      {profiles.map((profile, index) => (
        <ProfilePanel key={profile.id} model={profile} index={index} count={count} edges={edges} lit={lit === index} whole={enteringIndex === index} />
      ))}
      <SoftGradient width={STAGE_SIZE.width} height={HEAD_SHADE} colors={["rgba(12, 6, 22, 0.62)", "rgba(12, 6, 22, 0)"]} />
      <SoftGradient width={STAGE_SIZE.width} height={FOOT_SHADE} colors={["rgba(12, 6, 22, 0)", "rgba(12, 6, 22, 0.8)", "rgba(12, 6, 22, 0.95)"]} locations={[0, 0.58, 1]} style={styles.foot} />
      {profiles.map((profile, index) => (
        <ProfileName key={profile.id} model={profile} index={index} count={count} edges={edges} lit={lit === index} chrome={rest} />
      ))}

      <Animated.Text style={[styles.title, chrome]}>{t("familyTv:whoIsWatching")}</Animated.Text>
      <FocusSection focusKey={PROFILES_TILES_GROUP} style={styles.targets}>
        {profiles.map((profile, index) => (
          <Target
            key={profile.id}
            model={profile}
            index={index}
            width={slot}
            disabled={entering && index !== enteringIndex}
            onPress={onPick ? () => onPick(index) : undefined}
            onLit={setDesignated}
            onFocusChange={(focused) => onTileFocus(index, focused)}
          />
        ))}
      </FocusSection>

      <Animated.View style={[styles.lower, chrome]}>
        <View style={styles.notice}>{model.notice ? <Text style={styles.noticeText} numberOfLines={1}>{model.notice}</Text> : null}</View>
        <FocusSection focusKey={PROFILES_ACTIONS_GROUP} style={styles.actions}>
          <StayToggle
            label={t("familyTv:stayOnProfile")}
            checked={model.remember}
            focusKey={PROFILES_STAY_KEY}
            accessibilityLabel={`${t("familyTv:stayOnProfile")} : ${t(model.remember ? "preferences:reglageActive" : "preferences:reglageDesactive")}`}
            disabled={entering}
            onPress={onToggleRemember}
          />
          {model.canManage ? (
            <PillButton label={t("familyTv:manageProfiles")} icon="userGear" size="md" focusKey={PROFILES_MANAGE_KEY} disabled={entering} onPress={onManage} />
          ) : null}
        </FocusSection>
        <Text style={styles.hint} numberOfLines={1}>{model.remember ? t("familyTv:stayOnProfileHint") : " "}</Text>
      </Animated.View>
      {model.entering ? <OpeningHint label={model.entering.label} /> : null}
    </View>
  );
});

/** La cible d'un profil : une colonne, sans rien de dessiné — le portrait est derrière elle. */
const Target = memo(function Target({ model, index, width, disabled, onPress, onLit, onFocusChange }: {
  model: ProfileTileModel;
  index: number;
  width: number;
  disabled: boolean;
  onPress?: () => void;
  onLit: (index: number) => void;
  onFocusChange: (focused: boolean) => void;
}) {
  const { t } = useTranslation(["familyTv", "family"]);
  const details = [model.guest ? t("family:kindGuest") : null, model.hasPin ? t("familyTv:hasPin") : null, model.lockedLabel];
  return (
    <FocusTarget
      focusKey={profileTileKey(index)}
      onPress={onPress}
      onFocusChange={onFocusChange}
      disabled={disabled}
      accessibilityLabel={[model.name, ...details.filter(Boolean)].join(", ")}
    >
      {(focused) => <Slot focused={focused} index={index} width={width} onLit={onLit} />}
    </FocusTarget>
  );
});

/** La place de la cible ; désignée, elle le dit au décor. */
function Slot({ focused, index, width, onLit }: { focused: boolean; index: number; width: number; onLit: (index: number) => void }) {
  useLayoutEffect(() => {
    if (focused) onLit(index);
  }, [focused, index, onLit]);
  return <View style={{ width, height: TARGET_HEIGHT }} />;
}

/** « Ouverture de Léa… » — seulement si le serveur tarde : il attend (une
 *  minuterie, pas l'animation — animations réduites, il attend aussi), puis paraît. */
function OpeningHint({ label }: { label: string }) {
  const [due, setDue] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setDue(true), OPENING_HINT_DELAY_MS);
    return () => clearTimeout(timer);
  }, []);
  return due ? <OpeningLine label={label} /> : null;
}

function OpeningLine({ label }: { label: string }) {
  const p = useEntrance("reveal");
  const style = useAnimatedStyle(() => ({ opacity: p.value }));
  return (
    <Animated.View pointerEvents="none" style={[styles.opening, style]}>
      <Text style={styles.openingText} numberOfLines={1}>{label}</Text>
    </Animated.View>
  );
}

const TARGET_HEIGHT = 856;
const HEAD_SHADE = 260;
const FOOT_SHADE = 640;

const styles = StyleSheet.create({
  foot: { top: STAGE_SIZE.height - FOOT_SHADE },
  title: { ...text.d2, position: "absolute", left: TV_STAGE.safe.x, top: TV_STAGE.safe.y, color: "#fff" },
  targets: { position: "absolute", left: 0, top: 0, width: STAGE_SIZE.width, height: TARGET_HEIGHT, flexDirection: "row" },
  // Pleine largeur : BAS depuis le profil le plus à droite (ou à gauche) y trouve une cible.
  lower: { position: "absolute", left: 0, right: 0, bottom: 46, paddingHorizontal: TV_STAGE.safe.x },
  notice: { height: 44, justifyContent: "center" },
  noticeText: { ...fonts.semibold, fontSize: 26, lineHeight: 34, color: colors.warningFg, textAlign: "center" },
  actions: { flexDirection: "row", gap: 16, alignItems: "center", justifyContent: "center", alignSelf: "stretch" },
  hint: { ...text.small, marginTop: 14, textAlign: "center" },
  opening: { position: "absolute", bottom: 96, left: 0, right: 0, alignItems: "center" },
  openingText: { ...text.d2, color: "#fff", textAlign: "center" },
});
