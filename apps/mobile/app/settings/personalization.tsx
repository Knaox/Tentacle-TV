import { Redirect } from "expo-router";

/** L'ancien volet « Accueil et recommandations » : une page de « Moi ». Les liens d'avant y mènent. */
export default function LegacySettingsRedirect() {
  return <Redirect href="/profile/home" />;
}
