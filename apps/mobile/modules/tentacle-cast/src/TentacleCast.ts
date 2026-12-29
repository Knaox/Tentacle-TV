import { NativeModule, requireOptionalNativeModule } from "expo";
import { Platform } from "react-native";

/** L'état des TV autour : « aucune », « pas reliée », « connexion », « reliée ». */
export type CastAvailability = "unavailable" | "noDevices" | "notConnected" | "connecting" | "connected";

export interface CastStateEvent {
  state: CastAvailability;
  deviceName: string | null;
}

type CastEvents = {
  onCastState: (event: CastStateEvent) => void;
};

declare class TentacleCastNativeModule extends NativeModule<CastEvents> {
  start(): Promise<boolean>;
  getState(): Promise<CastStateEvent>;
  showPicker(): Promise<boolean>;
  attach(session: number): Promise<void>;
  detach(): Promise<void>;
  endSession(): Promise<void>;
}

const native = Platform.OS === "android" ? requireOptionalNativeModule<TentacleCastNativeModule>("TentacleCast") : null;

const ignore = () => undefined;

export const TentacleCast = {
  /** Démarre Google Cast ; faux sans le module ou sans Google Play services. */
  start: (): Promise<boolean> => native?.start().catch(() => false) ?? Promise.resolve(false),
  getState: (): Promise<CastStateEvent | null> => native?.getState().catch(() => null) ?? Promise.resolve(null),
  showPicker: (): void => { native?.showPicker().catch(ignore); },
  /** La télé joue cette séance de lecture : le moteur la mène, en natif, jusqu'à `detach`. */
  attach: (session: number): void => { native?.attach(session).catch(ignore); },
  detach: (): void => { native?.detach().catch(ignore); },
  endSession: (): void => { native?.endSession().catch(ignore); },
  addListener<E extends keyof CastEvents>(event: E, listener: CastEvents[E]): { remove: () => void } | null {
    return native?.addListener(event, listener) ?? null;
  },
};
