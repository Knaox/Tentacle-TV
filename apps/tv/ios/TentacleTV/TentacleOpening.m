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
//  - Elle se découvre COMPLÈTE : le pont attend les images encore vides du
//    premier écran, un temps borné (`TentacleOpeningModule.m`).
//  - Le JavaScript décide quand partir (`leave`), pas comment.
//
//  Les mêmes temps que `redesign/screens/overlays/openingTiming.ts`, qui joue
//  l'ouverture partout où ce module n'est pas (Android TV, le banc) : les
//  changer ici, c'est les changer là-bas.
//

#import "TentacleOpening.h"
#import <QuartzCore/QuartzCore.h>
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
/// L'app tarde à devenir active : l'arrivée part quand même.
static const CFTimeInterval kScreenWithin = 0.7;
/// Assez pour que l'image soit envoyée au rendu, trop peu pour se voir.
static const float kUnseen = 0.004;
/// L'encre de l'écran de lancement (`BOOT_INK`).
static const uint32_t kLaunchInk = 0x0D0B13;

static const CGFloat kMascotSize = 430;
static const CGFloat kNameGap = 30;
static const CGFloat kNameSize = 62;
static const CGFloat kNameLeading = 0.98;
static const CGFloat kNameKern = -0.6944; // `midTracking(62)`, `redesign/theme/tokens.ts`

static NSString *const kColorsKey = @"opening_colors";
static NSString *const kLaunchGuardKey = @"tentacle_launch_guard";

static __weak TentacleOpeningView *sCurrent;

static CAMediaTimingFunction *Curve(float a, float b, float c, float d)
{
  return [CAMediaTimingFunction functionWithControlPoints:a :b :c :d];
}

#pragma mark - Les couleurs de la prochaine ouverture

static UIColor *Hex(uint32_t rgb)
{
  return [UIColor colorWithRed:((rgb >> 16) & 255) / 255.0 green:((rgb >> 8) & 255) / 255.0 blue:(rgb & 255) / 255.0 alpha:1];
}

/// Le fond et l'encre de la dernière page couverte : le thème n'est lu que bien après la première image.
/// Au premier lancement, ceux du thème d'office (`bg` et `ink` d'« Encre », `@tentacle-tv/theme`).
static NSArray<UIColor *> *KeptColors(void)
{
  NSArray *office = @[ Hex(0x180A2C), Hex(0xF7F5FE) ];
  NSArray *kept = [NSUserDefaults.standardUserDefaults arrayForKey:kColorsKey];
  if (kept.count != 6) return office;
  for (id value in kept) if (![value isKindOfClass:NSNumber.class]) return office;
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

#pragma mark - La vue

@implementation TentacleOpeningView {
  UIImageView *_mascot;
  UILabel *_name;
  UIActivityIndicatorView *_waiting;
  CFTimeInterval _start;
  BOOL _arrived;
  BOOL _leaving;
  /// Les couleurs de la page, connues avant même l'arrivée.
  NSArray<UIColor *> *_worn;
}

+ (TentacleOpeningView *)current
{
  return sCurrent;
}

+ (void)keepGround:(UIColor *)ground ink:(UIColor *)ink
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

+ (void)playInWindow:(UIWindow *)window
{
  UIImage *mascot = [UIImage imageNamed:@"OpeningMascot"];
  if (window == nil || mascot == nil || UIAccessibilityIsReduceMotionEnabled() || LaunchMayBeSober()) return;
  TentacleOpeningView *opening = [[self alloc] initWithFrame:window.bounds mascot:mascot];
  [window addSubview:opening];
  sCurrent = opening;
  [opening waitForScreen];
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

/// tvOS montre son écran de lancement jusqu'à ce que l'app devienne active : partie avant, l'arrivée se jouait
/// dessous, et la mascotte paraissait d'un bond. D'ici là, ses dessins sont posés, invisibles.
- (void)waitForScreen
{
  _start = CACurrentMediaTime();
  _mascot.layer.opacity = kUnseen;
  _name.layer.opacity = kUnseen;
  self.backgroundColor = Hex(kLaunchInk);
  [NSNotificationCenter.defaultCenter addObserver:self selector:@selector(arrive) name:UIApplicationDidBecomeActiveNotification object:nil];
  [self performSelector:@selector(arrive) withObject:nil afterDelay:kScreenWithin];
  [self performSelector:@selector(leaveForgotten) withObject:nil afterDelay:kForgottenAt];
}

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
  if (_arrived) return;
  _arrived = YES;
  [NSNotificationCenter.defaultCenter removeObserver:self];
  [NSObject cancelPreviousPerformRequestsWithTarget:self selector:@selector(arrive) object:nil];
  _start = CACurrentMediaTime();
  _mascot.layer.opacity = 1;
  _name.layer.opacity = 1;
  NSArray<UIColor *> *colors = _worn ?: KeptColors();
  CAMediaTimingFunction *ease = Curve(0.23, 1, 0.32, 1);
  // L'encre de l'écran de lancement (`BOOT_INK`), puis le fond des pages : aucun éclair entre les deux.
  UIColor *launch = Hex(kLaunchInk);
  self.backgroundColor = colors.firstObject;
  _name.textColor = colors.lastObject;
  [self.layer addAnimation:[self animate:@"backgroundColor" from:(id)launch.CGColor at:_start during:kMascotFor curve:ease] forKey:@"ground"];
  [_mascot.layer addAnimation:[self animate:@"opacity" from:@0 at:_start during:kMascotFor curve:ease] forKey:@"appear"];
  [_mascot.layer addAnimation:[self animate:@"transform.scale" from:@(kMascotFrom) at:_start during:kMascotFor curve:ease] forKey:@"grow"];
  [_name.layer addAnimation:[self animate:@"opacity" from:@0 at:_start + kNameAt during:kNameFor curve:Curve(0.25, 0.1, 0.25, 1)] forKey:@"appear"];

  [self performSelector:@selector(showWaiting) withObject:nil afterDelay:kWaitingAt];
}

- (void)leaveForgotten
{
  [self leaveDuring:0.32 soundLead:-1 done:^{}];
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
  if (!_arrived) {
    _worn = @[ ground, ink ];
    return;
  }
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

- (void)leaveDuring:(CFTimeInterval)duration soundLead:(CFTimeInterval)soundLead done:(dispatch_block_t)done
{
  if (_leaving) {
    done();
    return;
  }
  [self arrive];
  _leaving = YES;
  const CFTimeInterval at = MAX(_start + kPosedAt, CACurrentMediaTime() + kMargin + MAX(0, soundLead));
  if (soundLead >= 0) [TentacleBootSound playAtHostTime:at - soundLead];

  [CATransaction begin];
  [CATransaction setCompletionBlock:^{
    [NSObject cancelPreviousPerformRequestsWithTarget:self];
    [self removeFromSuperview];
    done();
  }];
  // 0,996 dès maintenant (invisible) : la page, jamais dessinée tant qu'elle est cachée, l'est quelques images avant le fondu.
  // Sinon la première image du fondu les attend, et saute.
  CABasicAnimation *fade = [self animate:@"opacity" from:@0.996 at:at during:duration curve:Curve(0.25, 0.1, 0.25, 1)];
  self.layer.opacity = 0;
  [self.layer addAnimation:fade forKey:@"leave"];
  [CATransaction commit];
}

@end
