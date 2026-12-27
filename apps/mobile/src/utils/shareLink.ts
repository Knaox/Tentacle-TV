import { Platform, Share, findNodeHandle, type View } from "react-native";

/**
 * La feuille de partage du système, pour un lien. iOS veut l'adresse seule (un message en double casse son aperçu) et, sur
 * iPad, d'où part la bulle ; Android ne lit que le message.
 */
export async function shareLink(url: string, from?: View | null): Promise<void> {
  if (Platform.OS === "android") {
    await Share.share({ message: url });
    return;
  }
  const anchor = from ? findNodeHandle(from) : null;
  await Share.share({ url }, anchor !== null ? { anchor } : undefined);
}
