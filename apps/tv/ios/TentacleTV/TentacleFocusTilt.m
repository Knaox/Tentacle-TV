//
//  TentacleFocusTilt.m
//  TentacleTV (tvOS / Apple TV)
//
//  La carte qui prend le focus SE PENCHE dans le sens du geste, puis se redresse
//  avec un rebond (« Mue TV », `js/mouvement.js`, `tilt`).
//
//  C'est UIKit qui sait dans quel sens le focus est allé (`focusHeading`), au
//  moment même où il se pose ; la télécommande, elle, n'annonce une flèche
//  qu'au relâchement, et rien pour un glissement du pouce. Tout se joue donc
//  ici : la vue se désigne par son repère (`nativeID` « focus:tilt », posé par
//  la carte), et l'animation s'AJOUTE à sa transformation — l'agrandissement du
//  focus, joué par Reanimated sur la même vue, continue dessous.
//
//  Un focus posé par l'app (retour d'une fiche, entrée d'une page) n'a pas de
//  sens : rien ne se penche. Animations réduites : rien non plus.
//

#import <QuartzCore/QuartzCore.h>
#import <React/UIView+React.h>
#import <UIKit/UIKit.h>

static NSString *const kTilt = @"focus:tilt";
/// Ce qui se penche avec elle, dessiné à CÔTÉ de la cible : le cadre d'une carte qui s'ouvre.
static NSString *const kAlong = @"focus:tilt:along";
/// Les ressorts de `TV_MOTION.spring.pop` : réponse 0,5 s, amortissement 0,62.
static const CGFloat kResponse = 0.5, kDamping = 0.62;
/// La perspective, en points, et les angles : 13° de côté, 10° de haut en bas.
static const CGFloat kPerspective = 900;
static const CGFloat kSide = 13 * M_PI / 180, kUp = 10 * M_PI / 180;

@interface TentacleFocusTilt : NSObject
@end

@implementation TentacleFocusTilt

+ (void)load
{
  [NSNotificationCenter.defaultCenter addObserver:self
                                         selector:@selector(focusDidUpdate:)
                                             name:UIFocusDidUpdateNotification
                                           object:nil];
}

/// La vue qui porte `mark`, sous `root` : jamais loin.
+ (UIView *)viewMarked:(NSString *)mark in:(UIView *)root
{
  NSMutableArray<UIView *> *queue = [NSMutableArray arrayWithObject:root];
  for (NSUInteger i = 0; i < queue.count && i < 16; i++) {
    if ([queue[i].nativeID isEqualToString:mark]) {
      return queue[i];
    }
    [queue addObjectsFromArray:queue[i].subviews];
  }
  return nil;
}

/// Ce qui se penche : l'image de la carte (avec son cadre blanc), et ce qui l'accompagne à côté de la cible.
+ (NSArray<UIView *> *)tiltedFor:(UIView *)target
{
  UIView *image = [self viewMarked:kTilt in:target];
  if (image == nil) {
    return @[];
  }
  NSMutableArray<UIView *> *tilted = [NSMutableArray arrayWithObject:image];
  for (UIView *beside in target.superview.subviews) {
    if (beside != target && [beside.nativeID isEqualToString:kAlong]) {
      [tilted addObject:beside];
    }
  }
  return tilted;
}

+ (void)focusDidUpdate:(NSNotification *)notification
{
  UIFocusUpdateContext *context = notification.userInfo[UIFocusUpdateContextKey];
  UIView *next = context.nextFocusedView;
  if (next == nil || UIAccessibilityIsReduceMotionEnabled()) {
    return;
  }
  CGFloat x = 0, y = 0;
  if (context.focusHeading & UIFocusHeadingLeft) {
    y = -kSide;
  } else if (context.focusHeading & UIFocusHeadingRight) {
    y = kSide;
  } else if (context.focusHeading & UIFocusHeadingUp) {
    x = kUp;
  } else if (context.focusHeading & UIFocusHeadingDown) {
    x = -kUp;
  } else {
    return;
  }
  NSArray<UIView *> *tilted = [self tiltedFor:next];
  if (tilted.count == 0) {
    return;
  }
  CATransform3D leaning = CATransform3DIdentity;
  leaning.m34 = -1 / kPerspective;
  leaning = x != 0 ? CATransform3DRotate(leaning, x, 1, 0, 0) : CATransform3DRotate(leaning, y, 0, 1, 0);

  CASpringAnimation *straighten = [CASpringAnimation animationWithKeyPath:@"transform"];
  CGFloat omega = 2 * M_PI / kResponse;
  straighten.mass = 1;
  straighten.stiffness = omega * omega;
  straighten.damping = 2 * kDamping * omega;
  straighten.additive = YES;
  straighten.fromValue = [NSValue valueWithCATransform3D:leaning];
  straighten.toValue = [NSValue valueWithCATransform3D:CATransform3DIdentity];
  straighten.duration = straighten.settlingDuration;
  for (UIView *view in tilted) {
    [view.layer addAnimation:straighten forKey:kTilt];
  }
}

@end
