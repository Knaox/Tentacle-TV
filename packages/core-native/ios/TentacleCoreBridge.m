#import "TentacleCoreBridge.h"

#import <stdatomic.h>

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

// `context` est le bloc de l'écoute, retenu par sa poignée (`TentacleCoreHandle`).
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

@interface TentacleCoreHandle ()
- (instancetype)initWithBlock:(TentacleCoreMessage)block;
/// Ce que le moteur rend au rappel : le bloc, retenu une fois.
@property(nonatomic, readonly) void *context;
@end

@implementation TentacleCoreHandle {
  _Atomic(void *) _context;
}

- (instancetype)initWithBlock:(TentacleCoreMessage)block
{
  if ((self = [super init])) {
    atomic_init(&_context, (__bridge_retained void *)[block copy]);
  }
  return self;
}

- (void *)context
{
  return atomic_load(&_context);
}

- (void)close
{
  void *context = atomic_exchange(&_context, NULL);
  if (context == NULL) {
    return;
  }
  // Une barrière : au retour, plus aucun appel ne touche le bloc, qui peut partir.
  tentacle_core_unsubscribe(TentacleCoreOnEvent, context);
  CFRelease(context);
}

- (void)dealloc
{
  [self close];
}

@end

@implementation TentacleCoreBridge

+ (int32_t)start:(NSString *)configJson
{
  return tentacle_core_start(configJson.UTF8String);
}

+ (void)dispatch:(NSString *)intentJson reply:(TentacleCoreMessage)reply
{
  tentacle_core_dispatch(intentJson.UTF8String, TentacleCoreOnReply, (__bridge_retained void *)[reply copy]);
}

+ (TentacleCoreHandle *)subscribe:(TentacleCoreMessage)listener
{
  TentacleCoreHandle *handle = [[TentacleCoreHandle alloc] initWithBlock:listener];
  tentacle_core_subscribe(TentacleCoreOnEvent, handle.context);
  return handle;
}

+ (TentacleCoreHandle *)serveHost:(TentacleCoreMessage)service
{
  TentacleCoreHandle *handle = [[TentacleCoreHandle alloc] initWithBlock:service];
  tentacle_core_serve_host(TentacleCoreOnEvent, handle.context);
  return handle;
}

@end
