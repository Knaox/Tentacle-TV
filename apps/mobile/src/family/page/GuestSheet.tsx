import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import type { FamilyGuestColor } from "@tentacle-tv/core/generated/FamilyGuestColor";
import { Button, Field, Icon, Press, Ring, Title, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import type { FamilyIntent } from "../askFamily";
import { ProfileFace } from "../face/ProfileFace";
import { useFamilyWords } from "./familyWords";
import { useFamilyGesture } from "./useFamilyGesture";

const NAME_MAX = 20;
const SWATCH = 46;

type GuestIntent = Extract<FamilyIntent, { type: "familyCreateGuest" }>;

/** Un nouvel invité : un prénom, une couleur. Sa photo et son code se posent ensuite sur sa fiche. */
export function GuestSheet({ visible, colors, onClose }: { visible: boolean; colors: readonly FamilyGuestColor[]; onClose: () => void }) {
  const { t } = useFamilyWords();
  return (
    <Sheet visible={visible} onClose={onClose} label={t("familyWeb:guest.title")}>
      <NewGuest colors={colors} onClose={onClose} />
    </Sheet>
  );
}

function NewGuest({ colors, onClose }: { colors: readonly FamilyGuestColor[]; onClose: () => void }) {
  const { t, language } = useFamilyWords();
  const [name, setName] = useState("");
  const [color, setColor] = useState(colors[0]?.color ?? "violet");
  const { run, pending, error, setError } = useFamilyGesture<GuestIntent>({
    inside: true, done: (intent) => t("familyWeb:guest.created", { name: intent.name }), onDone: onClose,
  });
  const cleaned = name.trim();
  const write = useCallback((text: string) => { setError(null); setName(text); }, [setError]);
  const create = () => { if (cleaned) void run({ domain: "family", type: "familyCreateGuest", name: cleaned, color, lang: language }); };
  const stops = colors.find((offer) => offer.color === color)?.stops ?? null;
  return (
    <SheetScroll>
      <Title size="card">{t("familyWeb:guest.title")}</Title>
      <Txt tone="ink2" style={st.lead}>{t("familyWeb:guest.explain")}</Txt>
      <ProfileFace name={cleaned || "?"} photoUrl={null} stops={stops} size={112} radius={26} style={st.face} />
      <Field
        label={t("familyWeb:guest.nameLabel")} value={name} onChange={write} help={t("familyWeb:guest.nameHint")} error={error}
        placeholder={t("familyWeb:guest.namePlaceholder")} maxLength={NAME_MAX} autoComplete="off" autoCorrect={false} autoCapitalize="words"
        textContentType="none" returnKeyType="done" editable={!pending} onSubmitEditing={create} testID="guest-name"
      />
      <Txt kind="chip" tone="ink2" style={st.label}>{t("familyWeb:guest.colorLabel")}</Txt>
      <View accessibilityRole="radiogroup" style={st.swatches}>
        {colors.map((offer) => <Swatch key={offer.color} offer={offer} on={offer.color === color} onPick={setColor} />)}
      </View>
      <Button kind="action" wide busy={pending} disabled={!cleaned} onPress={create} testID="guest-create">{t("familyWeb:guest.create")}</Button>
    </SheetScroll>
  );
}

const Swatch = memo(function Swatch({ offer, on, onPick }: { offer: FamilyGuestColor; on: boolean; onPick: (color: string) => void }) {
  const { t } = useFamilyWords();
  return (
    <Press
      role="radio" label={t(`familyWeb:guest.colors.${offer.color}`)} state={{ checked: on }} scale={0.92}
      onPress={() => { haptic("select"); onPick(offer.color); }} style={st.swatch}
    >
      <LinearGradient colors={offer.stops} start={{ x: 0, y: 0 }} end={{ x: 1, y: 1 }} style={st.paint} />
      {on ? <><Ring radius={SWATCH / 2} /><Icon name="check-bold" size={18} color="#ffffff" /></> : null}
    </Press>
  );
});

const st = StyleSheet.create({
  lead: { marginTop: 8 },
  face: { alignSelf: "center", marginVertical: 22 },
  label: { marginTop: 20, marginBottom: 10 },
  swatches: { flexDirection: "row", flexWrap: "wrap", gap: 10, marginBottom: 24 },
  swatch: { width: SWATCH, height: SWATCH, alignItems: "center", justifyContent: "center" },
  paint: { ...StyleSheet.absoluteFillObject, borderRadius: SWATCH / 2 },
});
