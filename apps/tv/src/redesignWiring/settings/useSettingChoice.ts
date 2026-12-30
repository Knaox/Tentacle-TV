import { useCallback, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import type { HeroMode } from "@tentacle-tv/shared";
import type { OwnPinMode } from "@tentacle-tv/tv-core";
import { useCardMetrics } from "../../redesign/cards/cardSizeMode";
import { settingChoices } from "../../redesign/screens/settings/settingsChoices";
import type { ChoiceListModel, LibrarySettingKey, SettingKey, SettingsAccount, SettingsRenderTier } from "../../redesign/screens/settings/settingsTypes";
import { useThemeChoice } from "../../redesign/skin/SkinProvider";
import type { useHomeSettings } from "./useHomeSettings";
import type { SettingsModel } from "./useSettingsModel";

type Open = { kind: "setting"; setting: SettingKey } | { kind: "track"; libraryId: string; key: LibrarySettingKey };

/**
 * LE VOLET des réglages : quel réglage est ouvert, sa liste, et ce que fait un
 * choix. La liste est celle dont la ligne tire sa valeur (`settingChoices`) ;
 * les pistes d'une bibliothèque viennent de `useLibraryTrackPrefs`.
 *
 * Trois choix ont une suite : « Un titre choisi » enchaîne, dans le même volet,
 * sur la liste des favoris ; le mode Lite relance l'interface ; changer ou
 * retirer son code PIN ouvre le pavé, une fois le volet RETIRÉ (`onExited`) —
 * un écran poussé sous une `Modal` ne se verrait pas.
 */
export function useSettingChoice({ model, account, home, renderTier, onOwnPin, onSelectLiteMode }: {
  model: SettingsModel;
  account: SettingsAccount;
  home: ReturnType<typeof useHomeSettings>;
  renderTier: SettingsRenderTier | null;
  onOwnPin: (mode: OwnPinMode) => void;
  onSelectLiteMode?: (mode: SettingsRenderTier["mode"]) => void;
}) {
  const { t } = useTranslation(["settingsTv", "preferences", "trailerPreview", "mue"]);
  const cardSize = useCardMetrics().size;
  const { filmMode } = useThemeChoice();
  const [open, setOpen] = useState<Open | null>(null);
  const afterExit = useRef<(() => void) | null>(null);
  const { playback, libraries, choose, chooseTrack } = model;
  const pin = account.profile?.pin;

  const own = useMemo<ChoiceListModel | null>(() => {
    if (!open) return null;
    if (open.kind === "setting") return settingChoices(open.setting, { playback, home: home.home, renderTier, pin, cardSize, filmMode }, t);
    const setting = libraries.find((library) => library.id === open.libraryId)?.settings.find((entry) => entry.key === open.key);
    return setting ? { title: setting.label, options: setting.choices, selected: setting.selection } : null;
  }, [open, playback, home.home, renderTier, pin, cardSize, filmMode, libraries, t]);

  const { choiceList: favorites, onChoose: chooseFavorite, closeChoices: closeFavorites, onSelectHeroMode } = home;
  const onChoose = useCallback((value: string) => {
    if (!open) return chooseFavorite(value);
    setOpen(null);
    if (open.kind === "track") return chooseTrack(open.libraryId, open.key, value);
    switch (open.setting) {
      case "hero": return onSelectHeroMode(value as HeroMode);
      case "lite": return onSelectLiteMode?.(value as SettingsRenderTier["mode"]);
      case "pin":
        afterExit.current = () => onOwnPin(value as OwnPinMode);
        return undefined;
      default: return choose(open.setting, value);
    }
  }, [open, chooseFavorite, chooseTrack, onSelectHeroMode, onSelectLiteMode, onOwnPin, choose]);

  const onClose = useCallback(() => {
    setOpen(null);
    closeFavorites();
  }, [closeFavorites]);
  const onExited = useCallback(() => {
    const next = afterExit.current;
    afterExit.current = null;
    next?.();
  }, []);

  return {
    list: own ?? favorites,
    onChoose,
    onClose,
    onExited,
    onOpen: useCallback((setting: SettingKey) => setOpen({ kind: "setting", setting }), []),
    onOpenLibrarySetting: useCallback((libraryId: string, key: LibrarySettingKey) => setOpen({ kind: "track", libraryId, key }), []),
  };
}
