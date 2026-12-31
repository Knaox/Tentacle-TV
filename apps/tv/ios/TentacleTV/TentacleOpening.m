//
//  TentacleOpening.m
//  TentacleTV (tvOS / Apple TV)
//
//  L'OUVERTURE de l'app (artefact « Mue TV », page 01), jouée par Core Animation.
//
//  Dessinée par React, elle ne partait qu'une fois le JavaScript chargé, puis
//  s'animait sur le fil principal — celui qui monte la première page au même
//  moment : la mascotte marquait des pauses. Ici elle part avec la fenêtre, et
//  c'est le serveur de rendu qui la joue : rien de ce que fait l'app ne la
//  retient, ni son arrivée, ni son fondu vers la page.
//
//  - Trois dessins (le fond, la mascotte, le nom), faits une fois, à leur
//    taille ; que des opacités et une échelle. `allowsGroupOpacity` coupé : le
//    fondu se multiplie dans chacun, aucune surface hors écran.
//  - La page se monte DESSOUS, à sa taille. L'ouverture ne prend ni le focus ni
//    les touches (`userInteractionEnabled`).
//  - Elle se découvre COMPLÈTE : au moment de partir, on attend les images
//    encore vides du premier écran, un temps borné.
//  - Le JavaScript décide quand partir (`leave`), pas comment.
//
//  Les mêmes temps que `redesign/screens/overlays/openingTiming.ts`, qui joue
//  l'ouverture partout où ce module n'est pas (Android TV, le banc) : les
//  changer ici, c'est les changer là-bas.
//

#import "TentacleOpening.h"
#import <QuartzCore/QuartzCore.h>
#import <React/RCTBridgeModule.h>
#import <React/RCTConvert.h>
#import <React/RCTImageView.h>
#import "TentacleBootSound.h"

static const CFTimeInterval kMascotFor = 0.9;
static const CGFloat kMascotFrom = 0.86;
static const CFTimeInterval kNameAt = 0.5;
static const CFTimeInterval kNameFor = 0.5;
static const CFTimeInterval kPosedAt = 1.0;
static const CFTimeInterval kWaitingAt = 2.6;
/// Le JavaScript n'a jamais répondu : l'ouverture se retire quand même.
static const CFTimeInterval kForgottenAt = 25;
/// De quoi programmer le fondu et le son avant leur heure.
static const CFTimeInterval kMargin = 0.034;
static const CFTimeInterval kImagesEvery = 0.034;

static const CGFloat kMascotSize = 430;
static const CGFloat kNameGap = 30;
static const CGFloat kNameSize = 62;
static const CGFloat kNameLeading = 0.98;
static const CGFloat kNameKern = -0.6944; // `midTracking(62)`, `redesign/theme/tokens.ts`

static NSString *const kColorsKey = @"opening_colors";
static NSString *const kLaunchGuardKey = @"tentacle_launch_guard";

static __weak TentacleOpeningView *sOpening;

static CAMediaTimingFunction *Curve(float a, float b, float c, float d)
{
  return [CAMediaTimingFunction functionWithControlPoints:a :b :c :d];
}

#pragma mark - Les couleurs de la prochaine ouverture

/// Le fond et l'encre de la dernière page couverte : le thème n'est lu que bien après la première image.
static void KeepColors(UIColor *ground, UIColor *ink)
{
  NSMutableArray<NSNumber *> *kept = [NSMutableArray new];
  for (UIColor *color in @[ ground, ink ]) {
    CGFloat r = 0, g = 0, b = 0, a = 0;
    if (![color getRed:&r green:&g blue:&b alpha:&a]) return;
    [kept addObjectsFromArray:@[ @(r), @(g), @(b) ]];
  }
  if ([[NSUserDefaults.standardUserDefaults arrayForKey:kColorsKey] isEqualToArray:kept]) return;
  [NSUserDefaults.standardUserDefaults setObject:kept forKey:kColorsKey];
}

static NSArray<UIColor *> *KeptColors(void)
{
  NSArray *kept = [NSUserDefaults.standardUserDefaults arrayForKey:kColorsKey];
  if (kept.count != 6) return nil;
  for (id value in kept) if (![value isKindOfClass:NSNumber.class]) return nil;
  UIColor * (^at)(NSUInteger) = ^(NSUInteger i) {
    return [UIColor colorWithRed:[kept[i] doubleValue] green:[kept[i + 1] doubleValue] blue:[kept[i + 2] doubleValue] alpha:1];
  };
  return @[ at(0), at(3) ];
}

/// Le lancement d'avant est tombé, ou cette version tombe : pas d'ouverture ici (tv-core `boot/launchGuard`, qui tranche).
static BOOL LaunchMayBeSober(void)
{
  NSString *note = [NSUserDefaults.standardUserDefaults stringForKey:kLaunchGuardKey];
  NSData *data = [note dataUsingEncoding:NSUTF8StringEncoding];
  NSDictionary *record = data ? [NSJSONSerialization JSONObjectWithData:data options:0 error:nil] : nil;
  if (![record isKindOfClass:NSDictionary.class]) return NO;
  id failures = record[@"failures"];
  return [record[@"running"] isKindOfClass:NSString.class] || ([failures isKindOfClass:NSNumber.class] && [failures integerValue] >= 2);
}

#pragma mark - Les images du premier écran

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

#pragma mark - La vue

@implementation TentacleOpeningView {
  UIImageView *_mascot;
  UILabel *_name;
  UIActivityIndicatorView *_waiting;
  CFTimeInterval _start;
  BOOL _leaving;
}

+ (void)playInWindow:(UIWindow *)window
{
  UIImage *mascot = [UIImage imageNamed:@"OpeningMascot"];
  if (window == nil || mascot == nil || UIAccessibilityIsReduceMotionEnabled() || LaunchMayBeSober()) return;
  TentacleOpeningView *opening = [[self alloc] initWithFrame:window.bounds mascot:mascot];
  [window addSubview:opening];
  sOpening = opening;
  [opening arrive];
}

- (instancetype)initWithFrame:(CGRect)frame mascot:(UIImage *)mascot
{
  if (!(self = [super initWithFrame:frame])) return nil;
  self.userInteractionEnabled = NO;
  self.accessibilityElementsHidden = YES;
  self.autoresizingMask = UIViewAutoresizingFlexibleWidth | UIViewAutoresizingFlexibleHeight;
  self.layer.allowsGroupOpacity = NO;
  // Au-dessus de la page, même quand React remonte la sienne.
  self.layer.zPosition = 1;

  _mascot = [[UIImageView alloc] initWithImage:mascot];
  _name = [UILabel new];
  UIFont *font = [UIFont fontWithName:@"BricolageCondensedMid-W800" size:kNameSize] ?: [UIFont systemFontOfSize:kNameSize weight:UIFontWeightHeavy];
  _name.attributedText = [[NSAttributedString alloc] initWithString:@"Tentacle TV" attributes:@{ NSFontAttributeName : font, NSKernAttributeName : @(kNameKern) }];
  _name.textAlignment = NSTextAlignmentCenter;
  [self addSubview:_mascot];
  [self addSubview:_name];
  return self;
}

/// La colonne centrée d'`OpeningView` : la mascotte, trente points, le nom dans sa boîte de 1,2 corps.
- (void)layoutSubviews
{
  [super layoutSubviews];
  const CGFloat box = round(kNameSize * 1.2);
  const CGFloat pull = round(kNameSize * (kNameLeading - 1.2) / 2);
  const CGFloat height = kMascotSize + kNameGap + box + 2 * pull;
  const CGFloat top = (self.bounds.size.height - height) / 2;
  const CGFloat middle = self.bounds.size.width / 2;
  _mascot.bounds = CGRectMake(0, 0, kMascotSize, kMascotSize);
  _mascot.center = CGPointMake(middle, top + kMascotSize / 2);
  _name.frame = CGRectMake(0, top + kMascotSize + kNameGap + pull, self.bounds.size.width, box);
  _waiting.center = CGPointMake(middle, self.bounds.size.height - 150 - 18);
}

#pragma mark L'arrivée

- (CABasicAnimation *)animate:(NSString *)path from:(id)from at:(CFTimeInterval)at during:(CFTimeInterval)duration curve:(CAMediaTimingFunction *)curve
{
  CABasicAnimation *animation = [CABasicAnimation animationWithKeyPath:path];
  animation.fromValue = from;
  animation.beginTime = at;
  animation.duration = duration;
  animation.timingFunction = curve;
  animation.fillMode = kCAFillModeBackwards;
  return animation;
}

- (void)arrive
{
  NSArray<UIColor *> *colors = KeptColors();
  _start = CACurrentMediaTime();
  CAMediaTimingFunction *ease = Curve(0.23, 1, 0.32, 1);
  // L'encre de l'écran de lancement (`BOOT_INK`), puis le fond des pages : aucun éclair entre les deux.
  UIColor *launch = [UIColor colorWithRed:13 / 255.0 green:11 / 255.0 blue:19 / 255.0 alpha:1];
  self.backgroundColor = colors.firstObject ?: launch;
  _name.textColor = colors.lastObject ?: UIColor.whiteColor;
  if (colors) [self.layer addAnimation:[self animate:@"backgroundColor" from:(id)launch.CGColor at:_start during:kMascotFor curve:ease] forKey:@"ground"];
  [_mascot.layer addAnimation:[self animate:@"opacity" from:@0 at:_start during:kMascotFor curve:ease] forKey:@"appear"];
  [_mascot.layer addAnimation:[self animate:@"transform.scale" from:@(kMascotFrom) at:_start during:kMascotFor curve:ease] forKey:@"grow"];
  [_name.layer addAnimation:[self animate:@"opacity" from:@0 at:_start + kNameAt during:kNameFor curve:Curve(0.25, 0.1, 0.25, 1)] forKey:@"appear"];

  __weak TentacleOpeningView *weak = self;
  dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(kWaitingAt * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{ [weak showWaiting]; });
  dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(kForgottenAt * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
    [weak leaveDuring:0.32 soundLead:-1 images:0 done:^{}];
  });
}

/// La page tarde : l'indicateur du système, bien sous le nom ; la mascotte ne bouge pas.
- (void)showWaiting
{
  if (_leaving || _waiting) return;
  _waiting = [[UIActivityIndicatorView alloc] initWithActivityIndicatorStyle:UIActivityIndicatorViewStyleLarge];
  _waiting.color = [_name.textColor colorWithAlphaComponent:0.7];
  [self addSubview:_waiting];
  [self setNeedsLayout];
  [_waiting startAnimating];
  [_waiting.layer addAnimation:[self animate:@"opacity" from:@0 at:CACurrentMediaTime() during:0.3 curve:Curve(0.25, 0.1, 0.25, 1)] forKey:@"appear"];
}

- (void)wearGround:(UIColor *)ground ink:(UIColor *)ink
{
  if (_leaving || CGColorEqualToColor(ground.CGColor, self.backgroundColor.CGColor)) {
    _name.textColor = ink;
    return;
  }
  CGColorRef shown = (self.layer.presentationLayer ?: self.layer).backgroundColor;
  CFTimeInterval now = CACurrentMediaTime();
  CABasicAnimation *turn = [self animate:@"backgroundColor" from:(__bridge id)shown at:now during:MAX(0.3, _start + kMascotFor - now) curve:Curve(0.23, 1, 0.32, 1)];
  self.backgroundColor = ground;
  _name.textColor = ink;
  [self.layer addAnimation:turn forKey:@"ground"];
}

- (CFTimeInterval)elapsed
{
  return CACurrentMediaTime() - _start;
}

#pragma mark Le départ

/// `soundLead` : du début du fichier au « ta » ; négatif, en silence. `images` : ce qu'on attend au plus les images de la page.
- (void)leaveDuring:(CFTimeInterval)duration soundLead:(CFTimeInterval)soundLead images:(CFTimeInterval)images done:(dispatch_block_t)done
{
  if (_leaving) {
    done();
    return;
  }
  UIView *page = self.window.rootViewController.view;
  if (images > 0 && page && HasEmptyImage(page, page, 0)) {
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(kImagesEvery * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
      [self leaveDuring:duration soundLead:soundLead images:images - kImagesEvery done:done];
    });
    return;
  }
  _leaving = YES;
  const CFTimeInterval at = MAX(_start + kPosedAt, CACurrentMediaTime() + kMargin + MAX(0, soundLead));
  if (soundLead >= 0) [TentacleBootSound playAtHostTime:at - soundLead];

  [CATransaction begin];
  [CATransaction setCompletionBlock:^{
    [self removeFromSuperview];
    done();
  }];
  CABasicAnimation *fade = [self animate:@"opacity" from:@1 at:at during:duration curve:Curve(0.25, 0.1, 0.25, 1)];
  self.layer.opacity = 0;
  [self.layer addAnimation:fade forKey:@"leave"];
  [CATransaction commit];
}

@end

#pragma mark - Le pont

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
  TentacleOpeningView *opening = sOpening;
  return @(opening ? opening.elapsed * 1000 : -1);
}

/// Le fond et l'encre de la page : pour cette ouverture, et pour la suivante.
RCT_EXPORT_METHOD(wear:(UIColor *)ground ink:(UIColor *)ink)
{
  if (!ground || !ink) return;
  KeepColors(ground, ink);
  [sOpening wearGround:ground ink:ink];
}

RCT_EXPORT_METHOD(leave:(double)fadeMs
                  soundLeadMs:(double)soundLeadMs
                  imagesMs:(double)imagesMs
                  resolver:(RCTPromiseResolveBlock)resolve
                  rejecter:(__unused RCTPromiseRejectBlock)reject)
{
  TentacleOpeningView *opening = sOpening;
  if (!opening) {
    resolve(nil);
    return;
  }
  [opening leaveDuring:fadeMs / 1000 soundLead:soundLeadMs / 1000 images:imagesMs / 1000 done:^{ resolve(nil); }];
}

@end
