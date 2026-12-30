//
//  TentaclePageFlight.m
//  TentacleTV (tvOS / Apple TV)
//
//  Le passage d'une page à l'autre (« Mue TV », `js/mouvement.js`) : l'affiche
//  d'une carte devient l'image de la fiche, et y retourne.
//
//  La pile native (react-native-screens) joue ses fondus par un animateur
//  UIKit ; son patch Tentacle demande d'abord ici (`durationFrom:to:push:`,
//  puis `animate:…`). Les pages se désignent elles-mêmes par le `nativeID` de
//  leurs vues (`redesign/motion/ArrivalPage`) — aucun appel du JS, aucun état :
//
//  - `page:hold` : la page qui s'ouvre porte l'image d'une carte en vol. Elle
//    est posée telle quelle, sans fondu ; celle d'avant reste dessous le temps
//    que son fond se ferme. Le vol lui-même est à elle (Reanimated).
//  - `page:art:x,y,l,h` (dans la page qu'on QUITTE) : son image, et la carte où
//    elle rentre. Tout se joue ici, par Core Animation : React a déjà démonté
//    la page, ses vues ne bougent plus.
//  - `page` ou `page:hold` seul, au retour : la page descend de quelques points
//    en s'effaçant. De même si la carte n'est plus à sa place (rangée relue,
//    titre retiré, page défilée) : jamais une image vers un cadre vide.
//
//  Sans aucun de ces repères, ou animations réduites : le fondu de la pile.
//
//  Rendu : une seule vue d'image de plus, dont le CADRE change (l'image se
//  recadre dans `contentsGravity`, sans surface à part), jamais d'arrondi : une
//  découpe arrondie dont la taille change a fait tomber le rendu de l'appareil.
//

#import <React/UIView+React.h>
#import <UIKit/UIKit.h>

static NSString *const kPage = @"page";
static NSString *const kHold = @"page:hold";
static NSString *const kArt = @"page:art:";

/// Le fond de la page se ferme en 340 ms (`ArrivalPage`, GROUND_MS) ; ensuite, rien de celle d'avant ne se voit.
static const NSTimeInterval kHoldDuration = 0.34;
static const NSTimeInterval kFlightDuration = 0.38;
/// Les derniers instants du retour : l'image s'efface sur la vraie carte, dont les coins sont ronds.
static const NSTimeInterval kLandDuration = 0.06;
static const NSTimeInterval kLeaveDuration = 0.22;
static const CGFloat kLeaveDrop = 26;

/// La première vue dont le repère convient, au plus près de la racine.
static UIView *TentacleMarked(UIView *root, BOOL (^matches)(NSString *mark))
{
  NSMutableArray<UIView *> *queue = [NSMutableArray arrayWithObject:root];
  for (NSUInteger i = 0; i < queue.count; i++) {
    UIView *view = queue[i];
    NSString *mark = view.nativeID;
    if (mark != nil && matches(mark)) {
      return view;
    }
    [queue addObjectsFromArray:view.subviews];
  }
  return nil;
}

/// La racine de la page (`ArrivalPage`) : tout en haut de l'écran, on ne la cherche pas jusque dans ses rangées.
static UIView *TentaclePageRoot(UIView *screen)
{
  NSMutableArray<UIView *> *queue = [NSMutableArray arrayWithObject:screen];
  for (NSUInteger i = 0; i < queue.count && i < 80; i++) {
    UIView *view = queue[i];
    if ([view.nativeID isEqualToString:kPage] || [view.nativeID isEqualToString:kHold]) {
      return view;
    }
    [queue addObjectsFromArray:view.subviews];
  }
  return nil;
}

/// L'image qu'on VOIT dans `root` : deux calques s'y croisent en fondu, on prend le plus opaque.
static UIImageView *TentacleShownImage(UIView *root)
{
  UIImageView *best = nil;
  CGFloat bestAlpha = 0.01;
  NSMutableArray<NSDictionary *> *queue = [NSMutableArray arrayWithObject:@{@"view" : root, @"alpha" : @1}];
  for (NSUInteger i = 0; i < queue.count; i++) {
    UIView *view = queue[i][@"view"];
    CGFloat alpha = [queue[i][@"alpha"] doubleValue];
    if ([view isKindOfClass:UIImageView.class] && ((UIImageView *)view).image != nil && alpha > bestAlpha) {
      best = (UIImageView *)view;
      bestAlpha = alpha;
    }
    for (UIView *child in view.subviews) {
      if (!child.hidden) {
        [queue addObject:@{@"view" : child, @"alpha" : @(alpha * child.alpha)}];
      }
    }
  }
  return best;
}

/// « page:art:168,600,280,420 ».
static CGRect TentacleBox(NSString *mark)
{
  NSArray<NSString *> *parts = [[mark substringFromIndex:kArt.length] componentsSeparatedByString:@","];
  if (parts.count != 4) {
    return CGRectNull;
  }
  return CGRectMake(parts[0].doubleValue, parts[1].doubleValue, parts[2].doubleValue, parts[3].doubleValue);
}

/// La carte est toujours là : une image, à l'écran, à la place et à la taille notées au départ — à l'agrandissement du
/// focus près. Une carte OUVERTE n'a pas d'image en son milieu : son affiche en tient la gauche, ses mots la droite.
static BOOL TentacleHasCard(UIView *page, CGRect box)
{
  NSMutableArray<UIView *> *queue = [NSMutableArray arrayWithObject:page];
  for (NSUInteger i = 0; i < queue.count; i++) {
    UIView *view = queue[i];
    if ([view isKindOfClass:UIImageView.class] && ((UIImageView *)view).image != nil) {
      CGRect at = [view convertRect:view.bounds toView:page];
      BOOL centred = fabs(CGRectGetMidX(at) - CGRectGetMidX(box)) < 24;
      BOOL leading = at.size.width < box.size.width && fabs(CGRectGetMinX(at) - CGRectGetMinX(box)) < 24;
      BOOL near = (centred || leading) && fabs(CGRectGetMidY(at) - CGRectGetMidY(box)) < 24;
      if (near && fabs(at.size.height - box.size.height) < box.size.height * 0.2) {
        return YES;
      }
    }
    for (UIView *child in view.subviews) {
      if (!child.hidden && child.alpha > 0.01) {
        [queue addObject:child];
      }
    }
  }
  return NO;
}

static UIViewPropertyAnimator *TentacleRun(NSTimeInterval duration, CGPoint c1, CGPoint c2, dispatch_block_t changes)
{
  UICubicTimingParameters *curve = [[UICubicTimingParameters alloc] initWithControlPoint1:c1 controlPoint2:c2];
  UIViewPropertyAnimator *animator = [[UIViewPropertyAnimator alloc] initWithDuration:duration timingParameters:curve];
  [animator addAnimations:changes];
  [animator startAnimation];
  return animator;
}

static const CGPoint kLinear1 = {0, 0}, kLinear2 = {1, 1};
/// `cubic-bezier(.4, 0, .2, 1)` : la courbe du retour.
static const CGPoint kBack1 = {0.4, 0}, kBack2 = {0.2, 1};

@interface TentaclePageFlight : NSObject
@end

@implementation TentaclePageFlight

/// La durée de ce passage, ou 0 : la pile joue le sien.
+ (NSTimeInterval)durationFrom:(UIView *)from to:(UIView *)to push:(BOOL)push
{
  if (UIAccessibilityIsReduceMotionEnabled()) {
    return 0;
  }
  if (push) {
    return [TentaclePageRoot(to).nativeID isEqualToString:kHold] ? kHoldDuration : 0;
  }
  UIView *page = TentaclePageRoot(from);
  if (page == nil) {
    return 0;
  }
  return [self artIn:page landingIn:to] != nil ? kFlightDuration : kLeaveDuration;
}

/// L'image de la page qu'on quitte, si elle a une carte où rentrer. Seule une page venue d'une carte
/// (`page:hold`) en a une : ailleurs, on ne parcourt rien.
+ (UIView *)artIn:(UIView *)page landingIn:(UIView *)to
{
  if (![page.nativeID isEqualToString:kHold]) {
    return nil;
  }
  UIView *art = TentacleMarked(page, ^BOOL(NSString *mark) {
    return [mark hasPrefix:kArt];
  });
  if (art == nil) {
    return nil;
  }
  CGRect box = TentacleBox(art.nativeID);
  return !CGRectIsNull(box) && TentacleHasCard(to, box) ? art : nil;
}

/// Joue le passage et le termine. À n'appeler que si `durationFrom:to:push:` a rendu une durée.
+ (void)animate:(id<UIViewControllerContextTransitioning>)context from:(UIView *)from to:(UIView *)to push:(BOOL)push
{
  UIView *container = context.containerView;
  void (^finish)(void) = ^{
    [context completeTransition:!context.transitionWasCancelled];
  };
  if (push) {
    // Rien à animer : la page arrive d'elle-même. Celle d'avant tient dessous le temps qu'il faut,
    // et se voit : les fonds posés derrière la page (l'écran de la pile, son conteneur) s'effacent d'ici là.
    NSMapTable<UIView *, UIColor *> *grounds = [NSMapTable strongToStrongObjectsMapTable];
    for (UIView *view = TentaclePageRoot(to).superview; view != nil; view = view.superview) {
      if (view.backgroundColor != nil) {
        [grounds setObject:view.backgroundColor forKey:view];
        view.backgroundColor = UIColor.clearColor;
      }
      if (view == to) {
        break;
      }
    }
    [container addSubview:to];
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (int64_t)(kHoldDuration * NSEC_PER_SEC)), dispatch_get_main_queue(), ^{
      for (UIView *view in grounds) {
        view.backgroundColor = [grounds objectForKey:view];
      }
      finish();
    });
    return;
  }

  [container insertSubview:to belowSubview:from];
  UIView *page = TentaclePageRoot(from);
  UIView *art = [self artIn:page landingIn:to];
  UIImageView *shown = art == nil ? nil : TentacleShownImage(art);
  CGRect box = art == nil ? CGRectNull : TentacleBox(art.nativeID);
  if (shown == nil || CGRectIsNull(box)) {
    UIViewPropertyAnimator *leave = TentacleRun(kLeaveDuration, kBack1, kBack2, ^{
      from.alpha = 0;
      from.transform = CGAffineTransformMakeTranslation(0, kLeaveDrop);
    });
    [leave addCompletion:^(UIViewAnimatingPosition position) {
      from.alpha = 1;
      from.transform = CGAffineTransformIdentity;
      finish();
    }];
    return;
  }

  // Son fond, puis son image, entre la page d'avant et ce qu'elle écrit : le texte s'efface par-dessus.
  UIView *ground = [[UIView alloc] initWithFrame:container.bounds];
  ground.backgroundColor = page.backgroundColor;
  UIImageView *flying = [[UIImageView alloc] initWithFrame:[shown convertRect:shown.bounds toView:container]];
  flying.image = shown.image;
  flying.contentMode = UIViewContentModeScaleAspectFill;
  flying.clipsToBounds = YES;
  [container insertSubview:ground belowSubview:from];
  [container insertSubview:flying belowSubview:from];
  for (UIView *view = art; view != nil && view != container; view = view.superview) {
    view.backgroundColor = UIColor.clearColor;
  }
  art.hidden = YES;

  TentacleRun(0.14, kLinear1, kLinear2, ^{
    from.alpha = 0;
  });
  TentacleRun(0.2, kLinear1, kLinear2, ^{
    ground.alpha = 0;
  });
  UIViewPropertyAnimator *flight = TentacleRun(kFlightDuration, kBack1, kBack2, ^{
    flying.frame = box;
  });
  UIViewPropertyAnimator *land = [[UIViewPropertyAnimator alloc] initWithDuration:kLandDuration
                                                                            curve:UIViewAnimationCurveLinear
                                                                       animations:^{
                                                                         flying.alpha = 0;
                                                                       }];
  [land startAnimationAfterDelay:kFlightDuration - kLandDuration];
  [flight addCompletion:^(UIViewAnimatingPosition position) {
    [ground removeFromSuperview];
    [flying removeFromSuperview];
    finish();
  }];
}

@end
