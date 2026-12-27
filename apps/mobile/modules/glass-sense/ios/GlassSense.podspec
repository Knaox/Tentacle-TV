Pod::Spec.new do |s|
  s.name           = 'GlassSense'
  s.version        = '1.0.0'
  s.summary        = 'Le verre clair qui s\'épaissit quand quelque chose de sombre passe dessous.'
  s.author         = 'Tentacle TV'
  s.homepage       = 'https://tentacletv.app'
  s.license        = { :type => 'AGPL-3.0-or-later' }
  s.platforms      = { :ios => '15.1' }
  s.source         = { :git => '' }
  s.static_framework = true
  s.dependency 'ExpoModulesCore'
  s.pod_target_xcconfig = { 'DEFINES_MODULE' => 'YES' }
  s.source_files   = '**/*.swift'
end
