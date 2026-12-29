package expo.modules.offlinestorage

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import org.json.JSONObject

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
 * Rend des FAITS (`OfflineNetworkFacts`) : ce que ce réseau vaut se décide au
 * moteur (`network_of`).
 */
internal object DefaultNetworkWatch {
  private var following = false

  private fun manager(context: Context): ConnectivityManager =
    context.getSystemService(Context.CONNECTIVITY_SERVICE) as ConnectivityManager

  /** `online` nul : Android n'a encore rien dit. */
  data class Facts(val online: Boolean?, val wifi: Boolean = false, val wired: Boolean = false, val cellular: Boolean = false) {
    fun json(): JSONObject =
      JSONObject().put("online", online ?: JSONObject.NULL).put("wifi", wifi).put("wired", wired).put("cellular", cellular)
  }

  private fun factsOf(capabilities: NetworkCapabilities?): Facts = if (capabilities == null) Facts(null) else Facts(
    online = true,
    wifi = capabilities.hasTransport(NetworkCapabilities.TRANSPORT_WIFI),
    wired = capabilities.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET),
    cellular = capabilities.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR),
  )

  fun current(context: Context): Facts = try {
    val cm = manager(context)
    val network = cm.activeNetwork
    if (network == null) Facts(false) else factsOf(cm.getNetworkCapabilities(network))
  } catch (e: Exception) {
    Facts(null)
  }

  /** `listener` reçoit les faits du réseau par défaut à chaque changement, tant que l'app vit. */
  fun follow(context: Context, listener: (Facts) -> Unit) {
    if (following) return
    val application = context.applicationContext
    val callback = object : ConnectivityManager.NetworkCallback() {
      override fun onCapabilitiesChanged(network: Network, capabilities: NetworkCapabilities) = listener(factsOf(capabilities))

      // Le réseau par défaut n'est « perdu » que sans remplaçant. Redemander lequel reste rendait parfois « inconnu » :
      // Android n'avait pas fini de l'oublier.
      override fun onLost(network: Network) = listener(Facts(false))
    }
    following = try {
      manager(application).registerDefaultNetworkCallback(callback)
      true
    } catch (e: Exception) {
      false
    }
  }
}
