import { LanguagesScreen } from "@/me/languages/LanguagesScreen";
import { Only } from "@/me/parts/Only";

export default function LanguagesRoute() {
  return <Only entry="mediaLanguages"><LanguagesScreen /></Only>;
}
