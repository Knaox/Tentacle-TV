//
//  TentacleOpeningModule.m
//  TentacleTV (tvOS / Apple TV)
//
//  Le pont de l'ouverture (`TentacleOpening.m`) : le JavaScript dit de quelles
//  couleurs elle est et quand elle part (`redesignWiring/boot/nativeOpening.ts`).
//

#import <React/RCTBridgeModule.h>
#import <React/RCTConvert.h>
#import <React/RCTImageView.h>
#import "TentacleOpening.h"

static const CFTimeInterval kImagesEvery = 0.034;

/// Une image de la page, à l'écran, demandée et pas encore là — même encore transparente : elle attend souvent d'être chargée pour paraître.
static BOOL HasEmptyImage(UIView *view, UIView *root, NSUInteger depth)
{
  if (view.hidden || depth > 80) return NO;
  if ([view isKindOfClass:RCTImageView.class]) {
    RCTImageView *image = (RCTImageView *)view;
    // Les pixels sont dans la vue du dedans (`TentacleRoundImage.m`).
    UIImageView *picture = (UIImageView *)view.subviews.firstObject;
    if ([picture isKindOfClass:UIImageView.class] && picture.image == nil && image.imageSources.count > 0) {
      CGRect frame = [view convertRect:view.bounds toView:root];
      return !CGRectIsEmpty(frame) && CGRectIntersectsRect(frame, root.bounds);
    }
    return NO;
  }
  for (UIView *child in view.subviews) if (HasEmptyImage(child, root, depth + 1)) return YES;
  return NO;
}

/// La page se découvre complète : ses images à l'écran d'abord, un temps borné.
static void WhenDrawn(CFTimeInterval left, dispatch_block_t go)
{
  UIView *page = TentacleOpeningView.current.window.rootViewController.view;
  if (left <= 0 || page == nil || !HasEmptyImage(page, page, 0)) {
    go();
    return;
  }
  dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(kImagesEvery * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
    WhenDrawn(left - kImagesEvery, go);
  });
}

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
  WhenDrawn(imagesMs / 1000, ^{
    TentacleOpeningView *opening = TentacleOpeningView.current;
    if (opening) [opening leaveDuring:fadeMs / 1000 soundLead:soundLeadMs / 1000 done:^{ resolve(nil); }];
    else resolve(nil);
  });
}

@end
