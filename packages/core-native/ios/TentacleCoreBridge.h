#import <Foundation/Foundation.h>

NS_ASSUME_NONNULL_BEGIN

/// Un message du moteur (réponse ou évènement), en JSON. Appelé sur le fil du moteur.
typedef void (^TentacleCoreMessage)(NSString *json);

/// Un écouteur en place dans le moteur (abonné ou service). Il se rend par `close`, ou quand plus
/// personne ne le garde.
@interface TentacleCoreHandle : NSObject

/// Au retour du premier appel, le bloc n'est pas en cours d'appel et ne sera plus appelé. Depuis le
/// bloc lui-même : l'appel en cours est le dernier. Ne pas l'appeler en tenant un verrou que le bloc
/// attend. Les appels suivants sont sans effet.
- (void)close;

- (instancetype)init NS_UNAVAILABLE;

@end

/// Les fonctions de la PORTE du moteur Rust, telles que la bibliothèque les expose en C
/// (`core/crates/tentacle-core-native/include/tentacle_core.h`), rendues en blocs.
///
/// Le jumeau de `TentacleCoreBridge.kt`. ⚠️ Pas la porte des autres modules : celle-là est
/// `TentacleCore` (Swift). L'en-tête C reste dans le `.m` : un pod qui importe `TentacleCoreNative`
/// n'a pas à le trouver.
@interface TentacleCoreBridge : NSObject

/// 0 : démarré (ou déjà là) ; sinon le code de l'échec.
+ (int32_t)start:(NSString *)configJson;

/// `reply` reçoit la réponse, une fois — toujours, même en cas de refus.
+ (void)dispatch:(NSString *)intentJson reply:(TentacleCoreMessage)reply;

/// `listener` reçoit chaque évènement tant que la valeur rendue est gardée.
+ (TentacleCoreHandle *)subscribe:(TentacleCoreMessage)listener;

/// `service` reçoit SEUL les demandes du moteur à la plateforme (`host/request`), et répond à
/// chacune par l'intention `host/response`. Un service à la fois : le nouveau remplace l'ancien.
+ (TentacleCoreHandle *)serveHost:(TentacleCoreMessage)service;

@end

NS_ASSUME_NONNULL_END
