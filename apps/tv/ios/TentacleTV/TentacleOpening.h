//
//  TentacleOpening.h
//  TentacleTV (tvOS / Apple TV)
//

#import <UIKit/UIKit.h>

/// L'ouverture de l'app, posée par-dessus tout dès que la fenêtre existe (`TentacleOpening.m`).
@interface TentacleOpeningView : UIView

/// À appeler une fois par processus, la fenêtre à l'écran. Ne fait rien quand l'ouverture ne se joue pas.
+ (void)playInWindow:(UIWindow *)window;

@end
