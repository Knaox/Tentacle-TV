# Quick Connect: signing a device in with a code

From the server release that ships this page on, any device — a TV, a phone, a computer — can be connected to a
Tentacle server without typing a password: the new device **shows a code** (and a QR code), a device that is already
signed in **approves it**. It is Jellyfin's Quick Connect gesture, under its name, for a Tentacle server.

- A **TV** gets what pairing always gave it: a device session, limited to watching.
- A **phone or a computer** gets a full **account session**, the same as after a password.

Nothing changes for the TVs already paired, nor for the apps already installed: the previous pairing codes and
routes are untouched.

## How a device finds the server

1. **On your network, by itself.** The server answers a discovery question on **UDP port 7360**. Behind Docker's
   bridge network — both official stacks — a *broadcast* question reaches the container but its answer does not come
   back (measured on Docker 29.2); a question sent *directly* to the machine does. The apps therefore do both, and
   the stacks publish the port:

   ```yaml
   ports:
     - "${TENTACLE_DISCOVERY_PORT:-7360}:7360/udp"
   ```

   A stack copied before this release does not have that line: add it (and keep 7360 — the apps ask on that port),
   or the device falls back to the two ways below. `TENTACLE_DISCOVERY: "off"` in the service's `environment`
   turns the answer off. The server only answers private addresses, and never says an address of its own: only the port it is
   published on — the device joins it at the address the answer came from, then checks it is really this server.
2. **From elsewhere, through the relay.** A device that finds no server shows a longer code (8 characters). When
   you approve it, your server gives the relay **its address, and nothing else**; the device then connects to your
   server directly and collects its session there. No token and no account name go through the relay. From outside
   your home, this needs a reachable address: see [remote-access.md](remote-access.md).
3. **By typing the address**, always available.

## Approving a code

Settings › **Quick Connect**, on a device signed in with **your own account**: type the code (or point your phone's
camera at the QR code). A confirmation says which device it is, whether the request comes from your network or from
elsewhere, and what the device will get. Then **Connect** — or **It's not me**.

Only a personal session can approve: a paired TV, a profile session and "view as" are refused by the server. You
always approve for your own account.

**Never approve a code you do not have in front of you.** Someone who asks you to "type this code for me" is asking
for your account.

## What the server guarantees

- **The code only points at the request.** Collecting the session takes a secret drawn by the device itself; the
  server only ever holds its hash, in memory, for five minutes. A session is handed over once.
- **An account session is a real Jellyfin token minted for that device**, through Jellyfin's own Quick Connect,
  approved with the token of the person who approves — never the administration key, and never a copy of another
  device's token. It can be revoked on its own.
- **With the QR code, the session is sealed** for a key the device drew and showed on its screen: neither the relay
  nor a machine placed in between can read it.
- **Sessions opened by a code are listed** under Quick Connect (yours; all of them for an administrator), each with
  a *Disconnect* button, and the account is notified whenever one is opened.
- Logs carry one `[quick-connect]` line per step — never a code, a secret, a token or an address.

## Settings

Administration (a personal administrator session): Quick Connect itself, account sessions by code (TVs only when
off), and the relay — all on by default. Account sessions by code also need **Quick Connect to be enabled in
Jellyfin** (Dashboard › General); when it is off there, phones and computers sign in with a password, and TVs keep
working as before.

| Rate limit | |
|---|---|
| Requests | 10 per hour and 5 pending per address, 200 pending in all |
| Approvals | 10 per minute and 30 per hour, per account |
