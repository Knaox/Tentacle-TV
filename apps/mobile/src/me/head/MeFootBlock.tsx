import { View } from "react-native";
import type { HandheldHere } from "@tentacle-tv/core/generated/HandheldHere";
import { SignOut, VersionLine } from "./MeFoot";

export function MeFootBlock({ here }: { here: HandheldHere | undefined }) {
  return (
    <>
      <View style={{ height: 14 }} />
      <SignOut />
      <VersionLine here={here} center />
    </>
  );
}
