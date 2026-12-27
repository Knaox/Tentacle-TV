import { useEffect, useState } from "react";
import { RefreshControl, type RefreshControlProps } from "react-native";
import { useSettledColor } from "../theme";
import { useShellInsets } from "../shell/useShellInsets";

/** Sur la couleur d'une scène, dans les deux modes. */
const ON_SCENE = "#ffffff";

/**
 * Le rond du rafraîchissement, à donner à `ScreenScroll refreshControl` : blanc au-dessus d'une scène, à l'encre sur une page.
 * iOS ignore sa couleur quand elle est là dès le montage (il restait gris sur sombre, invisible) : elle se pose juste après.
 */
export function PageRefresh({ scene, ...props }: Omit<RefreshControlProps, "tintColor" | "colors" | "progressViewOffset"> & { scene: boolean }) {
  const insets = useShellInsets();
  const page = useSettledColor("ink2");
  const color = scene ? ON_SCENE : page;
  const [tint, setTint] = useState<string>();
  useEffect(() => {
    const timer = setTimeout(() => setTint(color), 60);
    return () => clearTimeout(timer);
  }, [color]);
  return <RefreshControl {...props} tintColor={tint} colors={[color]} progressViewOffset={insets.top} />;
}
