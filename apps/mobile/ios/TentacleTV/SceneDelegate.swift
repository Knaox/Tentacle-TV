import ExpoScreenOrientation
import UIKit

/// La scène de l'app : sa fenêtre, ses liens et son passage devant ou derrière.
///
/// Dans une app à scènes, iOS ne dit plus rien de tout cela au délégué de l'app, que les modules d'Expo et React
/// Native écoutent toujours : cette classe le lui remet, avec les options de lancement recomposées.
class SceneDelegate: UIResponder, UIWindowSceneDelegate {
  var window: UIWindow?

  private var app: UIApplication { UIApplication.shared }
  private var appDelegate: AppDelegate? { app.delegate as? AppDelegate }

  func scene(
    _ scene: UIScene,
    willConnectTo session: UISceneSession,
    options connectionOptions: UIScene.ConnectionOptions
  ) {
    guard let windowScene = scene as? UIWindowScene, let appDelegate else { return }
    let window = UIWindow(windowScene: windowScene)
    self.window = window
    appDelegate.window = window

    // Le lien d'un démarrage à froid se lit de deux façons côté JavaScript : par expo-linking, prévenu ici avant que
    // rien ne tourne, et par les options de lancement (`Linking.getInitialURL`).
    let wasStarted = appDelegate.isReactNativeStarted
    if !wasStarted { hand(connectionOptions) }
    window.rootViewController = appDelegate.startReactNative(launchOptions: Self.launchOptions(from: connectionOptions))
    window.makeKeyAndVisible()
    ScreenOrientationRegistry.shared.updateCurrentScreenOrientation()
    if wasStarted { hand(connectionOptions) }
  }

  func sceneDidDisconnect(_ scene: UIScene) {
    // La racine survit dans `AppDelegate` : la scène suivante la reprend.
    window?.rootViewController = nil
    if appDelegate?.window === window { appDelegate?.window = nil }
    window = nil
  }

  func scene(_ scene: UIScene, openURLContexts contexts: Set<UIOpenURLContext>) {
    contexts.forEach(open)
  }

  func scene(_ scene: UIScene, continue userActivity: NSUserActivity) {
    resume(userActivity)
  }

  func sceneDidBecomeActive(_ scene: UIScene) { appDelegate?.applicationDidBecomeActive(app) }
  func sceneWillResignActive(_ scene: UIScene) { appDelegate?.applicationWillResignActive(app) }
  func sceneWillEnterForeground(_ scene: UIScene) { appDelegate?.applicationWillEnterForeground(app) }
  func sceneDidEnterBackground(_ scene: UIScene) { appDelegate?.applicationDidEnterBackground(app) }

  private func hand(_ connectionOptions: UIScene.ConnectionOptions) {
    connectionOptions.urlContexts.forEach(open)
    connectionOptions.userActivities.forEach(resume)
  }

  private func open(_ context: UIOpenURLContext) {
    var options: [UIApplication.OpenURLOptionsKey: Any] = [.openInPlace: context.options.openInPlace]
    options[.sourceApplication] = context.options.sourceApplication
    options[.annotation] = context.options.annotation
    _ = appDelegate?.application(app, open: context.url, options: options)
  }

  private func resume(_ activity: NSUserActivity) {
    _ = appDelegate?.application(app, continue: activity, restorationHandler: { _ in })
  }

  private static func launchOptions(from options: UIScene.ConnectionOptions) -> [UIApplication.LaunchOptionsKey: Any]? {
    var launch: [UIApplication.LaunchOptionsKey: Any] = [:]
    if let context = options.urlContexts.first {
      launch[.url] = context.url
      launch[.sourceApplication] = context.options.sourceApplication
    }
    if let activity = options.userActivities.first {
      // La seconde clé n'a pas de constante publique : c'est celle que lit `RCTLinkingManager`.
      launch[.userActivityDictionary] = [
        UIApplication.LaunchOptionsKey.userActivityType.rawValue: activity.activityType,
        "UIApplicationLaunchOptionsUserActivityKey": activity,
      ]
    }
    if let response = options.notificationResponse {
      launch[.remoteNotification] = response.notification.request.content.userInfo
    }
    return launch.isEmpty ? nil : launch
  }
}
