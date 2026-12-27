package expo.modules.offlinestorage

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities

/**
 * Le réseau PAR DÉFAUT du téléphone, suivi à chaque changement — la règle
 * « Wi-Fi seulement » en dépend.
 *
 * expo-network ne relit le type qu'à l'apparition ou à la disparition d'UN
 * réseau quelconque (`registerNetworkCallback` sans `onCapabilitiesChanged`).
 * Téléphone en données mobiles, le Wi-Fi arrive : l'évènement part AVANT que
 * le Wi-Fi devienne le réseau par défaut, le type relu vaut encore
 * « cellulaire », et plus rien ne le corrige — « Wi-Fi seulement » bloquait en
 * plein Wi-Fi (recette Android du 21/10, D3). Ici, le rappel du réseau par
 * défaut (`registerDefaultNetworkCallback`) dit chaque bascule ET chaque
 * changement de capacités, une fois le réseau en place.
 *
 * Rend les valeurs du moteur (`OfflineNetworkType`) : `wifi` (Wi-Fi, Ethernet),
 * `cellular` (données mobiles facturées), `other` (autre réseau, ou cellulaire
 * NON facturé), `none`, `unknown`.
 */
internal object DefaultNetworkWatch {
  private var following = false

  private fun manager(context: Context): ConnectivityManager =
    context.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager

  fun kindOf(capabilities: NetworkCapabilities?): String = when {
    capabilities == null -> "unknown"
    capabilities.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) ||
      capabilities.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET) -> "wifi"
    capabilities.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR) ->
      if (capabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED)) "other" else "cellular"
    else -> "other"
  }

  fun current(context: Context): String = try {
    val cm = manager(context)
    val network = cm.activeNetwork
    if (network == null) "none" else kindOf(cm.getNetworkCapabilities(network))
  } catch (e: Exception) {
    "unknown"
  }

  /** `listener` reçoit la nature du réseau par défaut à chaque changement, tant que l'app vit. */
  fun follow(context: Context, listener: (String) -> Unit) {
    if (following) return
    val application = context.applicationContext
    val callback = object : ConnectivityManager.NetworkCallback() {
      override fun onCapabilitiesChanged(network: Network, capabilities: NetworkCapabilities) = listener(kindOf(capabilities))

      // Le réseau par défaut n'est « perdu » que sans remplaçant. Redemander lequel reste rendait parfois « inconnu » :
      // Android n'avait pas fini de l'oublier.
      override fun onLost(network: Network) = listener("none")
    }
    following = try {
      manager(application).registerDefaultNetworkCallback(callback)
      true
    } catch (e: Exception) {
      false
    }
  }
}
