import { useCoreFeature } from "@tentacle-tv/api-client";
import { Only } from "@/me/parts/Only";
import { StatsScreen } from "@/me/stats/StatsScreen";

export default function StatsRoute() {
  return <Only served={useCoreFeature("community.stats")}><StatsScreen /></Only>;
}
