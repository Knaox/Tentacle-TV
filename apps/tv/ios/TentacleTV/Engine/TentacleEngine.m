// Déclaration ObjC du module Swift `TentacleEngine` (ancienne architecture RN).
// Les sélecteurs doivent correspondre EXACTEMENT aux méthodes `@objc` Swift.
#import <React/RCTBridgeModule.h>
#import <React/RCTEventEmitter.h>

@interface RCT_EXTERN_MODULE(TentacleEngine, RCTEventEmitter)

RCT_EXTERN_METHOD(configure:(NSString *)deviceJson engineKeys:(NSArray<NSString *> *)engineKeys)

RCT_EXTERN_METHOD(start:(NSString *)configJson
                  resolver:(RCTPromiseResolveBlock)resolve
                  rejecter:(RCTPromiseRejectBlock)reject)

RCT_EXTERN_METHOD(dispatch:(NSString *)intentJson
                  resolver:(RCTPromiseResolveBlock)resolve
                  rejecter:(RCTPromiseRejectBlock)reject)

RCT_EXTERN_METHOD(keysSettled:(RCTPromiseResolveBlock)resolve
                  rejecter:(RCTPromiseRejectBlock)reject)

RCT_EXTERN_METHOD(vaultClear:(RCTPromiseResolveBlock)resolve
                  rejecter:(RCTPromiseRejectBlock)reject)

@end
