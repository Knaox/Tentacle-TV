# Les petites boucles sans fin (barres « en cours », point d'un transfert), animées par Core Animation : hors du processus.
Pod::Spec.new do |s|
  s.name           = 'CalmLoops'
  s.version        = '1.0.0'
  s.summary        = 'Boucles discrètes animées par le système'
  s.description    = "Module Expo : trois barres et un point, animés par Core Animation, sans réveiller l'app."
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
