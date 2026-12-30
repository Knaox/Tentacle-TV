// En-tête pont ObjC → Swift : ce que le module Swift `PrismBridge` doit voir de
// React Native (module de pont, émetteur d'évènements).
#import <React/RCTBridgeModule.h>
#import <React/RCTEventEmitter.h>
// La liaison C du moteur Rust, partagée avec le mobile (`packages/core-native`) : ce que lit `TentacleEngine`.
#import "../../../../packages/core-native/ios/TentacleCoreBridge.h"
