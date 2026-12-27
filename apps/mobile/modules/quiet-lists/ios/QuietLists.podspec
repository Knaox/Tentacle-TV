# Les listes qui n'ont rien demandé ne parcourent plus leurs vues à chaque image.
Pod::Spec.new do |s|
  s.name           = 'QuietLists'
  s.version        = '1.0.0'
  s.summary        = 'Listes sans parcours inutile'
  s.description    = "Module Expo : une liste de React Native qui n'a pas demandé `removeClippedSubviews` ne parcourt plus toutes ses vues."
  s.author         = 'Tentacle TV'
  s.homepage       = 'https://tentacletv.app'
  s.license        = { :type => 'AGPL-3.0-or-later' }
  s.platforms      = { :ios => '15.1' }
  s.source         = { git: '' }
  s.static_framework = true

  s.dependency 'ExpoModulesCore'

  s.pod_target_xcconfig = {
    'DEFINES_MODULE' => 'YES',
    'SWIFT_COMPILATION_MODE' => 'wholemodule'
  }

  s.source_files = "**/*.swift"
end
