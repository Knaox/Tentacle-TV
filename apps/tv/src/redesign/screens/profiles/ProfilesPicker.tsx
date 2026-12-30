import { memo, useCallback, useEffect, useLayoutEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import {
  OPENING_HINT_DELAY_MS, PROFILES_ACTIONS_GROUP, PROFILES_MANAGE_KEY, PROFILES_STAY_KEY, PROFILES_TILES_GROUP, profileTileKey,
} from "@tentacle-tv/tv-core";
import { STAGE_SIZE } from "../../background/SoftGradient";
import { FocusSection } from "../../focus/FocusSection";
import { FocusTarget } from "../../focus/FocusTarget";
import { useStill } from "../../motion/stillness";
import { useEntrance, useMotion } from "../../motion/useMotion";
import { useSkin } from "../../skin/SkinProvider";
import { NOTE, NoteCard } from "../overlays/NoteCard";
import { OverlayPill } from "./OverlayPill";
import { ProfilePanel } from "./ProfilePanel";
import type { ProfilesViewModel, ProfileTileModel } from "./profilesTypes";
import { usePanelEdges } from "./usePanelEdges";

type PickerModel = Extract<ProfilesViewModel, { kind: "picker" }>;

/**
 * « Qui regarde ? » : les portraits plein cadre, côte à côte, et « Gérer les
 * profils » en haut à gauche. Rien d'autre à l'écran : les portraits posent la
 * question. HAUT mène au bouton, et découvre à côté « Ne plus proposer à
 * l'ouverture » — qui reste affiché tant qu'il est coché ; aucun portrait n'est
 * alors désigné, ils se partagent l'écran à parts égales.
 *
 * Les portraits sont un DÉCOR qui suit le focus (`ProfilePanel`) ; les cibles,
 * elles, sont des colonnes égales et immobiles, une par profil : la géométrie
 * du focus ne bouge pas pendant qu'un portrait s'élargit.
 *
 * L'ENTRÉE dans un profil (`model.entering`) : son portrait prend tout l'écran
 * pendant que la session s'ouvre ; refusée, tout revient. Seul le choisi reste
 * une cible pendant ce temps. Si le serveur tarde, « Ouverture de Léa… » paraît
 * sous son nom.
 */
export const ProfilesPicker = memo(function ProfilesPicker({ model, onPick, onTileFocus, onToggleRemember, onManage }: {
  model: PickerModel;
  onPick?: (index: number) => void;
  onTileFocus: (index: number, focused: boolean) => void;
  onToggleRemember?: () => void;
  onManage?: () => void;
}) {
  const { t } = useTranslation(["familyTv", "preferences"]);
  const { profiles, canManage, remember } = model;
  const count = profiles.length;
  const enteringIndex = model.entering?.index ?? null;
  const entering = enteringIndex !== null;
  // Désigné d'emblée : la page paraît posée, son premier portrait déjà large.
  const [designated, setDesignated] = useState<number | null>(model.entry);
  const [above, setAbove] = useState(model.entry === null);
  const lit = enteringIndex ?? (!above && designated !== null && designated < count ? designated : null);
  const edges = usePanelEdges(count, lit, entering);
  const onLit = useCallback((index: number) => {
    setDesignated(index);
    setAbove(false);
  }, []);
  const onAbove = useCallback((focused: boolean) => {
    if (focused) setAbove(true);
  }, []);

  // Posée sous l'ouverture de l'app : rien n'arrive.
  const covered = useStill();
  const rest = useMotion(!entering, "reveal");
  const chrome = useAnimatedStyle(() => ({ opacity: rest.value }));
  const hint = useLateHint(model.entering?.label ?? null);
  const slot = STAGE_SIZE.width / Math.max(1, count);
  const stay = t("familyTv:stayOnProfile");

  return (
    <View style={StyleSheet.absoluteFill}>
      {profiles.map((profile, index) => (
        <ProfilePanel
          key={profile.id}
          model={profile}
          index={index}
          count={count}
          edges={edges}
          lit={lit === index}
          whole={enteringIndex === index}
          hint={enteringIndex === index ? hint : undefined}
        />
      ))}
      {covered ? null : <Curtain />}
      <FocusSection focusKey={PROFILES_TILES_GROUP} style={styles.targets}>
        {profiles.map((profile, index) => (
          <Target
            key={profile.id}
            model={profile}
            index={index}
            width={slot}
            disabled={entering && index !== enteringIndex}
            onPress={onPick ? () => onPick(index) : undefined}
            onLit={onLit}
            onFocusChange={(focused) => onTileFocus(index, focused)}
          />
        ))}
      </FocusSection>
      <Animated.View style={[styles.top, chrome]}>
        <FocusSection focusKey={PROFILES_ACTIONS_GROUP} style={styles.actions}>
          {canManage ? (
            <OverlayPill label={t("familyTv:manageProfiles")} icon="userGear" focusKey={PROFILES_MANAGE_KEY} disabled={entering} onPress={onManage} onFocusChange={onAbove} />
          ) : null}
          <OverlayPill
            label={stay}
            checked={remember}
            veiled={canManage && !remember && !above}
            focusKey={PROFILES_STAY_KEY}
            accessibilityLabel={`${stay} : ${t(remember ? "preferences:reglageActive" : "preferences:reglageDesactive")}`}
            disabled={entering}
            onPress={onToggleRemember}
            onFocusChange={onAbove}
          />
        </FocusSection>
      </Animated.View>
      {model.notice ? (
        <View pointerEvents="none" style={styles.notice}><NoteCard icon="alert" title={model.notice} /></View>
      ) : null}
    </View>
  );
});

/** La page paraît en fondu : un aplat du fond qui se retire, plutôt qu'une opacité sur six portraits. */
const CURTAIN_MS = 260;

function Curtain() {
  const skin = useSkin();
  const p = useEntrance(CURTAIN_MS);
  const style = useAnimatedStyle(() => ({ opacity: 1 - p.value }));
  return <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, { backgroundColor: skin.bg }, style]} />;
}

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
  return <View style={{ width, height: STAGE_SIZE.height - TARGETS_TOP }} />;
}

/** « Ouverture de Léa… » — seulement si le serveur tarde : une minuterie, pas l'animation (animations réduites, elle attend aussi). */
function useLateHint(label: string | null): string | undefined {
  const [due, setDue] = useState(false);
  const opening = label !== null;
  useEffect(() => {
    if (!opening) return undefined;
    const timer = setTimeout(() => setDue(true), OPENING_HINT_DELAY_MS);
    return () => {
      clearTimeout(timer);
      setDue(false);
    };
  }, [opening]);
  return due && label !== null ? label : undefined;
}

const ACTIONS_TOP = 50;
/** Sous les boutons du haut : les deux sections ne se chevauchent pas. */
const TARGETS_TOP = 150;

const styles = StyleSheet.create({
  targets: { position: "absolute", left: 0, top: TARGETS_TOP, width: STAGE_SIZE.width, height: STAGE_SIZE.height - TARGETS_TOP, flexDirection: "row" },
  // Pleine largeur : HAUT depuis le profil le plus à droite y trouve une cible.
  top: { position: "absolute", left: 0, right: 0, top: ACTIONS_TOP },
  actions: { flexDirection: "row", gap: 16, alignItems: "center", alignSelf: "stretch", paddingLeft: 60 },
  notice: { position: "absolute", top: NOTE.top, right: NOTE.right },
});
