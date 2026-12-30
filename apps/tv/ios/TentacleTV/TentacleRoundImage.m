//
//  TentacleRoundImage.m
//  TentacleTV (tvOS / Apple TV)
//
//  Une image ARRONDIE sans passe hors écran.
//
//  React Native range l'image dans une vue À L'INTÉRIEUR de la sienne
//  (`RCTImageView` → `UIImageView`), et pose l'arrondi sur celle du dehors :
//  Core Animation doit alors composer le tout à part, puis le découper — une
//  passe par image. Une page de l'app montre quinze affiches et vignettes.
//
//  Le 30/12, sur une Apple TV 4K, le serveur de rendu est tombé avec 39 passes
//  en même temps (26 pour la version qui tenait) : le budget est de vingt.
//
//  Posé sur la vue qui a les pixels, sans enfant, le même arrondi ne coûte
//  rien. L'image dessinée est la même, au point près. La vue du dehors rogne
//  toujours, en rectangle. On laisse React Native faire quand elle porte aussi
//  un fond, un liseré ou des coins inégaux.
//

#import <React/RCTImageView.h>

@implementation RCTImageView (TentacleRoundImage)

- (void)displayLayer:(CALayer *)layer
{
  // `RCTView` : c'est elle qui pose l'arrondi, à chaque changement de style ou de taille.
  [super displayLayer:layer];

  UIView *picture = self.subviews.firstObject;
  if (self.subviews.count != 1 || ![picture isKindOfClass:UIImageView.class]) {
    return;
  }
  const BOOL plain = layer.mask == nil && layer.borderWidth == 0 && layer.contents == nil &&
      (layer.backgroundColor == NULL || CGColorGetAlpha(layer.backgroundColor) == 0);
  const CGFloat radius = self.clipsToBounds && plain ? layer.cornerRadius : 0;

  picture.layer.cornerCurve = layer.cornerCurve;
  picture.layer.cornerRadius = radius;
  if (radius > 0) {
    picture.clipsToBounds = YES;
    layer.cornerRadius = 0;
  }
}

@end
