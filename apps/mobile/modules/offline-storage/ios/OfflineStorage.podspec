Pod::Spec.new do |s|
  s.name           = 'OfflineStorage'
  s.version        = '1.0.0'
  s.summary        = 'Les transferts des titres gardés hors ligne de Tentacle TV'
  s.description    = 'Mène les transferts que le moteur demande, et tient leur dossier hors de la sauvegarde.'
  s.author         = 'Tentacle TV'
  s.homepage       = 'https://tentacletv.app'
  s.license        = { :type => 'AGPL-3.0-or-later' }
  s.platforms      = { :ios => '15.1', :tvos => '15.1' }
  s.source         = { git: '' }
  s.static_framework = true

  s.dependency 'ExpoModulesCore'
  # La porte du moteur : le pilote des transferts l'écoute sans le JavaScript.
  s.dependency 'TentacleCoreNative'
  # La Live Activity des transferts : ActivityKit n'existe qu'à partir d'iOS
  # 16.1 — lié FAIBLEMENT, l'application démarre toujours sur iOS 15.
  s.ios.weak_frameworks = 'ActivityKit'

  # Swift/Objective-C compatibility
  s.pod_target_xcconfig = {
    'DEFINES_MODULE' => 'YES',
  }

  s.source_files = "**/*.{h,m,mm,swift,hpp,cpp}"
end
