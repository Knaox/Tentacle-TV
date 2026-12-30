import { memo, useCallback } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useFocusDressing } from "../cards/CardFocusDressing";
import { FocusTarget } from "../focus/FocusTarget";
import { useFocusProgress } from "../focus/useFocusProgress";
import { Icon } from "../icons/Icon";
import { ProfileAvatar } from "../screens/profiles/ProfileAvatar";
import { useSkin } from "../skin/SkinProvider";
import { FocusFill, navInk, navInkSoft, type NavInk } from "./NavFace";
import { useNavFrame } from "./navFrame";
import { ACCOUNT_HEIGHT, EXPANDED_ITEM_WIDTH, ICON, ITEM_WIDTH, LABEL_TAIL, PORTRAIT } from "./navGeometry";
import type { NavAccount } from "./NavRail";
import { NavLabel } from "./NavLabel";
import { navText } from "./navText";

/**
 * Le compte, tout en bas de la barre (`.nv.me` de l'artefact) : le portrait de
 * qui regarde, son nom et, dessous, ce qu'on trouve derrière (« Réglages »).
 * Le portrait reste plein au repos : c'est lui qui dit chez qui l'on est. La
 * page courante (les réglages) : un anneau de la couleur vive autour de lui,
 * jamais le dégradé des pages. Sans nom lu, l'engrenage à sa place.
 */

const RADIUS = ACCOUNT_HEIGHT / 2;
const PORTRAIT_PAD = (ITEM_WIDTH - PORTRAIT) / 2;
const TEXT_LEFT = PORTRAIT_PAD + PORTRAIT + 22;
const RING = 4;

export interface NavAccountItemProps {
  account: NavAccount;
  active: boolean;
  /** Son rang dans la barre : le dernier. */
  rank: number;
  onSelect?: (key: string) => void;
  onLongPress?: (key: string) => void;
  onFocusChange?: (key: string, focused: boolean) => void;
}

export const NavAccountItem = memo(function NavAccountItem(props: NavAccountItemProps) {
  const { account, onSelect, onLongPress, onFocusChange } = props;
  const press = useCallback(() => onSelect?.(account.key), [onSelect, account.key]);
  const longPress = useCallback(() => onLongPress?.(account.key), [onLongPress, account.key]);
  const focusChange = useCallback((focused: boolean) => onFocusChange?.(account.key, focused), [onFocusChange, account.key]);
  if (useNavFrame().still) return <Body account={account} active={props.active} rank={props.rank} focused={false} />;
  return (
    <FocusTarget
      focusKey={`nav:${account.key}`}
      form="row"
      onPress={onSelect ? press : undefined}
      onLongPress={onLongPress ? longPress : undefined}
      onFocusChange={focusChange}
      accessibilityLabel={account.caption ? `${account.label}, ${account.caption}` : account.label}
    >
      {(focused) => <Body account={account} active={props.active} rank={props.rank} focused={focused} />}
    </FocusTarget>
  );
});

function Body({ account, active, rank, focused }: { account: NavAccount; active: boolean; rank: number; focused: boolean }) {
  const { expanded, itemWidth, labels } = useNavFrame();
  const skin = useSkin();
  const p = useFocusProgress(focused, "fill");
  const [dressed, settle] = useFocusDressing(focused);
  const texts = (ink: NavInk) => (
    <NavLabel rank={rank} style={styles.texts}>
      <View style={styles.lines}>
        <Text style={[navText.account, { color: navInk(ink, skin) }]} numberOfLines={1}>{account.label}</Text>
        {account.caption ? <Text style={[navText.caption, { color: navInkSoft(ink, skin) }]} numberOfLines={1}>{account.caption}</Text> : null}
      </View>
    </NavLabel>
  );
  const photo = account.portrait;
  return (
    <View style={{ width: itemWidth, height: ACCOUNT_HEIGHT }}>
      {labels ? texts("rest") : null}
      {dressed ? (
        <FocusFill progress={p} focused={focused} radius={RADIUS} onSettled={settle}>
          {expanded ? texts("focus") : null}
          {photo ? null : <Gear ink="focus" />}
        </FocusFill>
      ) : null}
      {/* Le portrait ne change pas au focus : il ne se dessine qu'une fois, par-dessus le blanc. */}
      {photo ? (
        <View pointerEvents="none" style={styles.portrait}>
          <ProfileAvatar name={account.label} color={photo.color} uri={photo.uri} size={PORTRAIT} />
          {active ? <View style={[styles.ring, { borderColor: skin.key }]} /> : null}
        </View>
      ) : dressed ? null : (
        <Gear ink={active ? "active" : "rest"} />
      )}
    </View>
  );
}

function Gear({ ink }: { ink: NavInk }) {
  const skin = useSkin();
  return (
    <View style={styles.gear}>
      <Icon name="settings" size={ICON} color={navInk(ink, skin)} filled={ink === "active"} />
    </View>
  );
}

const styles = StyleSheet.create({
  texts: { left: TEXT_LEFT, width: EXPANDED_ITEM_WIDTH - TEXT_LEFT - LABEL_TAIL },
  lines: { flex: 1, marginTop: 3 },
  portrait: { position: "absolute", left: PORTRAIT_PAD, top: (ACCOUNT_HEIGHT - PORTRAIT) / 2, width: PORTRAIT, height: PORTRAIT },
  // L'anneau de l'artefact : 4 points, à 3 points du portrait.
  ring: {
    position: "absolute",
    left: -RING - 3,
    top: -RING - 3,
    right: -RING - 3,
    bottom: -RING - 3,
    borderRadius: PORTRAIT / 2 + RING + 3,
    borderWidth: RING,
  },
  gear: { position: "absolute", left: 0, top: 0, bottom: 0, width: ITEM_WIDTH, alignItems: "center", justifyContent: "center" },
});
