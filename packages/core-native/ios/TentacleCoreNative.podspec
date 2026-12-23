# Le moteur Rust de Tentacle TV pour iOS et tvOS : la bibliothèque statique
# (`TentacleCore.xcframework`, construite par `core/tools/build-apple.sh`, jamais commitée),
# la porte en Swift que les autres modules natifs appellent (`TentacleCore`), et le module
# Expo qui la relaie au JavaScript. Mode d'emploi : `packages/core-native/README.md`.

core_library = File.join(__dir__, 'TentacleCore.xcframework')
unless File.exist?(File.join(core_library, 'Info.plist'))
  raise Pod::Informative, <<~MESSAGE
    Le moteur Rust n'est pas construit pour iOS : #{core_library} manque.
    Depuis la racine du dépôt :

        sh core/tools/build-apple.sh ios ios-sim

    (`ios` seul suffit à une archive ; `ios-sim` est la tranche du simulateur.) Puis relancer `pod install`.
  MESSAGE
end

Pod::Spec.new do |s|
  s.name           = 'TentacleCoreNative'
  s.version        = '1.0.0'
  s.summary        = 'La porte du moteur Rust de Tentacle TV, pour React Native et pour les modules natifs.'
  s.description    = 'Relaie les trois fonctions du moteur (démarrer, envoyer une intention, écouter) ; ne porte aucune règle.'
  s.author         = 'Tentacle TV'
  s.homepage       = 'https://tentacletv.app'
  s.license        = { :type => 'AGPL-3.0-or-later' }
  s.platforms      = { :ios => '15.1', :tvos => '17.0' }
  s.source         = { git: '' }
  s.static_framework = true

  s.dependency 'ExpoModulesCore'

  s.vendored_frameworks = 'TentacleCore.xcframework'
  # Ce que la bibliothèque Rust attend du système : certificats, réglages réseau.
  s.frameworks = 'Security', 'SystemConfiguration', 'CoreFoundation'

  # Swift/Objective-C compatibility
  s.pod_target_xcconfig = {
    'DEFINES_MODULE' => 'YES',
  }

  # Pas de `**` : l'en-tête C du XCFramework ne doit pas entrer dans le module du pod
  # (un autre pod qui importe `TentacleCoreNative` ne saurait pas le trouver).
  s.source_files = '*.{h,m,swift}'
end
