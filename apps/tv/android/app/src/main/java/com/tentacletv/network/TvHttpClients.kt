package com.tentacletv.network

import android.content.Context
import com.facebook.react.ReactInstanceEventListener
import com.facebook.react.bridge.ReactContext
import com.facebook.react.modules.network.CookieJarContainer
import com.facebook.react.modules.network.OkHttpClientFactory
import com.facebook.react.modules.network.OkHttpClientProvider
import com.facebook.react.modules.network.ReactCookieJarContainer
import java.io.File
import java.net.CookieManager
import java.net.CookiePolicy
import okhttp3.Cache
import okhttp3.CookieJar
import okhttp3.JavaNetCookieJar
import okhttp3.OkHttpClient

/**
 * Les clients HTTP de l'app, sans WebView. React Native range ses cookies dans
 * le `CookieManager` des WebView : la PREMIÈRE requête (la langue du compte, au
 * démarrage) chargeait tout Chromium, une centaine de millisecondes et une
 * quinzaine de mégaoctets gardés jusqu'à la fin, pour une app qui s'identifie
 * par en-tête et ne tient à aucun cookie.
 *
 * Ici les cookies d'un mandataire (répartiteur, protection) sont gardés et
 * rendus comme avant, en mémoire, le temps de l'app. Une bande-annonce ouvre
 * toujours sa WebView, qui garde les siens.
 */
object TvHttpClients : OkHttpClientFactory, ReactInstanceEventListener {
  private const val HTTP_CACHE_BYTES = 10L * 1024 * 1024

  private var cacheDirectory: File? = null
  private var forImages = false

  /** UN cache HTTP par dossier : deux instances s'y marcheraient dessus. */
  private val httpCache: Cache? by lazy { cacheDirectory?.let { Cache(File(it, "http-cache"), HTTP_CACHE_BYTES) } }

  private val cookies = MemoryCookies()

  /** Avant la première requête : `Application.onCreate`. */
  fun install(context: Context) {
    cacheDirectory = context.cacheDir
    OkHttpClientProvider.setOkHttpClientFactory(this)
  }

  /** Le contexte React est né, le JavaScript démarre : les WebSocket non plus n'éveillent pas les WebView. */
  override fun onReactContextInitialized(context: ReactContext) = QuietSockets.settle(context)

  /** Les clients créés pendant [block] servent les images : Fresco a son propre cache disque. */
  fun <T> forImages(block: () -> T): T {
    forImages = true
    try {
      return block()
    } finally {
      forImages = false
    }
  }

  override fun createNewNetworkModuleClient(): OkHttpClient {
    val builder = OkHttpClientProvider.createClientBuilder().cookieJar(cookies)
    if (!forImages) builder.cache(httpCache)
    return builder.build()
  }

  /** Le bocal que React Native voudrait remplacer par celui des WebView : il garde le sien. */
  private class MemoryCookies(
    private val jar: ReactCookieJarContainer = ReactCookieJarContainer().apply {
      setCookieJar(JavaNetCookieJar(CookieManager(null, CookiePolicy.ACCEPT_ALL)))
    },
  ) : CookieJarContainer, CookieJar by jar {
    override fun setCookieJar(cookieJar: CookieJar) = Unit

    override fun removeCookieJar() = Unit
  }
}
