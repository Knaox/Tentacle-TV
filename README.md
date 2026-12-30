<p align="center">
  <img src="brand/logo-color.svg" alt="Tentacle TV" width="128" />
</p>

<h1 align="center">Tentacle TV</h1>

<p align="center">
  <strong>A premium, modern media client for Jellyfin, on every screen you own</strong>
</p>

<p align="center">
  <a href="https://ko-fi.com/knaox_"><img src="https://img.shields.io/badge/Ko--fi-support-FF5E5B?logo=ko-fi&logoColor=white" alt="Support on Ko-fi" /></a>
  <a href="https://discord.gg/FRse3yMhnc"><img src="https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white" alt="Discord" /></a>
  <a href="#quick-start-docker"><img src="https://img.shields.io/badge/Docker-ready-2496ED?logo=docker&logoColor=white" alt="Docker" /></a>
  <a href="https://github.com/Knaox/Tentacle-TV/releases"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FKnaox%2FTentacle-TV%2Fmain%2Fversions.json&query=%24.desktop&label=desktop&color=8b5cf6" alt="Desktop version" /></a>
  <a href="#quick-start-docker"><img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2FKnaox%2FTentacle-TV%2Fmain%2Fversions.json&query=%24.server&label=server&color=d946ef" alt="Server version" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0--or--later-blue" alt="License" /></a>
  <img src="https://img.shields.io/badge/node-%3E%3D22.13-339933?logo=node.js&logoColor=white" alt="Node" />
  <img src="https://img.shields.io/badge/TypeScript-strict-3178C6?logo=typescript&logoColor=white" alt="TypeScript" />
</p>

<p align="center">
  Browse and stream your Jellyfin library through a dark, glassy interface — on the web, the desktop, your phone
  and your TV. Self-hosted, free, no ads, no tracking.
</p>

> [!IMPORTANT]
> **Tentacle TV is not affiliated with, endorsed by, or sponsored by the Jellyfin
> project.** It is an independent third-party client that connects to a Jellyfin server
> you run yourself. Official Jellyfin project: <https://jellyfin.org>.
>
> **Tentacle TV n'est ni affilié au projet Jellyfin, ni approuvé ou soutenu par lui.**
> C'est un client tiers indépendant qui se connecte à un serveur Jellyfin que vous
> hébergez vous-même.

<p align="center">
  <img src="docs/screenshot-home.png" alt="Tentacle TV on a computer, an Apple TV and a phone — Tentacle TV sur ordinateur, Apple TV et téléphone" width="800" />
  <br />
  <sub>Screenshots: open movies by the Blender Foundation, CC BY — <a href="docs/screenshots/CREDITS.md">credits</a> · Captures : films libres de la Blender Foundation, CC BY — <a href="docs/screenshots/CREDITS.md">crédits</a></sub>
</p>

---

## Why Tentacle TV

Jellyfin is a great server. Tentacle TV is a **different family of clients** for it, plus an optional
companion server that adds what a household actually asks for:

- **One design on every screen.** Web, Windows, macOS, Linux, iPhone, iPad, Android, Apple TV and Android TV
  share the same card model, the same actions and the same TV navigation rules.
- **Playback that respects the source.** Direct play first; a native mpv player on desktop (Dolby Vision, HDR10,
  Atmos passthrough), ExoPlayer on Android TV, AVPlayer on Apple TV. Each player *declares* what its engine
  decodes and the server decides what has to be transcoded — no hard-coded "H.264 + AAC" fallback.
- **What Jellyfin clients usually don't do.** Family profiles with PINs, Watch Together, offline copies on phone
  and desktop, personal recommendations, trailer previews, a guided setup and a tested remote access.
- **With or without our server.** On phones, tablets and computers, the app connects straight to Jellyfin; the
  Tentacle server adds the web and TV apps, and more ([what each mode does](#do-you-need-the-tentacle-server)).
- **Yours.** Self-hosted, free and open source (AGPL), no account on our side, nothing behind a paywall.

---

## Do you need the Tentacle server?

**On a phone, a tablet or a computer: no.** The app connects straight to your Jellyfin server. The Tentacle server is
a companion you add when you want the web and TV apps, or what Jellyfin does not do by itself.

| Your device | Straight to Jellyfin, no Tentacle server | With a Tentacle server |
|---|---|---|
| **iPhone, iPad, Android** (app 1.50 or later) | ✅ Yes | ✅ Yes |
| **macOS, Windows, Linux** (app 1.52 or later) | ✅ Yes | ✅ Yes |
| **Apple TV, Android TV** | ⏳ Not yet, coming soon | ✅ Yes, required today |
| **Web browser** | ❌ No: the Tentacle server is what serves it | ✅ Yes |

**To connect without a Tentacle server:** open the app, enter the address of your Jellyfin server (for example
`192.168.1.20:8096`), then sign in with your Jellyfin account or with Jellyfin's Quick Connect. Jellyfin 10.10 or
later. The same field takes either address: the app recognises what answers.

| | Straight to Jellyfin | With a Tentacle server |
|---|---|---|
| Libraries, playback, resume, favourites, ratings, search | ✅ | ✅ |
| Direct play, Dolby Vision, HDR10, Atmos | ✅ | ✅ |
| "For you", trailers, skip intro and credits | ✅ | ✅ and more (trending, titles outside your library) |
| Offline copies | ✅ the original file | ✅ plus a lighter version prepared by the server |
| Family profiles with PINs | ✅ kept in Jellyfin | ✅ PINs checked by the server |
| Watch Together | ✅ synchronised playback, through SyncPlay | ✅ plus chat, reactions and affinity |
| Octave, the music mode | ✅ on computers | ✅ on computers, phones and the web, plus playlist import and sharing |
| Web app, Apple TV and Android TV | ❌ | ✅ |
| Invitations, notifications, statistics, support tickets, plugins, administration | ❌ | ✅ |

You can start without the server and add it later: change server in the app and enter its address. Details:
[docs/server/without-server.md](docs/server/without-server.md).

<details>
<summary>🇫🇷 Faut-il le serveur Tentacle ? (français)</summary>

**Sur téléphone, tablette ou ordinateur : non.** L'app se connecte directement à votre serveur Jellyfin. Le serveur
Tentacle s'ajoute quand vous voulez l'app web et les apps TV, ou ce que Jellyfin ne fait pas seul.

| Votre appareil | Directement à Jellyfin, sans serveur Tentacle | Avec un serveur Tentacle |
|---|---|---|
| **iPhone, iPad, Android** (app 1.50 ou plus récente) | ✅ Oui | ✅ Oui |
| **macOS, Windows, Linux** (app 1.52 ou plus récente) | ✅ Oui | ✅ Oui |
| **Apple TV, Android TV** | ⏳ Pas encore, bientôt | ✅ Oui, nécessaire aujourd'hui |
| **Navigateur web** | ❌ Non : c'est le serveur Tentacle qui le sert | ✅ Oui |

**Pour se connecter sans serveur Tentacle :** ouvrez l'app, saisissez l'adresse de votre serveur Jellyfin (par exemple
`192.168.1.20:8096`), puis connectez-vous avec votre compte Jellyfin ou par le Quick Connect de Jellyfin. Jellyfin
10.10 ou plus récent. Le même champ prend les deux adresses : l'app reconnaît ce qui répond.

Ce que chaque mode permet, en détail : [docs/server/fr/without-server.md](docs/server/fr/without-server.md).

</details>

---

## Install the Tentacle server (Docker)

> Only on a phone, a tablet or a computer? You can skip this: [the app connects straight to
> Jellyfin](#do-you-need-the-tentacle-server).

**One file, one command: Tentacle and Jellyfin, ready together.** A setup wizard then configures everything
from your browser.

You only need Docker (or Podman). Pick one of two ready-to-copy stacks — **nothing to edit, no password to
write, no database to install**: Tentacle keeps its data in a file (SQLite) of its volume.

| Stack | Contains | For |
|---|---|---|
| [`stacks/tentacle-full`](stacks/tentacle-full/compose.yaml) (recommended) | Tentacle, **Jellyfin** | starting from scratch |
| [`stacks/tentacle-only`](stacks/tentacle-only/compose.yaml) | Tentacle | a Jellyfin that already runs elsewhere |

```bash
mkdir tentacle && cd tentacle
curl -fsSLo compose.yaml https://raw.githubusercontent.com/Knaox/Tentacle-TV/main/stacks/tentacle-full/compose.yaml
docker compose up -d
docker compose logs tentacle     # the one-time setup code and the link (Portainer: the container's Logs)
```

Portainer, a NAS, another service name? The code is in **the Tentacle container's log**, wherever you read
it; the wizard's code screen shows this container's ID and the commands for each case. From the same local
network, the first browser to open the wizard doesn't even need the code.

Open `http://<your-server>:3000` and answer the wizard's questions one at a time: Jellyfin is configured for
you, your libraries are created, remote access is guided and tested from the outside. No stack ships a reverse
proxy: for HTTPS from the Internet, Tentacle goes behind **yours** (Nginx Proxy Manager, Caddy, Traefik…), and
the admin page writes what to put in it.

**Step-by-step guide, with screenshots, in English and French: <https://tentacletv.app/docs/server/>** —
every screen of the wizard, adding content, remote access (port forwarding, your reverse proxy, CGNAT),
troubleshooting and FAQ. Reference pages for maintainers: [docs/server](docs/server/README.md)
([français](docs/server/fr/README.md)).

> **No Docker, on Windows?** **Tentacle Server** is the same server packaged as a Microsoft Store app: it lives
> in the notification area, starts with your session and updates through the Store —
> [docs/server/windows.md](docs/server/windows.md).

> **Updating from before 1.25** (a stack or a `docker-compose.yml` with a MariaDB or MySQL)? Keep your file as it
> is and update the image: Tentacle migrates its database to SQLite by itself, then the dashboard says how to
> remove MariaDB — [sqlite-migration](docs/server/sqlite-migration.md).

### Update

The admin overview (`/admin`) shows the running version, the latest published release and, when a newer one is
out, the command to copy. With Docker Compose, run it in the folder of your `compose.yaml`:

```bash
docker compose pull && docker compose up -d
```

If you pin a version (`TENTACLE_VERSION=v1.23.0`, or `ghcr.io/knaox/tentacle-tv:v1.23.0`), change it to the new
one first — `pull` would fetch nothing new otherwise. Tentacle never talks to Docker itself (no socket mounted);
the overview notices the restarted server on its own.

---

## Platforms

| Platform | Status | Get it | Without a Tentacle server | Technology |
|----------|--------|--------|--------|------------|
| **Web** | ![Available](https://img.shields.io/badge/Available-22c55e?style=flat-square) | Served by your Tentacle server | No | React 19 + Vite 6 + Tailwind CSS |
| **macOS** | ![Available](https://img.shields.io/badge/Available-22c55e?style=flat-square) | <a href="https://apps.apple.com/app/id6760205634"><img src="https://img.shields.io/badge/App_Store-000000?style=flat-square&logo=apple&logoColor=white" alt="App Store" /></a> | Yes | Native app (Rust) + mpv player |
| **Windows** | ![Available](https://img.shields.io/badge/Available-22c55e?style=flat-square) | <a href="https://apps.microsoft.com/detail/9NKHL0T84245"><img src="https://img.shields.io/badge/Microsoft_Store-0078D4?style=flat-square&logo=microsoftstore&logoColor=white" alt="Microsoft Store" /></a> | Yes | Native app (Rust) + mpv player |
| **Linux** | ![Available](https://img.shields.io/badge/Available-22c55e?style=flat-square) | <a href="https://github.com/Knaox/Tentacle-TV/releases"><img src="https://img.shields.io/badge/deb%20%C2%B7%20rpm%20%C2%B7%20pacman%20%C2%B7%20AppImage-FCC624?style=flat-square&logo=linux&logoColor=black" alt="Linux" /></a> | Yes | Native app (Rust) + mpv player |
| **iOS / iPadOS** | ![Available](https://img.shields.io/badge/Available-22c55e?style=flat-square) | <a href="https://apps.apple.com/app/id6760205634"><img src="https://img.shields.io/badge/App_Store-000000?style=flat-square&logo=apple&logoColor=white" alt="App Store" /></a> | Yes | React Native + Expo |
| **Android** | ![Available](https://img.shields.io/badge/Available-22c55e?style=flat-square) | <a href="https://play.google.com/store/apps/details?id=com.tentacletv.mobile"><img src="https://img.shields.io/badge/Google_Play-414141?style=flat-square&logo=googleplay&logoColor=white" alt="Google Play" /></a> | Yes | React Native + Expo |
| **Apple TV** | ![Available](https://img.shields.io/badge/Available-22c55e?style=flat-square) | <a href="https://apps.apple.com/app/id6760205634"><img src="https://img.shields.io/badge/App_Store-000000?style=flat-square&logo=apple&logoColor=white" alt="App Store" /></a> | Soon | React Native (tvOS) + AVPlayer |
| **Android TV** | ![Available](https://img.shields.io/badge/Available-22c55e?style=flat-square) | <a href="https://play.google.com/store/apps/details?id=com.tentacletv.mobile"><img src="https://img.shields.io/badge/Google_Play-414141?style=flat-square&logo=googleplay&logoColor=white" alt="Google Play" /></a> | Soon | React Native + ExoPlayer/Media3 |
| **Tentacle Server (Windows)** | ![Available](https://img.shields.io/badge/Available-22c55e?style=flat-square) | Microsoft Store — [guide](docs/server/windows.md) | — | The Docker image's server, without Docker |
| **LG webOS** | ![Discontinued](https://img.shields.io/badge/Discontinued-6b7280?style=flat-square) | — | — | No longer developed: no new versions, no fixes |

<details>
<summary>🇫🇷 Plateformes (français)</summary>

| Plateforme | Statut | Où la trouver | Sans serveur Tentacle | Technologie |
|------------|--------|---------------|--------|-------------|
| **Web** | ![Disponible](https://img.shields.io/badge/Disponible-22c55e?style=flat-square) | Servie par votre serveur Tentacle | Non | React 19 + Vite 6 + Tailwind CSS |
| **macOS** | ![Disponible](https://img.shields.io/badge/Disponible-22c55e?style=flat-square) | <a href="https://apps.apple.com/app/id6760205634"><img src="https://img.shields.io/badge/App_Store-000000?style=flat-square&logo=apple&logoColor=white" alt="App Store" /></a> | Oui | App native (Rust) + lecteur mpv |
| **Windows** | ![Disponible](https://img.shields.io/badge/Disponible-22c55e?style=flat-square) | <a href="https://apps.microsoft.com/detail/9NKHL0T84245"><img src="https://img.shields.io/badge/Microsoft_Store-0078D4?style=flat-square&logo=microsoftstore&logoColor=white" alt="Microsoft Store" /></a> | Oui | App native (Rust) + lecteur mpv |
| **Linux** | ![Disponible](https://img.shields.io/badge/Disponible-22c55e?style=flat-square) | <a href="https://github.com/Knaox/Tentacle-TV/releases"><img src="https://img.shields.io/badge/deb%20%C2%B7%20rpm%20%C2%B7%20pacman%20%C2%B7%20AppImage-FCC624?style=flat-square&logo=linux&logoColor=black" alt="Linux" /></a> | Oui | App native (Rust) + lecteur mpv |
| **iOS / iPadOS** | ![Disponible](https://img.shields.io/badge/Disponible-22c55e?style=flat-square) | <a href="https://apps.apple.com/app/id6760205634"><img src="https://img.shields.io/badge/App_Store-000000?style=flat-square&logo=apple&logoColor=white" alt="App Store" /></a> | Oui | React Native + Expo |
| **Android** | ![Disponible](https://img.shields.io/badge/Disponible-22c55e?style=flat-square) | <a href="https://play.google.com/store/apps/details?id=com.tentacletv.mobile"><img src="https://img.shields.io/badge/Google_Play-414141?style=flat-square&logo=googleplay&logoColor=white" alt="Google Play" /></a> | Oui | React Native + Expo |
| **Apple TV** | ![Disponible](https://img.shields.io/badge/Disponible-22c55e?style=flat-square) | <a href="https://apps.apple.com/app/id6760205634"><img src="https://img.shields.io/badge/App_Store-000000?style=flat-square&logo=apple&logoColor=white" alt="App Store" /></a> | Bientôt | React Native (tvOS) + AVPlayer |
| **Android TV** | ![Disponible](https://img.shields.io/badge/Disponible-22c55e?style=flat-square) | <a href="https://play.google.com/store/apps/details?id=com.tentacletv.mobile"><img src="https://img.shields.io/badge/Google_Play-414141?style=flat-square&logo=googleplay&logoColor=white" alt="Google Play" /></a> | Bientôt | React Native + ExoPlayer/Media3 |
| **Tentacle Server (Windows)** | ![Disponible](https://img.shields.io/badge/Disponible-22c55e?style=flat-square) | Microsoft Store — [guide](docs/server/fr/windows.md) | — | Le serveur de l'image Docker, sans Docker |
| **LG webOS** | ![Abandonné](https://img.shields.io/badge/Abandonn%C3%A9-6b7280?style=flat-square) | — | — | N'est plus développé : ni nouvelle version, ni correctif |

</details>

---

## Features

### Playback
- **Direct play first**, with automatic transcoding only for what the device's engine cannot decode
- Desktop: native **mpv** (Dolby Vision, HDR10, Atmos/TrueHD passthrough), **real HDR on Linux Wayland**, picture-in-picture
- Apple TV: AVPlayer; Android TV: ExoPlayer/Media3 with HDR/DV and surround bitstream
- Skip intros, recaps and credits — Tentacle installs and configures the segment plugins in Jellyfin for you
- Resume anywhere, per-library audio and subtitle preferences, trickplay thumbnails

### Watching together and as a family
- **Watch Together**: synchronised playback across devices, chat, "everyone ready" before a skip
- **Family**: one owner, members and guest profiles, each with an optional PIN checked by the server; a
  "Who's watching?" screen on TV, desktop and web
- **Offline**: keep titles on your phone or computer, including a lighter version prepared by the server, and
  finish the transfer with the app closed

### Discovery
- **"For you"**: personal recommendations built from what you watch, like and rate (needs a free TMDB key)
- Trailer previews on focus or hover, on desktop, web, Apple TV and Android TV
- Ratings, favourites, My list and "watched" — the same card and the same actions on every platform
- New titles appear live on the home screen, without refreshing
- Requests for missing movies and seasons through the optional **Vigie** plugin (Jellyseerr / Overseerr)

### Interface
- Dark glassmorphism theme with purple → pink accents, and **Liquid Glass** on macOS 26
- TV navigation designed for the remote: Siri Remote, Android TV remotes
- 36 hand-drawn avatar characters (no AI-generated images)
- English and French throughout

### Administration
- A guided setup wizard (no database to set up) and a dashboard that says what is broken, then what to improve
- Remote access: the admin writes your reverse-proxy config and tests the ports **from the outside**
- Invitations, support tickets, TV pairing by code, real-time notifications
- A plugin system with a marketplace and SHA-256 verification

---

## Remote Access and Reverse Proxy

The stacks ship no reverse proxy: Tentacle goes behind yours. **Administration › Remote access** writes what to
put in it — a Caddyfile block, an Nginx / Nginx Proxy Manager block or a Traefik routes file — then guides the
router ports and tests them from the outside.

- General guide: [docs/server/remote-access.md](docs/server/remote-access.md)
- Nginx Proxy Manager in detail (WebSockets, same-domain Jellyfin for direct streaming, CORS):
  [docs/server/reverse-proxy-npm.md](docs/server/reverse-proxy-npm.md)

---

## Desktop App

Since **1.50.0** the desktop app is a **native Rust app** (`apps/desktop/`), built on [GPUI](https://github.com/zed-industries/zed)
(the UI framework of the Zed editor) over the shared Rust engine (`core/`) — no web view: every screen is native, and
**libmpv** plays the video (Direct Play, Dolby Vision, HDR, Atmos), composited under the interface in the same window.
macOS (Apple Silicon, with the real Liquid Glass of macOS 26) is the reference; the Windows build has not yet run on a
real machine, and video on Linux is still to come. Details: [`docs/BUREAU.md`](docs/BUREAU.md).

To run it from a checkout (Rust via [rustup](https://rustup.rs); the version is pinned by `rust-toolchain.toml`):

```bash
pnpm dev:desktop             # build, then open the app (options: pnpm dev:desktop -- --fresh | --debug | --sans-verre)
pnpm desktop:deps            # macOS, once: the development libmpv (our mpv fork, LGPL)
pnpm build:desktop           # the release package for this system, outside the repository
```

### Linux

The packages below (deb, rpm, pacman, AppImage) are those of the latest published release (Electron, 1.49.x); the
Linux packages of the Rust app will follow once it plays video on Linux.

**One command, any distribution** — detects the format, installs the right package and adds the menu entry
(`--uninstall` removes both):

```bash
curl -fsSL https://raw.githubusercontent.com/Knaox/Tentacle-TV/main/scripts/install-linux.sh | sh
```

Or by hand:

```bash
sudo apt install ./tentacle-tv_*_amd64.deb        # Debian / Ubuntu / Mint / Pop!_OS
sudo dnf install ./tentacle-tv_*.x86_64.rpm       # Fedora / openSUSE / RHEL
sudo pacman -U ./tentacle-tv_*.pkg.tar.zst        # Arch / Manjaro / EndeavourOS
chmod +x tentacle-tv_*.AppImage && ./tentacle-tv_*.AppImage   # any distribution
```

The AppImage needs FUSE (`fuse2` on Arch, `libfuse2t64` on Ubuntu); the install script says so if it is missing.

#### HDR, Wayland and X11

**X.Org will never support HDR**: HDR on Linux goes through the Wayland `wp-color-management-v1` protocol. The Linux
video path of the Rust app (a sub-surface under the interface on Wayland, libmpv's render API on X11) is the next step
of its player; the playback chain is ready (`apps/desktop/packaging/linux/deps.sh`).

### First Launch

1. Enter the URL of your Tentacle server (e.g. `http://192.168.1.100:3000` or `https://tentacle.example.com`)
2. Sign in with your Jellyfin credentials
3. Start watching

---

## Android TV App

The Android TV app uses **ExoPlayer (Media3)** for all video playback, with hardware decoding. Player
architecture inspired by [VoidTV for Jellyfin](https://github.com/hritwikjohri/VoidTV-for-jellyfin).

The app reads what **this device** can decode and declares it to the server: what the device can play is played
directly, the rest is converted by the server — and the player says so.

| Codec | Direct play | Notes |
|-------|-------------|-------|
| **H.264 / AVC** | Hardware (MediaCodec) | All Android TV devices |
| **HEVC / H.265** | Hardware (MediaCodec) | Shield, Chromecast, Fire TV, etc. |
| **VP9** | Hardware (MediaCodec) | Wide device support |
| **AV1** | Hardware, where the device has a decoder | Otherwise converted by the server |
| **Dolby Vision P8** | Hardware (MediaCodec) | Native DV decoder on supported devices |
| **Dolby Vision P7** | `DvCompatRenderer` | P7 → P8.1 rewrite for device compatibility |

Audio passthrough over HDMI uses the device's real `AudioCapabilities`:

| Format | Passthrough | Notes |
|--------|-------------|-------|
| AC3 / EAC3 | Yes | Wide device support |
| EAC3 JOC (Dolby Atmos) | Yes | If the device/AVR reports `ENCODING_E_AC3_JOC` |
| TrueHD (Dolby Atmos) | Yes | NVIDIA Shield only |
| DTS / DTS-HD MA | Yes | Shield and select devices |
| Fallback | PCM decode | Automatic when passthrough is unavailable |

---

## Environment Variables

None is required with the stacks: the data is a file of the data volume (`data/tentacle.db`), Jellyfin comes
from the wizard. Full list in [docs/server/install.md](docs/server/install.md#settings-env).

| Variable | Description | Default |
|----------|-------------|---------|
| `DATABASE_URL`, or `DB_HOST` · `DB_PORT` · `DB_NAME` · `DB_USER` · `DB_PASSWORD` / `DB_PASSWORD_FILE` | An installation from before 1.25 only: its MariaDB, read ONCE by the migration to SQLite, then removed ([sqlite-migration](docs/server/sqlite-migration.md)) | — |
| `PORT` | Server listening port | `3000` |
| `HOST` | Server bind address | `0.0.0.0` |
| `PUID` / `PGID` | Account the server runs as (the image starts as root only to fix the data folder's ownership) | `1000` |
| `RATE_LIMIT` | Max requests per minute per IP | `1000` |
| `TRUSTED_PROXIES` | Extra proxies (IPs/CIDRs) whose `X-Forwarded-For` is trusted — neighbours (local and Docker networks) always are | — |
| `REMOTE_CHECK_URL` | Remote access test service; `off` disables the test | `https://check.tentacletv.app` |
| `TENTACLE_PUBLIC_URL` | Fallback public link (the one set in the administration wins) | — |
| `TENTACLE_WEB_UI` | `off` turns the web interface off (apps, TV client and invitation links keep working) | on |
| `CORS_ORIGIN` | Allowed CORS origin (dev only) | — |
| `TENTACLE_IMAGE` | The image you deploy (e.g. `ghcr.io/knaox/tentacle-tv:v1.23.0`): the admin overview then gives the exact update command for a pinned tag | — |
| `TENTACLE_INSTALL_RUNTIME` | `docker`, `podman` or `none`: forces container detection where its marker file is missing (Kubernetes, LXC…) | auto |
| `TENTACLE_SERVER_UPDATE_REPO` | `off` turns off the update check (GitHub, at most every six hours) | Knaox/Tentacle-TV |

> The Jellyfin URL and API key are configured through the setup wizard and stored in the database — never in
> environment variables, and never sent to a client.

---

## Development Setup

### Prerequisites

- [Node.js](https://nodejs.org/) >= 22.13 (the backend uses `node:sqlite` without a flag)
- [pnpm](https://pnpm.io/) >= 9

No database server: the backend keeps its data in `apps/backend/data/tentacle.db` (SQLite), created and kept up
to date by the server itself on start.

### Get running

```bash
git clone https://github.com/Knaox/Tentacle-TV.git
cd Tentacle-TV
pnpm install                                   # also enables the pre-push hook

cp apps/backend/.env.example apps/backend/.env # nothing is required for a local run
pnpm --filter @tentacle-tv/backend db:generate      # Prisma client (never `prisma db push`)
pnpm --filter @tentacle-tv/backend build:shared-deps # needed by plugin pages

pnpm dev:backend    # API server → http://localhost:3001
pnpm dev:web        # Web client → http://localhost:5173 (proxies /api to :3001)
```

### Other commands

```bash
pnpm dev:desktop    # Desktop app (Rust, GPUI): build, then open
pnpm check:desktop  # Rust checks: fmt, clippy, tests (engine and desktop)
pnpm dev:mobile     # Expo app (iOS, Android)
pnpm dev:tv         # Apple TV / Android TV app
pnpm dev:webos      # LG webOS client (discontinued)

pnpm lint           # ESLint across all packages
pnpm typecheck      # TypeScript --noEmit across all packages
pnpm test           # Unit tests (Vitest)

pnpm docker:rebuild # Build the image from this repository (:local) and start the stack on it
pnpm docker:logs    # Tail its logs
```

Database changes are versioned SQL migrations: after editing `prisma/schema.prisma`, run
`pnpm db:migration <name>` from `apps/backend/`.

### Quality gates

A `pre-push` hook runs typecheck and tests on the packages a push touches (and those that depend on them). The
same check runs on GitHub (`quality.yml`), and **no release workflow builds a commit that hasn't passed it**.
Releases are never triggered by a push: each platform has its own workflow, run on demand, with three levels
— build only, test tracks (TestFlight, Play internal, pre-release), and store.

---

## Project Structure

```
apps/
  web/               React 19 + Vite 6 + Tailwind (web client)
  mobile/            Expo 52 + React Native (iPhone, iPad, Android)
  tv/                React Native for Apple TV (tvOS) and Android TV
  tv-webos/          LG webOS shell (IPK), discontinued: kept for reference, no longer developed
  backend/           Fastify 5 + Prisma 6 + SQLite (the Tentacle server)
  server-windows/    Tentacle Server packaged for the Microsoft Store
  port-check/        External service that tests remote access from the Internet
  server-e2e/        End-to-end benches against real stacks (never run by `pnpm test`)
  desktop/           The desktop app in Rust on GPUI — all of it: its cargo workspace (crates tentacle-gpui-*),
                     tentacle-client (typed façade of the engine), tentacle-updater (desktop updates), packaging,
                     benches and tools

packages/
  shared/            Types, i18n, contracts and pure rules shared by every client
  api-client/        Jellyfin + Tentacle API client, TanStack Query hooks
  tv-core/           TV navigation: remote intents, focus and player behaviours (pure, platform-agnostic)
  ui/, theme/        Shared React components and design tokens
  offline-core/      Offline engine shared by mobile and desktop
  plugins-api/       Plugin system interfaces
  brand-intro-native/ The start-up animation on TV and mobile

core/                The Rust engine shared by every platform (tentacle-core) — today the desktop, tomorrow web,
                     mobile and TV; the root cargo workspace (Cargo.toml, Cargo.lock), next to packages/

stacks/              The two Docker Compose stacks
brand/               The logo and every icon, generated from one source
relay/               Cloudflare Worker for TV pairing
docs/                Design notes, measurements and the server guide
changelogs/          Release notes per platform (the stores' “What's new”)
updates/             The versions each store serves (cumulative release notes)
store-assets/        Store logos and posters
compat/              What Tentacle knows of each Jellyfin version (tested, never guessed)
bench/               Benches outside the apps (Octave: a disposable Jellyfin with a sample music library)
design-system/       The visual language shared by every platform (MASTER.md)
eslint/              The repository's own lint rules (TV navigation)
patches/             pnpm patches of third-party packages
deploy/              Bare-metal server setup (Debian 12: nginx, systemd), the alternative to the Docker stacks
.github/, .githooks/ CI workflows and their scripts, the commit and push hooks
```

At the root, `rust-toolchain.toml`, `rustfmt.toml` and `.cargo/config.toml` serve BOTH cargo workspaces (the engine
at the root, the desktop in `apps/desktop/`); `versions.json` is the single source of every platform's version.

### Architecture Overview

```
┌──────────────────────────┐        ┌──────────────────┐        ┌───────────┐
│ Clients                  │  /api  │ Tentacle server  │        │  SQLite   │
│ web · desktop · mobile   │───────▶│ (Fastify 5)      │───────▶│ (Prisma)  │
│ Apple TV · Android TV    │        │ auth, family,    │        └───────────┘
│                          │        │ reco, plugins,   │
└────────────┬─────────────┘        │ Jellyfin proxy   │        ┌───────────┐
             │                      └────────┬─────────┘        │           │
             │   direct streaming (optional) │  admin API key   │ Jellyfin  │
             └───────────────────────────────┴─────────────────▶│           │
                                                                └───────────┘
```

- **Tentacle server** (`/api/*`): authentication, family and profiles, invitations, recommendations, Watch
  Together, pairing, plugins — and a proxy to Jellyfin, so the admin API key never leaves the server.
- **Without a Tentacle server**: the mobile and desktop apps talk to Jellyfin alone, with the user's own token; what
  only the server can do has no button. Which function comes from where: [`core/FEATURES.md`](core/FEATURES.md).
- **Jellyfin**, with a Tentacle server: browsing and streaming go through that proxy, or straight to Jellyfin when
  direct streaming is configured. Native apps fall back to the proxy on their own; the web client does too when CORS
  is not set up.
- **Server capabilities**: the server declares what it can do (`GET /api/config` → `capabilities`), and every
  client hides what its server doesn't support — an up-to-date app works with an older server, without errors.

---

## A Note on the Codebase

Tentacle TV is written by a French developer, and **the code comments, design notes in `docs/` and commit
messages are in French.** Everything else is in English: file names, identifiers, types, APIs, the user
interface strings for English users, and this README.

This is a deliberate choice rather than an oversight — the notes record *why* things are done the way they are
(often with measurements), and writing them in my own language keeps them precise. If you want to read a
part of the code, a translation tool handles the comments well; and **issues and pull requests are welcome in
English or French**.

---

## Plugin Development

Tentacle TV supports plugins that add pages to the clients and routes to the server.

- **Install**: Admin › Plugins › Marketplace › **Install**, then configure it in its settings tab — it appears in
  the navigation.
- **Add a source**: Admin › Plugins › Sources › **Add source**, with the URL of a `registry.json`.

A plugin implements the `TentaclePlugin` interface from `@tentacle-tv/plugins-api`:

```typescript
interface TentaclePlugin {
  id: string;
  name: string;
  version: string;
  description: string;
  routes: PluginRoute[];
  navItems: PluginNavItem[];
  adminRoutes?: PluginRoute[];
  adminNavItems?: PluginNavItem[];
  isConfigured(): boolean;
  initialize?(): void;
  destroy?(): void;
}
```

See the [plugin registry documentation](docs/plugin-registry-README.md) for the registry format and archive
structure.

---

## Tech Stack

| Layer | Technology |
|-------|------------|
| Web | React 19, Vite 6, Tailwind CSS 3, Framer Motion 11 |
| Desktop | Rust on GPUI (Zed's UI framework), libmpv, the shared Rust engine (macOS, Windows, Linux) |
| Mobile | React Native 0.76, Expo 52, NativeWind 4 |
| TV | React Native (react-native-tvos), AVPlayer (tvOS), ExoPlayer/Media3 (Android TV) |
| Backend | Fastify 5, Prisma 6, SQLite |
| Data | TanStack Query v5, Zod |
| Language | TypeScript 5.7, strict mode |
| i18n | i18next + react-i18next (English & French) |
| CI/CD | GitHub Actions: quality gate on every push, releases run on demand per platform |

---

## Support the project

<p align="center">
  <a href="https://ko-fi.com/knaox_"><img src="https://ko-fi.com/img/githubbutton_sm.svg" alt="Support Tentacle TV on Ko-fi" height="36" /></a>
</p>

Tentacle TV is free, open source and ad-free — no subscription, no tracking, nothing behind a paywall. If it has earned a place on your screens, a coffee on **[Ko-fi](https://ko-fi.com/knaox_)** helps cover the app store fees, the test devices and the services the apps rely on. One-off or monthly, always optional: every app stays free either way.

Tentacle TV est libre, gratuit et sans publicité — pas d'abonnement, pas de pistage, rien derrière un mur payant. S'il a trouvé sa place sur vos écrans, un café sur **[Ko-fi](https://ko-fi.com/knaox_)** aide à couvrir les frais des boutiques, les appareils de test et les services dont les applications ont besoin. Ponctuel ou mensuel, toujours facultatif : les applications restent gratuites dans tous les cas.

## Community

Join the **[Tentacle TV Discord](https://discord.gg/FRse3yMhnc)** to get help, share ideas and hear about new releases first. English and French are both welcome.

Rejoignez le **[Discord de Tentacle TV](https://discord.gg/FRse3yMhnc)** pour obtenir de l'aide, proposer des idées et suivre les nouveautés — annonces et salon de discussion en français.

Bugs and feature requests go to [GitHub issues](https://github.com/Knaox/Tentacle-TV/issues).

## Contributing

Contributions are welcome! Open an [issue](https://github.com/Knaox/Tentacle-TV/issues) or a pull request — in
English or French. Before a pull request, `pnpm lint`, `pnpm typecheck` and `pnpm test` should pass (the
pre-push hook checks the last two for you).

By submitting a contribution, you agree that it is licensed under the same terms as Tentacle TV: the GNU AGPL v3.0 or later, together with the additional permission and terms of [`LICENSE-EXCEPTIONS`](LICENSE-EXCEPTIONS).

## License

Copyright (C) 2026 Damien Rouge ("Knaox").

Tentacle TV is free software, licensed under the **[GNU Affero General Public License v3.0 or later](LICENSE)** (`AGPL-3.0-or-later`), with an additional permission for distribution through application stores and an additional term on trademarks — see [`LICENSE-EXCEPTIONS`](LICENSE-EXCEPTIONS).

In short: you may use, study, modify and share Tentacle TV. If you distribute a modified version, **or let people use it over a network** (for example as a hosted service), you must publish its complete source code under the same license.

- **Earlier versions stay MIT.** Every version released before 7 October 2026 (up to `desktop-v1.26.0`, `mobile-v1.10.2`, `tv-v1.10.0`, `server-v1.23.0`, `webos-v1.0.0`) was published under the MIT License, and those copies remain available under it.
- **Third-party components** keep their own licenses: see [`docs/LICENCES.md`](docs/LICENCES.md) and each app's `THIRD-PARTY-LICENSES.md`.
- **Name and logo**: "Tentacle TV" and its logos are not covered by the AGPL — see the [trademark policy](TRADEMARK.md).
