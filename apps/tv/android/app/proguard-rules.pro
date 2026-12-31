# R8 sur Android TV : le code Java et Kotlin que rien n'appelle quitte l'app
# (20,7 Mo de dex sans lui). Les mêmes règles que le mobile, qui livre ainsi les
# mêmes bibliothèques ; le reste vient des bibliothèques elles-mêmes.
#
# Aucun renommage : les noms pèsent peu, et un nom qu'un appel JNI, un manifeste
# ou une réflexion attend ne peut pas disparaître. Les piles restent lisibles.
-dontobfuscate

# Le code natif maison, gardé entier.
-keep class com.tentacletv.** { *; }

# libmpv-android : son code natif rappelle les observateurs par leur nom (JNI) ;
# la règle de l'AAR ne garde que MPVLib, pas ses interfaces imbriquées.
-keep class dev.jdtech.mpv.** { *; }
-keep interface dev.jdtech.mpv.** { *; }

# Décodeur audio FFmpeg (Media3), chargé par réflexion par DefaultRenderersFactory.
-keep class androidx.media3.decoder.ffmpeg.** { *; }

# react-native-reanimated : sa règle de consommateur garde com.swmansion.reanimated,
# pas le paquet com.swmansion.worklets, qui appelle le contexte React par réflexion.
-keep class com.swmansion.worklets.** { *; }

# Champs et méthodes lus PAR LEUR NOM (réflexion) dans d'autres bibliothèques :
# reanimated lit le gestionnaire de vues, le contexte React et react-native-screens.
-keepclassmembers class com.facebook.react.uimanager.ReactStylesDiffMap { *** backingMap; }
-keepclassmembers class com.facebook.react.ReactActivity { *** mDelegate; }
-keepclassmembers class com.facebook.react.ReactActivityDelegate { *** mReactDelegate; }
-keepclassmembers class com.facebook.react.ReactNativeHost { *** mReactInstanceManager; }
-keepclassmembers class com.facebook.react.uimanager.NativeViewHierarchyManager { *** mLayoutAnimator; *** mPendingDeletionsForTag; }
-keepclassmembers class com.facebook.react.uimanager.UIManagerModule { *** mUIImplementation; }
-keepclassmembers class * extends com.facebook.react.bridge.ReactContext { *** getJSCallInvokerHolder(); *** getCatalystInstance(); }
-keep class com.swmansion.rnscreens.** { *; }

# La connexion temps réel sans WebView (`network/QuietSockets`) pose son gestionnaire de cookies par le nom du champ.
-keepclassmembers class com.facebook.react.modules.websocket.WebSocketModule { *** cookieHandler; }
-keepclassmembers class com.facebook.react.modules.network.ForwardingCookieHandler { *** cookieManager; }

# Le relevé des images du mode de mesure (`perf/ImageAudit`) lit l'adresse et le
# bitmap d'une image par leur nom.
-keepclassmembers class com.facebook.react.views.image.ReactImageView { *** getImageSource*(); }
-keepclassmembers class com.facebook.drawee.drawable.RoundedBitmapDrawable { *** mBitmap; }

-keepattributes SourceFile,LineNumberTable
