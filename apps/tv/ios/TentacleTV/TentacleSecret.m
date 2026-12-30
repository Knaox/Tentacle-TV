//
//  TentacleSecret.m
//  TentacleTV (tvOS / Apple TV)
//
//  Le SECRET d'une connexion rapide (tv-core `session/quickConnect`) : 32 octets
//  du générateur du système, et l'empreinte SHA-256 du texte — la seule des deux
//  qui part à la demande. Le JavaScript de Hermes n'a ni l'un ni l'autre :
//  `Math.random` ne fait pas un secret.
//
//  `draw` rend { secret, verifier }, tous deux en base64url sans remplissage, ou
//  rien si le système refuse — la TV garde alors son code de jumelage. Rien n'est
//  gardé ni journalisé.
//

#import <React/RCTBridgeModule.h>
#import <CommonCrypto/CommonDigest.h>
#import <Security/Security.h>

static NSString *Base64Url(NSData *data)
{
  NSString *text = [data base64EncodedStringWithOptions:0];
  text = [text stringByReplacingOccurrencesOfString:@"+" withString:@"-"];
  text = [text stringByReplacingOccurrencesOfString:@"/" withString:@"_"];
  return [text stringByReplacingOccurrencesOfString:@"=" withString:@""];
}

@interface TentacleSecret : NSObject <RCTBridgeModule>
@end

@implementation TentacleSecret

RCT_EXPORT_MODULE();

+ (BOOL)requiresMainQueueSetup
{
  return NO;
}

RCT_EXPORT_BLOCKING_SYNCHRONOUS_METHOD(draw)
{
  NSMutableData *bytes = [NSMutableData dataWithLength:32];
  if (SecRandomCopyBytes(kSecRandomDefault, bytes.length, bytes.mutableBytes) != errSecSuccess) {
    return nil;
  }
  NSString *secret = Base64Url(bytes);
  NSData *text = [secret dataUsingEncoding:NSUTF8StringEncoding];
  NSMutableData *digest = [NSMutableData dataWithLength:CC_SHA256_DIGEST_LENGTH];
  CC_SHA256(text.bytes, (CC_LONG)text.length, digest.mutableBytes);
  return @{ @"secret": secret, @"verifier": Base64Url(digest) };
}

@end
