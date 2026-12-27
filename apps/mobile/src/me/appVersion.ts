import * as Application from "expo-application";
import Constants from "expo-constants";

/** La version du binaire (posée à la construction de chaque plateforme) ; celle de la configuration en repli. */
export const APP_VERSION: string = Application.nativeApplicationVersion ?? Constants.expoConfig?.version ?? "";
export const APP_BUILD: string | null = Application.nativeBuildVersion;
