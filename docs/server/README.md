# Tentacle server — documentation

*Version française : [fr/README.md](fr/README.md).*

> **Step-by-step guide, with screenshots:** <https://tentacletv.app/docs/server/> — every screen of the
> setup wizard has its page there (the wizard's “Need help?” links open it). The pages below are the
> reference for maintainers and advanced setups.

> **Do you need this server?** Not on a phone, a tablet or a computer: there, the Tentacle app connects straight to
> your Jellyfin server. You need it for the web app, for Apple TV and Android TV (direct connection is coming
> soon there), and for what Jellyfin does not do by itself: [without-server.md](without-server.md).

Tentacle is a server you host yourself, next to (or together with) Jellyfin. Two Docker Compose stacks
cover every case; a guided setup wizard does the rest in the browser.

| I want… | Read |
|---|---|
| to use Tentacle **without** this server, or know what it adds | [without-server.md](without-server.md) |
| to install Tentacle (and Jellyfin, if I don't have one yet) | [install.md](install.md) |
| to run Tentacle on a Windows PC without Docker (Microsoft Store app) | [windows.md](windows.md) |
| who may open the setup wizard, and why (threat model) | [setup-security.md](setup-security.md) |
| to reach my server away from home, over HTTPS | [remote-access.md](remote-access.md) |
| to sign a TV, a phone or a computer in with a code (Quick Connect), and how devices find the server | [quick-connect.md](quick-connect.md) |
| hardware transcoding (Intel, AMD, NVIDIA) | [gpu.md](gpu.md) |
| to update, back up, reopen the wizard, or migrate from the old compose file | [operations.md](operations.md) |
| what happens to my MariaDB database in 1.25, and how to remove it afterwards | [sqlite-migration.md](sqlite-migration.md) |
| to check that the image is genuine (signature, SBOM) or harden the container | [image-security.md](image-security.md) |
| to fix something that doesn't work | [troubleshooting.md](troubleshooting.md) |
| to run the remote access test service (maintainers) | [port-check.md](port-check.md) |

## In one minute

```bash
mkdir tentacle && cd tentacle
curl -fsSLo compose.yaml https://raw.githubusercontent.com/Knaox/Tentacle-TV/main/stacks/tentacle-full/compose.yaml
docker compose up -d
docker compose logs tentacle     # the one-time setup code and the link (Portainer: the container's Logs)
```

Portainer, a NAS, another service name? The code is in **the Tentacle container's log**, wherever you read
it; the wizard's code screen shows this container's ID and the commands for each case.

Open `http://<this-machine>:3000`, enter the setup code, and answer the wizard's questions one at a time:
Jellyfin is configured for you, your libraries are created, and you are signed in.

## What the stacks guarantee

- **No database to install, no secret to write.** Since 1.25 Tentacle keeps its data in one SQLite file of
  its data volume (`data/tentacle.db`); an installation that used MariaDB is migrated by itself
  ([sqlite-migration.md](sqlite-migration.md)).
- **No media setting for Tentacle.** Only Jellyfin mounts your media folder; Tentacle reads its folders and
  libraries through Jellyfin's API.
- **Never root, never the Docker socket.** Tentacle runs as `PUID:PGID` (1000:1000 by default) and does not
  mount `/var/run/docker.sock` — it never drives Docker.
- **A one-time setup code.** Until setup is done, nobody on your network can claim the server: the wizard asks
  for a code printed in the server's logs. Once setup is done, the wizard is closed for good (only
  `tentacle setup reset`, run on the machine, reopens it).
- **Podman works too** (rootless included): see [install.md](install.md#podman).
