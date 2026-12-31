//
//  TentacleBootSound.h
//  TentacleTV (tvOS / Apple TV)
//

#import <Foundation/Foundation.h>

/// Le son de l'ouverture (`TentacleBootSound.m`), vu du natif.
@interface TentacleBootSound : NSObject

/// Lance le fichier préparé à cette heure (`CACurrentMediaTime`) ; rien de préparé : silence.
+ (void)playAtHostTime:(CFTimeInterval)time;

@end
