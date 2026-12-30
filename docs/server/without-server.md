# With or without a Tentacle server

*Version française : [fr/without-server.md](fr/without-server.md).*

**On a phone, a tablet or a computer, the Tentacle app works with your Jellyfin server alone.** The Tentacle server is
optional there. It is needed for the web app and, for now, for the TV apps.

| Your device | Straight to Jellyfin | With a Tentacle server |
|---|---|---|
| iPhone, iPad, Android (app 1.50 or later) | Yes | Yes |
| macOS, Windows, Linux (app 1.52 or later) | Yes | Yes |
| Apple TV, Android TV | Not yet, coming soon | Yes, required today |
| Web browser | No: the Tentacle server is what serves the web app | Yes |

## Connect straight to Jellyfin

You need a Jellyfin server in version 10.10 or later, and a Jellyfin account.

1. Install the app and open it. The first screen asks for the **address of your Jellyfin or Tentacle server**.
2. Enter the address of your **Jellyfin** server, port included: `192.168.1.20:8096` at home, or its public address,
   such as `https://jellyfin.example.com`. A server found on your network is listed below the field: pick it.
3. Sign in with your Jellyfin name and password, or choose **Sign in with Quick Connect** and approve the code from a
   Jellyfin session that is already open. Quick Connect must be enabled in Jellyfin (Dashboard › General).

There is nothing to install on the Jellyfin side: no plugin, no API key. The app uses your own account, with the rights
Jellyfin gives it.

**Away from home**, your Jellyfin server must be reachable from the Internet, over HTTPS preferably. Without a Tentacle
server, nothing relays it.

## What each mode does

What a mode cannot do does not appear: no button, no error.

| | Straight to Jellyfin | With a Tentacle server |
|---|---|---|
| Libraries, search, playback, resume, watched, favourites, personal ratings | Yes | Yes |
| Direct play, Dolby Vision, HDR10, Atmos | Yes | Yes |
| "For you" recommendations | Yes, from your library | Yes, plus trending and titles outside your library |
| Trailers, and previews on hover | Yes | Yes |
| Skip intro and credits | Yes, when Jellyfin knows the segments | Yes; the server installs and sets up the plugins that find them |
| Offline copies | Yes, the original file | Yes, plus a lighter version prepared by the server |
| Watch Together | Synchronised playback and invitations, through Jellyfin's SyncPlay | Plus chat, reactions and affinity |
| Family profiles and PINs | Yes, kept in Jellyfin | Yes, with PINs checked by the server and remote invitations |
| Octave, the music mode | On computers | On computers, phones, tablets and the web, plus playlist import and sharing |
| Web app | No | Yes |
| Apple TV, Android TV | Soon | Yes |
| Account invitations, push notifications, statistics, support tickets | No | Yes |
| Plugins | No | Yes |
| Administration in the app (rights, live sessions, remote access) | No: use Jellyfin's dashboard | Yes |

The list is read from the engine shared by the apps: [`core/FEATURES.md`](../../core/FEATURES.md) says, for each
function, who provides it.

## The PIN, without a server

Without a Tentacle server, a profile's PIN is a curtain, not a safe: it protects a profile on a shared device, not
against someone who administers the Jellyfin server. With a Tentacle server, the server itself checks the PIN and
counts the attempts.

## Move to a Tentacle server later

[Install the server](install.md) next to your Jellyfin (the `tentacle-only` stack), then change server in the app
and enter **its** address. Your films, your progress and your favourites stay in Jellyfin: you find them as they
were. A family created without a server is not copied: you create it again on the server, and the first one comes back
if you return to a direct connection.
