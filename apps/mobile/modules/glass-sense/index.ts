import { requireNativeView, requireOptionalNativeModule } from "expo";
import type { ComponentType } from "react";
import type { ViewProps } from "react-native";

/**
 * Le verre clair qui s'adapte (iOS). `GlassSenseView` porte la teinte et règle seule son opacité d'après ce qui est peint
 * dessous. `null` sans le module (Android, une app plus ancienne) : la teinte reste alors fixe.
 */
const native = requireOptionalNativeModule<{ wake: () => void }>("GlassSense");

export const GlassSenseView: ComponentType<ViewProps & { rule: readonly number[] }> | null = native ? requireNativeView("GlassSense") : null;

/** Ce qui est sous les verres a changé sans qu'un doigt l'ait fait : une page s'est ouverte. */
export const wakeGlass = (): void => native?.wake();
