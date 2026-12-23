#import "TentacleCoreBridge.h"

#import "tentacle_core.h"

// Le message ne vaut que pendant l'appel : on le recopie ici.
static NSString *TentacleCoreText(const char *message, size_t length)
{
  return [[NSString alloc] initWithBytes:message length:length encoding:NSUTF8StringEncoding];
}

// `context` est le bloc de la réponse, retenu jusqu'ici et rendu une seule fois.
static void TentacleCoreOnReply(void *context, const char *message, size_t length)
{
  TentacleCoreMessage reply = (__bridge_transfer TentacleCoreMessage)context;
  @autoreleasepool {
    reply(TentacleCoreText(message, length) ?: @"{\"status\":\"refused\",\"code\":\"unreadable_reply\"}");
  }
}

// `context` est le bloc de l'écoute, retenu pour la vie du processus.
static void TentacleCoreOnEvent(void *context, const char *message, size_t length)
{
  TentacleCoreMessage listener = (__bridge TentacleCoreMessage)context;
  @autoreleasepool {
    NSString *json = TentacleCoreText(message, length);
    if (json != nil) {
      listener(json);
    }
  }
}

@implementation TentacleCoreBridge

+ (int32_t)start:(NSString *)configJson
{
  return tentacle_core_start(configJson.UTF8String);
}

+ (void)dispatch:(NSString *)intentJson reply:(TentacleCoreMessage)reply
{
  tentacle_core_dispatch(intentJson.UTF8String, TentacleCoreOnReply, (__bridge_retained void *)[reply copy]);
}

+ (void)subscribe:(TentacleCoreMessage)listener
{
  tentacle_core_subscribe(TentacleCoreOnEvent, (__bridge_retained void *)[listener copy]);
}

@end
