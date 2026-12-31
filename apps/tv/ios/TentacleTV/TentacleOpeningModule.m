//
//  TentacleOpeningModule.m
//  TentacleTV (tvOS / Apple TV)
//
//  Le pont de l'ouverture (`TentacleOpening.m`) : le JavaScript dit de quelles
//  couleurs elle est et quand elle part (`redesignWiring/boot/nativeOpening.ts`).
//

#import <React/RCTBridgeModule.h>
#import <React/RCTConvert.h>
#import "TentacleOpening.h"

@interface TentacleOpening : NSObject <RCTBridgeModule>
@end

@implementation TentacleOpening

RCT_EXPORT_MODULE();

+ (BOOL)requiresMainQueueSetup
{
  return NO;
}

- (dispatch_queue_t)methodQueue
{
  return dispatch_get_main_queue();
}

/// Depuis combien de ms elle se joue ; -1 : elle ne se joue pas.
RCT_EXPORT_BLOCKING_SYNCHRONOUS_METHOD(elapsed)
{
  TentacleOpeningView *opening = TentacleOpeningView.current;
  return @(opening ? opening.elapsed * 1000 : -1);
}

/// Le fond et l'encre de la page : pour cette ouverture, et pour la suivante.
RCT_EXPORT_METHOD(wear:(UIColor *)ground ink:(UIColor *)ink)
{
  if (!ground || !ink) return;
  [TentacleOpeningView keepGround:ground ink:ink];
  [TentacleOpeningView.current wearGround:ground ink:ink];
}

/// `soundAheadMs` : ce que la sortie demande d'avance (Android) ; ici la file du système tient l'heure.
RCT_EXPORT_METHOD(leave:(double)fadeMs
                  soundLeadMs:(double)soundLeadMs
                  soundAheadMs:(__unused double)soundAheadMs
                  imagesMs:(double)imagesMs
                  resolver:(RCTPromiseResolveBlock)resolve
                  rejecter:(__unused RCTPromiseRejectBlock)reject)
{
  TentacleOpeningView *opening = TentacleOpeningView.current;
  if (!opening) {
    resolve(nil);
    return;
  }
  [opening leaveDuring:fadeMs / 1000 soundLead:soundLeadMs / 1000 images:imagesMs / 1000 done:^{ resolve(nil); }];
}

@end
