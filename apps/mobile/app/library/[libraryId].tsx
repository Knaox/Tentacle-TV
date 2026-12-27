import { useLocalSearchParams } from "expo-router";
import { LibraryScreen } from "@/screens/LibraryScreen";

export default function LibraryRoute() {
  const { libraryId, libraryName } = useLocalSearchParams<{ libraryId: string; libraryName?: string }>();
  return <LibraryScreen key={libraryId} libraryId={libraryId!} libraryName={libraryName} />;
}
