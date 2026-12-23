#import <Foundation/Foundation.h>

NS_ASSUME_NONNULL_BEGIN

/// Un message du moteur (réponse ou évènement), en JSON. Appelé sur le fil du moteur.
typedef void (^TentacleCoreMessage)(NSString *json);

/// Les trois fonctions de la PORTE du moteur Rust, telles que la bibliothèque les expose en C
/// (`core/crates/tentacle-core-native/include/tentacle_core.h`), rendues en blocs.
///
/// Le jumeau de `TentacleCoreBridge.kt`. ⚠️ Pas la porte des autres modules : celle-là est
/// `TentacleCore` (Swift), qui n'abonne le moteur qu'une fois et sait désabonner. L'en-tête C
/// reste dans le `.m` : un pod qui importe `TentacleCoreNative` n'a pas à le trouver.
@interface TentacleCoreBridge : NSObject

/// 0 : démarré (ou déjà là) ; sinon le code de l'échec.
+ (int32_t)start:(NSString *)configJson;

/// `reply` reçoit la réponse, une fois — toujours, même en cas de refus.
+ (void)dispatch:(NSString *)intentJson reply:(TentacleCoreMessage)reply;

/// `listener` reçoit chaque évènement, tant que le processus vit.
+ (void)subscribe:(TentacleCoreMessage)listener;

@end

NS_ASSUME_NONNULL_END
