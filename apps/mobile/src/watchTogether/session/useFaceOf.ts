import { useMemo } from "react";
import { useRoomSession } from "./roomStore";

/** La photo d'un membre, s'il en a une ; parti, ou sans photo : son initiale (`Face`). */
export function useFaceOf(userId: string): string | undefined {
  const places = useRoomSession()?.places;
  return useMemo(() => places?.find((place) => place.userId === userId)?.face.photo, [places, userId]);
}
