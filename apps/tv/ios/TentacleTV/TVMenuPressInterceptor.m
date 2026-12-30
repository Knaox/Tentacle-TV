//
//  TVMenuPressInterceptor.m
//  TentacleTV (tvOS / Apple TV)
//
//  Une `View` qui prend le bouton Menu (Retour de la Siri Remote) quand le
//  focus est dans son sous-arbre, et le rend au JS au lieu de le laisser à
//  UIKit. Posée comme conteneur racine du rail latéral.
//
//  Le rail est monté À CÔTÉ du navigateur, hors des view controllers des
//  écrans : un appui Menu parti de l'une de ses entrées ne traverse aucun
//  `RNSScreen` (où le patch de react-native-screens le rend à
//  `usePreventRemove`), ni le `UINavigationController` de la pile, dont le
//  geste Menu n'est posé que dans SA hiérarchie de vues. Il remontait donc la
//  chaîne de répondeurs jusqu'à `UIApplication`, qui suspend l'application —
//  Menu depuis le rail quittait l'app, sur n'importe quel écran.
//
//  Ici on l'arrête en chemin, tant que `enabled` le demande, et le JS décide
//  (`navigationRef.goBack()`, que `usePreventRemove` intercepte comme depuis le
//  contenu). `enabled` faux laisse l'appui intact : à la racine de l'accueil,
//  quitter l'application reste la règle tvOS, et seul UIKit sait le faire.
//
//  Pourquoi pas `TVEventControl.enableTVMenuKey()` : son geste se pose sur la
//  vue racine, donc prend AUSSI les appuis partis du contenu, en concurrence
//  avec le dépilage natif ; et l'activer au gré du focus depuis le JS court
//  toujours derrière le focus réel. Ici, c'est UIKit qui livre l'appui à
//  l'élément focalisé à l'instant même : rien à synchroniser.
//
//  Pendant le PASSAGE d'une page à l'autre, UIKit livre l'appui à la vue de la
//  transition, hors de toute page : aucune portée ne le voit, et il quittait
//  l'application — Retour juste après OK, ou deux Retours de suite. Un geste
//  posé sur la fenêtre le prend, ce moment-là seulement, et le rend à la page
//  arrivée : il vaut l'appui qui serait venu juste après (`TVMenuDuringPassage`).
//

#import <React/RCTViewManager.h>
#import <React/RCTTVView.h>

@interface TVMenuPressInterceptor : RCTTVView

/// Prendre les appuis Menu du sous-arbre. Faux : UIKit les reçoit comme avant.
@property (nonatomic, assign) BOOL enabled;
@property (nonatomic, copy) RCTDirectEventBlock onMenuPress;

@end

/// Menu pendant le passage d'une page à l'autre (cf. en-tête). Un par fenêtre.
@interface TVMenuDuringPassage : NSObject <UIGestureRecognizerDelegate>
+ (void)watchWindow:(UIWindow *)window;
@end

@implementation TVMenuPressInterceptor {
  // L'appui en cours a été pris dès son début. La décision tient jusqu'à sa
  // fin : `enabled` peut basculer entre les deux (une navigation en vol), et
  // UIKit ne doit jamais recevoir la fin d'un appui dont il n'a pas vu le début
  // — ni l'inverse.
  BOOL _menuPressTaken;
}

- (void)didMoveToWindow
{
  [super didMoveToWindow];
  if (self.window) {
    [TVMenuDuringPassage watchWindow:self.window];
  }
}

static BOOL TVContainsMenuPress(NSSet<UIPress *> *presses)
{
  for (UIPress *press in presses) {
    if (press.type == UIPressTypeMenu) {
      return YES;
    }
  }
  return NO;
}

// Les autres appuis d'un même lot suivent leur chemin : seul Menu est pris.
static NSSet<UIPress *> *TVPressesOtherThanMenu(NSSet<UIPress *> *presses)
{
  return [presses objectsPassingTest:^BOOL(UIPress *press, BOOL *stop) {
    return press.type != UIPressTypeMenu;
  }];
}

- (void)pressesBegan:(NSSet<UIPress *> *)presses withEvent:(UIPressesEvent *)event
{
  if (!TVContainsMenuPress(presses) || !self.enabled || !self.onMenuPress) {
    [super pressesBegan:presses withEvent:event];
    return;
  }
  _menuPressTaken = YES;
  NSSet<UIPress *> *others = TVPressesOtherThanMenu(presses);
  if (others.count > 0) {
    [super pressesBegan:others withEvent:event];
  }
}

- (void)pressesChanged:(NSSet<UIPress *> *)presses withEvent:(UIPressesEvent *)event
{
  if (!_menuPressTaken || !TVContainsMenuPress(presses)) {
    [super pressesChanged:presses withEvent:event];
    return;
  }
  NSSet<UIPress *> *others = TVPressesOtherThanMenu(presses);
  if (others.count > 0) {
    [super pressesChanged:others withEvent:event];
  }
}

- (void)pressesEnded:(NSSet<UIPress *> *)presses withEvent:(UIPressesEvent *)event
{
  if (!_menuPressTaken || !TVContainsMenuPress(presses)) {
    [super pressesEnded:presses withEvent:event];
    return;
  }
  _menuPressTaken = NO;
  NSSet<UIPress *> *others = TVPressesOtherThanMenu(presses);
  if (others.count > 0) {
    [super pressesEnded:others withEvent:event];
  }
  // Au relâchement, comme le dépilage natif et le patch de react-native-screens.
  if (self.onMenuPress) {
    self.onMenuPress(@{});
  }
}

- (void)pressesCancelled:(NSSet<UIPress *> *)presses withEvent:(UIPressesEvent *)event
{
  if (!_menuPressTaken || !TVContainsMenuPress(presses)) {
    [super pressesCancelled:presses withEvent:event];
    return;
  }
  // Appui annulé (appui long repris par le système, par exemple) : rien à dire.
  _menuPressTaken = NO;
  NSSet<UIPress *> *others = TVPressesOtherThanMenu(presses);
  if (others.count > 0) {
    [super pressesCancelled:others withEvent:event];
  }
}

@end

@implementation TVMenuDuringPassage

+ (void)watchWindow:(UIWindow *)window
{
  static TVMenuDuringPassage *shared;
  static dispatch_once_t once;
  dispatch_once(&once, ^{
    shared = [TVMenuDuringPassage new];
  });
  for (UIGestureRecognizer *gesture in window.gestureRecognizers) {
    if (gesture.delegate == shared) {
      return;
    }
  }
  UITapGestureRecognizer *menu = [[UITapGestureRecognizer alloc] initWithTarget:shared action:@selector(menuDuringPassage:)];
  menu.allowedPressTypes = @[ @(UIPressTypeMenu) ];
  menu.delegate = shared;
  [window addGestureRecognizer:menu];
}

/// La pile des écrans de l'app : la première rencontrée sous la racine.
static UINavigationController *TVScreenStack(UIViewController *controller)
{
  if ([controller isKindOfClass:UINavigationController.class]) {
    return (UINavigationController *)controller;
  }
  for (UIViewController *child in controller.childViewControllers) {
    UINavigationController *stack = TVScreenStack(child);
    if (stack) {
      return stack;
    }
  }
  return nil;
}

/// La portée de la page qui prend Menu, dans son sous-arbre.
static TVMenuPressInterceptor *TVMenuTaker(UIView *view)
{
  if ([view isKindOfClass:TVMenuPressInterceptor.class]) {
    TVMenuPressInterceptor *scope = (TVMenuPressInterceptor *)view;
    if (scope.enabled && scope.onMenuPress) {
      return scope;
    }
  }
  for (UIView *child in view.subviews) {
    TVMenuPressInterceptor *scope = TVMenuTaker(child);
    if (scope) {
      return scope;
    }
  }
  return nil;
}

// Un passage joue, et l'appui n'est dans aucune portée. Partout ailleurs, l'appui suit son chemin.
- (BOOL)gestureRecognizer:(UIGestureRecognizer *)gesture shouldReceivePress:(UIPress *)press
{
  UIWindow *window = (UIWindow *)gesture.view;
  if (!TVScreenStack(window.rootViewController).transitionCoordinator) {
    return NO;
  }
  for (UIResponder *responder = press.responder; responder; responder = responder.nextResponder) {
    if ([responder isKindOfClass:TVMenuPressInterceptor.class]) {
      return NO;
    }
  }
  return YES;
}

- (void)menuDuringPassage:(UIGestureRecognizer *)gesture
{
  UINavigationController *stack = TVScreenStack(((UIWindow *)gesture.view).rootViewController);
  dispatch_block_t giveBack = ^{
    // Au tour suivant : la page est posée. Une fenêtre s'est ouverte par-dessus : l'appui ne valait pas pour elle.
    dispatch_async(dispatch_get_main_queue(), ^{
      UIViewController *page = stack.topViewController;
      if (page.presentedViewController) {
        return;
      }
      TVMenuPressInterceptor *scope = TVMenuTaker(page.view);
      if (scope) {
        scope.onMenuPress(@{});
      }
    });
  };
  id<UIViewControllerTransitionCoordinator> passage = stack.transitionCoordinator;
  if (!passage || ![passage animateAlongsideTransition:nil completion:^(id<UIViewControllerTransitionCoordinatorContext> context) {
        giveBack();
      }]) {
    giveBack();
  }
}

@end

@interface TVMenuPressInterceptorManager : RCTViewManager
@end

@implementation TVMenuPressInterceptorManager

RCT_EXPORT_MODULE()

- (UIView *)view
{
  // Comme `RCTViewManager` sur tvOS : toute `View` y est une `RCTTVView`.
  return [[TVMenuPressInterceptor alloc] initWithBridge:self.bridge];
}

RCT_EXPORT_VIEW_PROPERTY(enabled, BOOL)
RCT_EXPORT_VIEW_PROPERTY(onMenuPress, RCTDirectEventBlock)

@end
