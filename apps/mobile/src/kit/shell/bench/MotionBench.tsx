/** Les écrans du banc, chacun dans sa peau. Développement et builds du chantier seulement. */
import type { ReactNode } from "react";
import { StyleSheet } from "react-native";
import Animated from "react-native-reanimated";
import { SkinProvider, useSkin } from "../../theme";
import { BenchHome } from "./BenchHome";
import { BenchPage } from "./BenchPage";
import { BenchTitle } from "./BenchTitle";

function Ground({ children }: { children: ReactNode }) {
  const { styles } = useSkin();
  return <Animated.View style={[StyleSheet.absoluteFill, styles.fill.bg]}>{children}</Animated.View>;
}

const skinned = (page: ReactNode) => <SkinProvider><Ground>{page}</Ground></SkinProvider>;

export const MotionBenchHome = () => skinned(<BenchHome />);
export const MotionBenchTitle = () => skinned(<BenchTitle />);
export const MotionBenchPage = () => skinned(<BenchPage />);
