package com.tentacletv.network

import android.util.Log
import android.webkit.CookieManager
import android.webkit.ValueCallback
import android.webkit.WebView
import com.facebook.react.bridge.ReactContext
import com.facebook.react.modules.network.ForwardingCookieHandler
import com.facebook.react.modules.websocket.WebSocketModule

/**
 * La connexion temps réel, sans WebView. React Native demande un cookie aux
 * WebView avant d'ouvrir CHAQUE WebSocket (`WebSocketModule.getCookie`) : le
 * canal du serveur, ouvert dès l'accueil, chargeait tout Chromium et sa dizaine
 * de fils, alors qu'il s'identifie par son premier message. Rien ne s'y règle
 * de l'extérieur : on pose à la place du gestionnaire de cookies un gestionnaire
 * vide, par réflexion, avant que le JavaScript n'ouvre sa connexion.
 *
 * Si React Native change ces noms, la pose échoue, le journal le dit, et la
 * connexion marche comme avant.
 */
internal object QuietSockets {
  fun settle(context: ReactContext) {
    try {
      val module = context.getNativeModule(WebSocketModule::class.java) ?: return
      val handler = WebSocketModule::class.java.getDeclaredField("cookieHandler").apply { isAccessible = true }.get(module)
      ForwardingCookieHandler::class.java.getDeclaredField("cookieManager").apply { isAccessible = true }.set(handler, NoCookies())
    } catch (error: Throwable) {
      Log.w("TentacleNetwork", "la connexion temps réel garde les cookies des WebView : $error")
    }
  }

  /** Aucun cookie, jamais. */
  @Suppress("OVERRIDE_DEPRECATION", "DEPRECATION")
  private class NoCookies : CookieManager() {
    override fun setAcceptCookie(accept: Boolean) = Unit
    override fun acceptCookie(): Boolean = false
    override fun setAcceptThirdPartyCookies(webview: WebView?, accept: Boolean) = Unit
    override fun acceptThirdPartyCookies(webview: WebView?): Boolean = false
    override fun setCookie(url: String?, value: String?) = Unit
    override fun setCookie(url: String?, value: String?, callback: ValueCallback<Boolean>?) = Unit
    override fun getCookie(url: String?): String? = null
    override fun removeSessionCookie() = Unit
    override fun removeSessionCookies(callback: ValueCallback<Boolean>?) = Unit
    override fun removeAllCookie() = Unit
    override fun removeAllCookies(callback: ValueCallback<Boolean>?) = Unit
    override fun hasCookies(): Boolean = false
    override fun removeExpiredCookie() = Unit
    override fun flush() = Unit
  }
}
