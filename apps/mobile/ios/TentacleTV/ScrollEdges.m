#import <UIKit/UIKit.h>
#import <objc/runtime.h>

/// iOS 27 pose de lui-même un voile derrière l'heure, au bord de toute liste qui passe dessous : en clair, une bande
/// pâle sur l'image sombre d'une scène. Le kit dessine déjà ses voiles, à la couleur de l'image puis de la page
/// (`kit/shell/HeaderVeil.tsx`) : ceux du système s'éteignent, pour toutes les listes de React Native.
/// Posé d'ici et non dans `patches/` : React Native arrive précompilé, un correctif de ses sources ne compterait pas.
@interface TentacleScrollEdges : NSObject
@end

@implementation TentacleScrollEdges

+ (void)load
{
  if (@available(iOS 26.0, *)) {
    Class list = NSClassFromString(@"RCTEnhancedScrollView");
    SEL shown = @selector(didMoveToWindow);
    if (!list) {
      return;
    }
    // La méthode de la classe, ou celle dont elle hérite.
    void (*original)(id, SEL) = (void (*)(id, SEL))class_getMethodImplementation(list, shown);
    IMP quiet = imp_implementationWithBlock(^(UIScrollView *view) {
      original(view, shown);
      view.topEdgeEffect.hidden = YES;
      view.bottomEdgeEffect.hidden = YES;
    });
    class_replaceMethod(list, shown, quiet, "v@:");
  }
}

@end
