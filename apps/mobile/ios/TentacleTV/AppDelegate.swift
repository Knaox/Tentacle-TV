import Expo
import React
import ReactAppDependencyProvider

/// L'app, sans sa fenêtre : celle-ci vient d'une « scène » d'Apple (`SceneDelegate`), qu'iOS 27 exige de toute app
/// construite avec son SDK. React Native ne démarre qu'une fois, à la première scène ou au premier réveil sans écran.
@UIApplicationMain
public class AppDelegate: ExpoAppDelegate {
  /// Posée par `SceneDelegate` : Reanimated (clavier) et expo-screen-orientation la lisent encore ici.
  var window: UIWindow?

  var reactNativeDelegate: ExpoReactNativeFactoryDelegate?
  var reactNativeFactory: RCTReactNativeFactory?
  private var rootController: UIViewController?

  public override func application(
    _ application: UIApplication,
    didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil
  ) -> Bool {
    let delegate = ReactNativeDelegate()
    let factory = ExpoReactNativeFactory(delegate: delegate)
    delegate.dependencyProvider = RCTAppDependencyProvider()

    reactNativeDelegate = delegate
    reactNativeFactory = factory
    bindReactNativeFactory(factory)

    return super.application(application, didFinishLaunchingWithOptions: launchOptions)
  }

  var isReactNativeStarted: Bool { rootController != nil }

  /// La racine de l'app, créée au premier appel puis gardée : une scène qu'iOS a libérée puis rouverte la retrouve.
  @discardableResult
  func startReactNative(launchOptions: [UIApplication.LaunchOptionsKey: Any]?) -> UIViewController? {
    if let rootController { return rootController }
    guard let delegate = reactNativeDelegate, let factory = reactNativeFactory else { return nil }
    let view = factory.rootViewFactory.view(withModuleName: "main", initialProperties: nil, launchOptions: launchOptions)
    let controller = delegate.createRootViewController()
    delegate.setRootView(view, toRootViewController: controller)
    rootController = controller
    return controller
  }

  // MARK: - Réveils sans écran
  // Aucune scène ne s'y connecte, et le JavaScript y relance les transferts (`offlinePushWake.ts`).

  public override func application(
    _ application: UIApplication,
    handleEventsForBackgroundURLSession identifier: String,
    completionHandler: @escaping () -> Void
  ) {
    startReactNative(launchOptions: nil)
    super.application(application, handleEventsForBackgroundURLSession: identifier, completionHandler: completionHandler)
  }

  public override func application(
    _ application: UIApplication,
    didReceiveRemoteNotification userInfo: [AnyHashable: Any],
    fetchCompletionHandler completionHandler: @escaping (UIBackgroundFetchResult) -> Void
  ) {
    startReactNative(launchOptions: nil)
    super.application(application, didReceiveRemoteNotification: userInfo, fetchCompletionHandler: completionHandler)
  }

  // MARK: - Liens, remis par `SceneDelegate`

  // Linking API
  public override func application(
    _ app: UIApplication,
    open url: URL,
    options: [UIApplication.OpenURLOptionsKey: Any] = [:]
  ) -> Bool {
    return super.application(app, open: url, options: options) || RCTLinkingManager.application(app, open: url, options: options)
  }

  // Universal Links
  public override func application(
    _ application: UIApplication,
    continue userActivity: NSUserActivity,
    restorationHandler: @escaping ([UIUserActivityRestoring]?) -> Void
  ) -> Bool {
    let result = RCTLinkingManager.application(application, continue: userActivity, restorationHandler: restorationHandler)
    return super.application(application, continue: userActivity, restorationHandler: restorationHandler) || result
  }
}

class ReactNativeDelegate: ExpoReactNativeFactoryDelegate {
  // Extension point for config-plugins

  override func sourceURL(for bridge: RCTBridge) -> URL? {
    // needed to return the correct URL for expo-dev-client.
    bridge.bundleURL ?? bundleURL()
  }

  override func bundleURL() -> URL? {
#if DEBUG
    return RCTBundleURLProvider.sharedSettings().jsBundleURL(forBundleRoot: ".expo/.virtual-metro-entry")
#else
    return Bundle.main.url(forResource: "main", withExtension: "jsbundle")
#endif
  }
}
