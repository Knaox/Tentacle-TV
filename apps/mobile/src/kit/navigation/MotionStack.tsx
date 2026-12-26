/**
 * `MotionStack` : la pile d'expo-router, dessinée par nous. Même usage que `Stack` dans un `_layout` ; les
 * routes, `router.*`, les liens profonds et les notifications ne changent pas. La pile native n'offre que
 * des transitions toutes faites : ni départ d'une image, ni tirage à deux axes, ni reprise en cours.
 */
import { withLayoutContext } from "expo-router";
import { stackRouterOverride } from "expo-router/build/layouts/StackClient";
import {
  createNavigatorFactory, StackRouter, useNavigationBuilder,
  type DefaultNavigatorOptions, type NavigationHelpers, type NavigationProp, type ParamListBase, type StackActionHelpers, type StackRouterOptions,
} from "@react-navigation/native";
import { MotionStackView } from "./MotionStackView";
import type { MotionStackEvents, MotionStackOptions, MotionStackState } from "./motionTypes";

type NavigatorProps = DefaultNavigatorOptions<
  ParamListBase, string | undefined, MotionStackState, MotionStackOptions, MotionStackEvents, NavigationProp<ParamListBase>
> & StackRouterOptions;

function MotionStackNavigator({ id, initialRouteName, children, layout, screenListeners, screenOptions, screenLayout }: NavigatorProps) {
  const { state, descriptors, navigation, NavigationContent } = useNavigationBuilder<
    MotionStackState, StackRouterOptions, StackActionHelpers<ParamListBase>, MotionStackOptions, MotionStackEvents
  >(StackRouter, {
    id, initialRouteName, children, layout, screenListeners, screenOptions, screenLayout,
    // Les mêmes règles qu'expo-router (`singular`, identités de route).
    UNSTABLE_router: stackRouterOverride as never,
  });
  return (
    <NavigationContent>
      <MotionStackView
        state={state}
        descriptors={descriptors as never}
        navigation={navigation as unknown as NavigationHelpers<ParamListBase, MotionStackEvents>}
      />
    </NavigationContent>
  );
}

const { Navigator } = createNavigatorFactory(MotionStackNavigator)();

export const MotionStack = withLayoutContext<MotionStackOptions, typeof Navigator, MotionStackState, MotionStackEvents>(Navigator);
