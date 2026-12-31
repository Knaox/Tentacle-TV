// Déclaration ObjC du module Swift `TentacleVoiceSearch` (ancienne architecture RN).
#import <React/RCTBridgeModule.h>
#import <React/RCTEventEmitter.h>

@interface RCT_EXTERN_MODULE(TentacleVoiceSearch, RCTEventEmitter)

RCT_EXTERN_METHOD(take:(RCTPromiseResolveBlock)resolve rejecter:(RCTPromiseRejectBlock)reject)

@end
