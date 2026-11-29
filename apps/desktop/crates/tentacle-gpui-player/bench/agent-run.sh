#!/bin/sh
# Lance un binaire de banc comme PAQUET AGENT (LSUIElement) : ni Dock, ni activation — il ne passe
# jamais devant. usage : agent-run.sh <binaire> [arguments…] (l'environnement est transmis).
# Garde-fou : le binaire est tué après BENCH_TIMEOUT secondes (60 par défaut), par son PID.
set -eu
bin="$1"; shift
name="$(basename "$bin")"
app="$HOME/.cache/tentacle-coeur/lecteur/apps/$name.app"
rm -rf "$app"; mkdir -p "$app/Contents/MacOS"
cp -c "$bin" "$app/Contents/MacOS/$name"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>$name</string>
<key>CFBundleIdentifier</key><string>app.tentacletv.banc.$name</string>
<key>CFBundleName</key><string>$name</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSUIElement</key><true/>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
"$app/Contents/MacOS/$name" "$@" &
pid=$!
( sleep "${BENCH_TIMEOUT:-60}"; kill "$pid" 2>/dev/null ) &
guard=$!
code=0; wait "$pid" || code=$?
kill "$guard" 2>/dev/null || true
exit "$code"
