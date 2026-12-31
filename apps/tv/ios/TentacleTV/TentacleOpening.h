//
//  TentacleOpening.h
//  TentacleTV (tvOS / Apple TV)
//

#import <UIKit/UIKit.h>

/// L'ouverture de l'app, posée par-dessus tout dès que la fenêtre existe (`TentacleOpening.m`).
/// Fil principal seulement, sauf `current` et `elapsed`.
@interface TentacleOpeningView : UIView

/// Celle qui se joue ; nulle une fois partie.
@property (class, nonatomic, readonly) TentacleOpeningView *current;
/// Depuis combien de secondes elle se joue.
@property (nonatomic, readonly) CFTimeInterval elapsed;

/// À appeler une fois par processus, la fenêtre à l'écran. Ne fait rien quand l'ouverture ne se joue pas.
+ (void)playInWindow:(UIWindow *)window;

/// Le fond et l'encre de l'ouverture du prochain lancement.
+ (void)keepGround:(UIColor *)ground ink:(UIColor *)ink;
/// Ceux de celle-ci, dès que le thème est lu.
- (void)wearGround:(UIColor *)ground ink:(UIColor *)ink;

/// Partir, au plus tôt une fois tout posé. `soundLead` : du début du fichier au « ta » ; négatif, en silence.
/// `images` : ce qu'on attend au plus les images encore vides de la page.
- (void)leaveDuring:(CFTimeInterval)duration soundLead:(CFTimeInterval)soundLead images:(CFTimeInterval)images done:(dispatch_block_t)done;

@end
