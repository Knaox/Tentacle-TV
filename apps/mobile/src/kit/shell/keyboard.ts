/**
 * Le clavier, dit une fois pour la barre et les feuilles : ce qu'il recouvre depuis le bas de l'écran, et en combien de
 * temps. iOS l'annonce AVANT qu'il ne bouge ; Android ne le dit qu'après, et sans la barre du système (`keyboardCover`).
 * Les évènements qui n'existent pas sur une plateforme n'arrivent simplement jamais.
 */
import { useEffect, useState } from "react";
import { Keyboard, Platform, type KeyboardEvent } from "react-native";
import { keyboardCover } from "@/components/ui/sheet/sheetKeyboard";

export function onKeyboard(safeBottom: number, tell: (cover: number, duration: number) => void): () => void {
  const show = (e: KeyboardEvent) => tell(keyboardCover(Platform.OS, e.endCoordinates.height, safeBottom), e.duration || 250);
  const hide = (e: KeyboardEvent) => tell(0, e?.duration || 250);
  const subs = [
    Keyboard.addListener("keyboardWillShow", show),
    Keyboard.addListener("keyboardDidShow", show),
    Keyboard.addListener("keyboardWillHide", hide),
    Keyboard.addListener("keyboardDidHide", hide),
  ];
  return () => subs.forEach((sub) => sub.remove());
}

/** Le clavier est-il levé ? */
export function useKeyboardUp(): boolean {
  const [up, setUp] = useState(() => Keyboard.isVisible());
  useEffect(() => onKeyboard(0, (cover) => setUp(cover > 0)), []);
  return up;
}
