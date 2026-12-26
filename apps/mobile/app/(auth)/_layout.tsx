import { useMemo } from "react";
import { withScreenBoundary } from "@/components/problems/ScreenErrorBoundary";
import { MotionStack } from "@/kit/navigation";
import { useTheme } from "@/theme";

/** L'entrée de l'app : serveur, connexion, inscription, mot de passe oublié, dans leur propre pile. */
export default function AuthLayout() {
  const surface = useTheme().colors.surface.s0;
  const options = useMemo(() => ({ contentStyle: { backgroundColor: surface } }), [surface]);
  return <MotionStack screenOptions={options} screenLayout={withScreenBoundary} />;
}
