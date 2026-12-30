import { forwardRef, memo, useCallback, useImperativeHandle, useRef } from "react";
import { StyleSheet, Text, TextInput, View, type TextInputProps } from "react-native";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { FocusTarget } from "../../focus/FocusTarget";
import { Icon, type IconName } from "../../icons/Icon";
import { alpha, FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts } from "../../theme/tokens";
import { useKeyboardEntry } from "./keyboardOpener";

/**
 * Un champ du jumelage — l'adresse du serveur, l'identifiant, le mot de passe :
 * une ligne pleine de toute la largeur de sa colonne, blanche au focus, son
 * pictogramme et sa valeur (son invite, vide). OK ouvre le clavier système : la saisie passe par un
 * `TextInput` INVISIBLE (le champ natif de tvOS dessinerait sa propre pastille
 * grise dans la nôtre) — à opacité nulle, le moteur de focus ne le choisit
 * jamais ; le champ affiché n'est qu'un texte. Un mot de passe n'y paraît
 * qu'en points, et son clavier masque la saisie.
 *
 * `open()` ouvre le clavier depuis un autre bouton (« Se connecter » vers
 * le premier champ vide) — toujours sur un appui : demandé pendant qu'un
 * autre clavier se retire, il ne s'ouvre pas (mesuré). Avec `caption`, le
 * libellé se lit AU-DESSUS du champ, toujours visible ; l'invite, elle,
 * titre aussi le clavier système.
 *
 * Le geste natif d'ouverture n'est pas ici : la plateforme le fournit
 * (`useKeyboardEntry`, son applicateur) — il oublie d'abord un focus périmé
 * du champ, qu'un clavier qui n'a pas paru laisse derrière lui.
 */

export interface PairingFieldHandle {
  open: () => void;
}

export interface PairingFieldProps {
  focusKey: string;
  icon: IconName;
  /** Le libellé : lu par VoiceOver, et écrit au-dessus du champ avec `caption`. */
  label: string;
  caption?: boolean;
  value: string;
  placeholder: string;
  /** Une vérification en cours : la roue au bout du champ. */
  busy?: boolean;
  secure?: boolean;
  /** Ce que le clavier système doit savoir (type, remplissage automatique, touche de validation). */
  keyboard: Pick<TextInputProps, "keyboardType" | "textContentType" | "returnKeyType" | "autoComplete">;
  onChangeText?: (value: string) => void;
  onSubmitEditing?: () => void;
}

const FIELD = { height: 96, radius: 26 };

/** Au-delà, les points d'un mot de passe ne disent plus rien de plus. */
const MAX_DOTS = 24;

export const PairingField = memo(
  forwardRef<PairingFieldHandle, PairingFieldProps>(function PairingField(
    { focusKey, icon, label, caption, value, placeholder, busy = false, secure = false, keyboard, onChangeText, onSubmitEditing },
    ref,
  ) {
    const input = useRef<TextInput>(null);
    const entry = useKeyboardEntry();
    const openKeyboard = entry?.open;
    const Input = entry?.Input ?? TextInput;
    const open = useCallback(() => {
      const field = input.current;
      if (field) openKeyboard?.(field, focusKey);
    }, [openKeyboard, focusKey]);
    useImperativeHandle(ref, () => ({ open }), [open]);
    const shown = secure ? "•".repeat(Math.min(value.length, MAX_DOTS)) : value;
    return (
      <View style={styles.block}>
        {caption ? <Text style={styles.caption}>{label}</Text> : null}
        <FocusTarget focusKey={focusKey} form="row" onPress={open} accessibilityLabel={label}>
          {(focused) => <Face focused={focused} icon={icon} shown={shown} placeholder={placeholder} busy={busy} />}
        </FocusTarget>
        <Input
          ref={input}
          value={value}
          onChangeText={onChangeText}
          onSubmitEditing={onSubmitEditing}
          placeholder={placeholder}
          secureTextEntry={secure}
          autoCapitalize="none"
          autoCorrect={false}
          spellCheck={false}
          {...keyboard}
          style={styles.hiddenInput}
        />
      </View>
    );
  }),
);

function Face({ focused, icon, shown, placeholder, busy }: { focused: boolean; icon: IconName; shown: string; placeholder: string; busy: boolean }) {
  const skin = useSkin();
  const empty = shown.length === 0;
  const color = focused ? (empty ? FOCUS_INK_SOFT : FOCUS_INK) : empty ? alpha(skin.ink3, 0.8) : skin.ink;
  return (
    <View style={[styles.field, { backgroundColor: focused ? FOCUS_WHITE : skin.fill }]}>
      <Icon name={icon} size={36} color={focused ? FOCUS_INK : skin.ink2} />
      <Text style={[styles.value, { color }]} numberOfLines={1}>{empty ? placeholder : shown}</Text>
      {busy ? <ActivitySpinner size="large" color={focused ? FOCUS_INK : skin.ink} /> : null}
    </View>
  );
}

const styles = StyleSheet.create({
  block: { alignSelf: "stretch" },
  caption: { ...fonts.semibold, fontSize: 23, lineHeight: 31, color: colors.textTertiary, marginBottom: 12 },
  field: { height: FIELD.height, borderRadius: FIELD.radius, flexDirection: "row", alignItems: "center", gap: 22, paddingHorizontal: 30 },
  value: { ...fonts.semibold, flex: 1, fontSize: 31, lineHeight: 42 },
  hiddenInput: { position: "absolute", width: 1, height: 1, opacity: 0 },
});
