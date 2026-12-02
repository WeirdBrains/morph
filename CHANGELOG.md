# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

- **Use a Ymir pool that has an identity of its own.** Settings > Agents > Link to Ymir has an **Open share link** field: paste the `weirdnet-pool://share/…` link a pool's owner gets from `ymirctl pool share <your identity>` and Morph reaches that pool as a guest, with the profile's own identity (models and chat only; **Remove share** forgets it). The card also shows the profile's Identity to give the owner, with a Copy for the command. See [docs/ymir-pool.md](docs/ymir-pool.md).

- **Check connection for a Ymir pool.** With Run on set to Ymir pool, Settings > Agents has a **Check connection** button that asks the pool again and shows checking, connected (nodes and chat models) or why not, without freezing the window.

## [0.3.0-preview.6] - 2026-12-01

A small follow-up to [0.3.0-preview.5](https://github.com/WeirdBrains/morph/releases/tag/v0.3.0-preview.5) from [Weird Brains](https://weirdbrains.com): Morph opens the profile you used last, and error pages keep their title. It is a pre-release: the stable download stays on [0.2.3](https://github.com/WeirdBrains/morph/releases/tag/v0.2.3).

- **Morph opens the profile you used last.** A launch opens the profile you switched to or worked in last, in front of any other profile's windows that come back with it. A profile with a password still asks for it first, on its lock screen, and brings its tabs back once unlocked; before, such a profile could be left out at launch when another profile had windows to restore. If the profile was deleted, Morph opens the Default profile as before.

- **Error pages keep their title.** Morph's own error pages (an unknown `morph://` page, an app link that couldn't be reached) no longer take the title of the page beneath them; Back gives the tab that page's title again.

## [0.3.0-preview.5] - 2026-11-29

A follow-up to [0.3.0-preview.4](https://github.com/WeirdBrains/morph/releases/tag/v0.3.0-preview.4) from [Weird Brains](https://weirdbrains.com) with right-click menus, clipboard and new-tab fixes, and current Weirdnet crates. It is a pre-release: the stable download stays on [0.2.3](https://github.com/WeirdBrains/morph/releases/tag/v0.2.3).

- **Menus for selected text and images.** Right-clicking selected text or an image on a page offers Copy, Open image in new tab, Download image and Copy image address, plus the link entries for a linked image. Where WebKit draws its own menu, its Open Image in New Window opens a tab instead. ([#4](https://github.com/WeirdBrains/morph/issues/4))

- **Address bar menu.** The address bar has a right-click menu with Select all, Copy and Paste, and keeps its text while the menu is open. ([#3](https://github.com/WeirdBrains/morph/issues/3))

- **Links open in tabs.** `target="_blank"` links and `window.open` calls that ask for no particular size or bars now open a new tab instead of a popup window; sign-in popups that ask for a size stay popups. ([#2](https://github.com/WeirdBrains/morph/issues/2))

- **Page clipboard writes work.** A page's Copy buttons (JavaScript clipboard writes) now reach the system clipboard. ([#1](https://github.com/WeirdBrains/morph/issues/1))

- **macOS is Apple Silicon only.** The Mac download is now `morph-…-aarch64-apple-darwin` (.dmg, .zip) for Apple Silicon Macs; Intel Macs are no longer supported.

- Updated to [weirdnet-net 0.8.3](https://crates.io/crates/weirdnet-net/0.8.3), [weirdnet-sync 0.8.5](https://crates.io/crates/weirdnet-sync/0.8.5), [weirdnet-agent 0.5.11](https://crates.io/crates/weirdnet-agent/0.5.11), [weirdnet-mcp 0.6.2](https://crates.io/crates/weirdnet-mcp/0.6.2), [weirdnet-model 0.5.5](https://crates.io/crates/weirdnet-model/0.5.5) and [weirdnet-storage 0.1.2](https://crates.io/crates/weirdnet-storage/0.1.2).

## [0.3.0-preview.4] - 2026-11-27

A small follow-up to [0.3.0-preview.3](https://github.com/WeirdBrains/morph/releases/tag/v0.3.0-preview.3) from [Weird Brains](https://weirdbrains.com), with two layout fixes and a way to link Morph to a [Ymir](https://github.com/WeirdBrains/ymir) pool. It is a pre-release: the stable download stays on [0.2.3](https://github.com/WeirdBrains/morph/releases/tag/v0.2.3).

- **Link to Ymir.** Settings > Agents has a new Link to Ymir card under Run on. It shows the profile's Identity and this device's peer id, each with a Copy button, lists the Ymir nodes already linked to the profile and, with Run on set to Ymir pool, whether the pool answers. Paste a Ymir node's `weirdnet-ymir://link/…` code (from `ymirctl pool link`) and Link Ymir node opens the usual device link with the code filled in. A profile without an identity gets Open Identity instead, and Identity > Link from another device now has **Copy for Ymir**, which copies the `ymirctl pool add …` command to run on a Ymir node.

- **Agents bar collapse button at the bottom.** The Agents bar's collapse button now sits at the bottom, as the tab list's does when the tabs are on the left or right: » under the composer when the bar is open, « at the bottom of the folded strip. Both have tooltips.

- **Main menu opens under its button.** The ☰ menu now opens right under its button wherever the toolbar ends, instead of at the window's right edge, so it no longer lands over the Agents bar when that is open.

## [0.3.0-preview.3] - 2026-11-25

The third preview of Morph 0.3 from [Weird Brains](https://weirdbrains.com), with companions that can run on a [Ymir](https://github.com/WeirdBrains/ymir) pool of GPU nodes. It is a pre-release: the stable download stays on [0.2.3](https://github.com/WeirdBrains/morph/releases/tag/v0.2.3).

- **Ymir pool as a Run on choice.** Companions can run their turns on a [Ymir](https://github.com/WeirdBrains/ymir) pool of GPU nodes linked to your devices. Pick "Ymir pool" under Run on in Settings > Agents, beside This device, Automatic and your linked devices; it is an extra choice, not the default. A Pool model picker lists the pool's chat models with their live state, speed and the inputs they read (text, images), or leaves the choice to the pool. A turn that a node drops partway continues on another node.

- **Automatic local fallback.** When the pool can't be reached, or fails before the first word of an answer, the turn falls back to the model on this device on its own, and the companion panel shows a short note saying so. Notes also show when a turn continued on another node or was rerouted to a model that reads images.

- **Companions and local models.** The [agents panel](https://github.com/WeirdBrains/morph/releases/tag/v0.3.0-preview.1) keeps its chats, approvals and research projects, and the local model download in Settings > Agents stays: This device, Automatic and linked devices work as before, and the local model is what the pool falls back to.

- Updated to [weirdnet-agent 0.5.3](https://crates.io/crates/weirdnet-agent/0.5.3) (the pool client), [weirdnet-model 0.5.3](https://crates.io/crates/weirdnet-model/0.5.3) and [weirdnet-mcp 0.5.3](https://crates.io/crates/weirdnet-mcp/0.5.3), still with one copy of [weirdnet-sync 0.7.1](https://crates.io/crates/weirdnet-sync/0.7.1).

- The profiles panel marks a profile that will ask for its password as Locked (it has an identity, the password is on, and it is not open in this run). Switching to it shows the lock screen as before.

## [0.3.0-preview.2] - 2026-11-23

- Links opened from a terminal or another program now hand control back right away when Morph was not already running. `gh auth refresh`, `gh auth login` and other tools that open the browser and wait for it (through `xdg-open`, `$BROWSER` or `morph URL`) used to stay stuck until the Morph window closed, because that launch became the browser itself. Now it starts Morph as a process of its own, waits until it is ready for links, and exits 0; the page opens as before. Morph's output from such a start goes to `morph.log` in the Morph home. `MORPH_FOREGROUND=1` keeps the old behavior. Linux and macOS.

- The password saver is on by default for every profile that has a Weirdnet identity, as soon as it gets one (onboarding, restore or a device link). It stays off for profiles without an identity. You can turn it off per profile in Settings > Privacy (desktop) or Settings > Passwords (phone). Credentials stay in that profile's encrypted store; nothing is saved or filled while the profile is locked. The `MORPH_PASSWORD_SAVER` hidden gate is gone, and Passwords is a real row in the address menu again, not a "Coming soon" item.

- Settings > Sync (desktop and phone) has a switch for each type this device sends and receives for the profile: bookmarks, history, settings, and companion data (companions, permissions, chats, MCP servers, MCP secrets, journal). The choices stay on this device and do not sync as a setting. Turning a type off stops sending and receiving it and does not delete data already here; turning it back on catches this device up. New links still start with every type on.

- Updated to the clean Weirdnet patch releases: weirdnet-net 0.8.2, weirdnet-sync 0.7.1, weirdnet-text 0.1.1, weirdnet-keys 0.1.2, weirdnet-schemes 0.1.1 and weirdnet-storage 0.1.1 (metadata and docs only, no code changes), replacing versions that were withdrawn from crates.io. SQLCipher and OpenSSL are still compiled from source on every platform (weirdnet-storage's new `vendored-openssl` feature is turned on explicitly).

- Updated to weirdnet-device-link 0.4.2, the 0.4 line release of the same generic helpers Morph already used from 0.3.3: reading which app a new device's code is on, the built-in relay list, `MORPH_LINK_RELAYS` parsing and the link node's settings. 0.4.2 also includes the 0.4 service-link APIs. CI's local relay is installed from 0.4.2.

## [0.3.0-preview.1] - 2026-11-20

The first preview of Morph 0.3 from [Weird Brains](https://weirdbrains.com). It is a pre-release: try it on a profile you can link again, and expect rough edges.

- **Agents panel.** Companions live in a side panel next to your tabs: chats, a working line with the model's reasoning, approval cards for what a companion may do on each site (Always allow per site or per project), and a Research tab for long-running research projects you can steer, pause, resume and export as Markdown. Settings > Agents holds companions, models, per-site grants and connected MCP servers. Companions, grants, chats and MCP servers sync between your linked devices, and a revoked device's changes are voided.

- **Local models.** Companions can run a model on this device. On an older x86 CPU without AVX2 (most from before 2013) local models are refused with a clear message instead of crashing Morph; use remote inference there.

- **Remote inference.** Run a companion's turns on one of your linked devices (Run on: This device, Automatic, or a chosen device), with the local model as the fallback. A device serves its models only after you turn on serving in Settings > Agents, only to your current linked devices, and never while its profile is locked; a revoke or a lock stops a running stream.

- **Weirdnet sync 0.7** (with weirdnet-net 0.8.1, weirdnet-device-link 0.3.1 and weirdnet-text 0.1.0). Devices on older Morph builds keep syncing, but sync 0.7 works best with every device upgraded before you link any service nodes.

- **Profile lock.** A profile with a Weirdnet identity asks for its password before it opens, and its settings, tabs and library are encrypted at rest (details below).

- **Linking.** Ymir nodes can join your devices, and a device link code or invite pasted in the address bar opens Identity with it filled in.

- **Windows.** The Windows build is checked end to end with the system web view (WebView2), with a fresh screenshot in the repository's docs.

- The address bar menu and Settings no longer show "Coming soon" entries.

Not finished in this preview: Save to Notes and the journal, milestone notifications, the phone's research screens, choosing a Node companion and removing a companion; remote inference has so far been tested in automated runs on one machine, not yet between two real devices. The password saver is built but stays off in this build. Extensions and per-site permissions come later.

Everything else in this release:

- Updated to weirdnet-sync 0.7.0, weirdnet-net 0.8.1, weirdnet-device-link 0.3.1 and the new weirdnet-text 0.1.0, still with one copy of weirdnet-sync alongside weirdnet-agent 0.4.5. Morph links as a full device that holds the identity's seed and doesn't use weirdnet-sync's new service devices or device grants itself. The address bar's text editing now comes from weirdnet-text, unchanged. On Android, the start-up hook that lets name lookups reach the system's DNS now comes from weirdnet-net instead of Morph's own copy.

- Updated to weirdnet-sync 0.5.2, so the build has one copy of weirdnet-sync alongside weirdnet-agent 0.4.5.

- A device's link code or a Morph invite typed or pasted in the desktop address bar now opens the Identity panel (Add device, or receiving the identity for an invite) with it filled in, instead of trying to call an app. An invite opened as a `weirdnet-morph://invite/…` link goes to receiving the identity on this device after it is checked; a locked profile refuses both.

- On Windows, Morph registers `weirdnet-ymir://` only when no other app handles it (or the handler is Morph's own), in the app and the MSI, so Ymir's own registration is never replaced.

- Linked devices can no longer hold served streams open idle: a stream that sends nothing for 10 s is closed, and one device gets at most 16 open sessions of a protocol at once.

- Updated to weirdnet-sync 0.5.1, weirdnet-agent 0.4.1, weirdnet-model 0.4.2 and weirdnet-mcp 0.5.1. Library sync now uses weirdnet-sync's own pull copy and merge, which keeps what a pull brought before the other device refused a later page, so those changes still show up on this device.

- Ymir nodes can join your devices: open or paste the `weirdnet-ymir://link/…` code `ymirctl pool link` shows, and Morph's Add device pairs with it after the profile password and the same six-digit check (it names the node "Ymir on …"). A new device's `weirdnet-morph://link/…` code opened as a link now goes to Add device too, with the code filled in. Morph registers `weirdnet-ymir://` alongside `weirdnet-morph://` (desktop entry, macOS, Windows, Android, iOS). A locked profile refuses these codes (docs/qr-login.md).

- A `weirdnet-<app>://<name>/…` address whose name lookup stalls (the system's DNS not answering) now says it couldn't reach the name after 25 s instead of waiting on the resolver.

- Companion research can load pages in a throwaway, signed-out session: a hidden page a companion opens gets storage of its own that starts empty, is never written to disk, never shares cookies or site storage with your profile and is gone when the page closes (WebKitGTK ephemeral context, WKWebView non-persistent store, WebView2 InPrivate). It is the default for host pages (`HostPageRequest::new`); signed-in pages stay an explicit choice, and an engine without throwaway storage refuses rather than signing in.

- Page bridge actions for companions (tier 2, after approval): find an element in a tab or hidden page by selector, role, accessible name or text, then click it, fill it (text fields, selects, editable text), focus it, outline it or read it back, or scroll by a distance or to an element, now in web view tabs too, not only pages the shell draws. They run in Morph's own script world, so page scripts can't see them or change what they do or report; they refuse on another origin than the one approved, and report not found, not usable (hidden, disabled, covered) or blocked as such. Password values are never read back.

- On macOS and Windows, page reads now run in Morph's own script world too (WKContentWorld; a DevTools isolated world on WebView2), so a page's scripts can't shape what a companion reads from it.

- Hidden pages on Wayland lay out at their full size instead of a sliver.

- A profile with a Weirdnet identity now asks for its password before it opens: at launch, on a switch to it, in a new window, and for links handed to it. The MCP host and sync don't act on it while it's locked. The lock is on by default, and an admin policy (`"require_profile_password": true`) can keep it on. It can be turned off per profile in Settings with the current password. The key then stays in the system keystore and the data stays encrypted. Lock profile in the menu locks it now, and switching away locks the profile you left. Wrong passwords back off (1 s doubling to 5 min after 3). Settings and open tabs are now encrypted at rest along with the library. Profiles without an identity aren't encrypted or protected, and open as before. Web view data (cookies, site storage) is protected only by OS file permissions. After upgrading, a profile that opened from the keystore asks for its password once. A forgotten password can't be recovered on the device: delete the profile, or link it again from another device (docs/profile-lock.md).

- Synced records too large for one entry (chunked) or sealed now survive a restart: the sync log keeps each entry's full value in library.db, along with how each record type is written. Logs from earlier builds load as before.

- Local models on an older x86 CPU (without AVX2, most from before 2013) are refused with a clear message instead of crashing Morph; use remote inference there. Release builds for x86_64 (Linux tarball, deb, rpm, Arch, Nix, Windows, the Intel half of the macOS app) build llama.cpp for a fixed x86-64-v3 baseline (AVX, AVX2, FMA, F16C, BMI2, no AVX-512) instead of the build machine's CPU. ARM builds are unchanged.

- Updated to weirdnet-sync 0.4.0, weirdnet-net 0.7.0 and weirdnet-model 0.2.0. Linked-device calls use weirdnet-sync's own caller check.

- A revoked device can no longer change your companions, grants or MCP servers: everything it wrote to them is void, from before the revocation too, and the last version from your other devices comes back. Anything it wrote after the revocation is ignored everywhere, even when another device relays it late. A synced MCP server that runs a local command starts only if it came from this device or a linked device that is not revoked (docs/library-sync.md).

- Calls between your own linked devices use this device's key and its linked-device certificate, and a device answers only your other active linked devices: revoked or unknown devices are refused (docs/net-app-caller-identity.md). Calls to public Weirdnet apps stay anonymous.

- Synced companion chats: a long answer is clipped once, no longer re-clipped on a device that only has the clipped copy (which could replace the full answer on the device that ran it), and no chat record is too large to sync. Revoking a device on another device now voids its grants here on the next sync pass even when nothing else changed.

- The address bar suggests pages from your history and bookmarks as you type, below the bar, ranked by how well they match, how often you visit them and how recently. The best match completes inline as selected text (Right accepts it), and the last row searches with your search engine. Up and Down choose, Enter opens, Escape closes.

- Menus, the downloads panel and the suggestions no longer sit on a black page area on Linux/X11: the page stays visible behind them.

- Settings rows no longer run past their card: the text wraps and the switches and inputs always stay visible, in Relays too.

- Revoking a linked device changes the sync key, so that device cannot read anything synced afterwards, even with your recovery words.

- Keys rotate once by themselves after the first link and after updating, when every linked device has synced.

- Linked devices (desktop and phone) shows "Needs re-admission from another device" on a restored install, and "Waiting for its first sync" for a device just linked; linking it again from a device that syncs lets it back in.

- Before a revoke, Linked devices warns about devices that have not synced since updating and would be left out of the new key.

- Phone: Settings has Linked devices (state, key notes, Revoke with a confirmation and the same warning).

- After restoring an identity from its recovery words, shards or a backup, Morph says to link this device again from one of your other devices so it can read what they sync.

- Page bridge for companions (docs/bridge-api.md): handlers get the view, the engine's address and origin, the frame and whether the view is hidden; Morph's own scripts talk on a channel pages can't reach (a script world of its own on Linux, a per-view secret everywhere), and pages can no longer send host-only messages. Morph can load pages out of sight and read their title, text, a readable extract, links, selection or HTML (at most 8 MiB, in chunks, with a timeout).

## [0.2.3] - 2026-11-20

- Packages name [Weird Brains](https://weirdbrains.com) as the maintainer and copyright holder: "Weird Brains LLC" is the Maintainer of the .deb and the Arch PKGBUILDs, the Vendor of the .rpm, the Manufacturer of the Windows installer, and the copyright holder in the macOS and iOS app info and the LICENSE files.

- Docs, code comments, tests and configs no longer carry machine-specific details; the build's target directory comes from `CARGO_TARGET_DIR` in the environment.

- macOS: the .dmg build gives the disk image an explicit size, so it no longer runs out of space while copying the app.

## [0.2.2] - 2026-11-19

- Switching a window to another profile no longer loses its tabs. The tabs it showed stay saved with the profile it left (on disk at once, so a crash or quit keeps them too), and switching back brings them back in order with the same active tab; a profile with several windows gets all of them back, the others in new windows.

## [0.2.1] - 2026-11-18

- New window: Ctrl+N (⌘N on macOS) and ☰ → New window.

- Shift+click opens a link in a new window, Ctrl+click and middle click in a new tab; the link menu has both (Linux).

- Tab menu → Move to new window takes a tab, with its back and forward history on Linux, to a window of its own.

- Closing a window's last tab closes that window; the last window quits.

- Morph reopens the windows and tabs that were open when it quit.

- Downloads resume behind JavaScript logins. The Authorization header a download started with is saved with its session (WebKitGTK). If the server still refuses a resume (401/403), Morph reads the site's localStorage and sessionStorage from an open tab of the same origin, or loads that origin in a hidden view. It picks a signed JWT, skipping expired ones and preferring the one the download first used, and tries again with `Authorization: Bearer`. If that fails too, the page is asked to start the download again and the tile takes over the new download. Tokens are never logged and are deleted with the download's session.

## [0.2.0] - 2026-11-18

- Downloads button left of the ☰ menu (Ctrl+Shift+Y, ⌘⇧J on macOS) opens a downloads panel.

- Download tiles show a progress bar, speed and time left, and have Pause, Resume, Cancel, Retry and Show in folder.

- Clicking a tile opens the file, or opens it when done ("Opens in 12s") while it is still downloading.

- Downloads behind a login resume with the page's session, kept encrypted and deleted when the download ends.

- Bookmarks, folders and tags sync between linked devices over Weirdnet.

- History (visits, deletes, clear-all) syncs between linked devices.

- Search engine, home page and theme sync between linked devices.

- Sync runs on its own soon after unlock and every 30 seconds.

- Settings > Linked devices lists linked devices and revokes one.

- Settings > Relays can turn Weirdnet discovery off and add peers by hand, on desktop and the phone app; an admin policy can lock discovery off.

- `weirdnet-<app>://` links call the app over Weirdnet and show its answer, with a clear page for each failure.

- Uses weirdnet-net 0.6.0 and weirdnet-sync 0.2.0.

## [0.2.0-alpha.15] - 2026-11-17

- Weirdnet networking moves to weirdnet-net 0.4.0 (from 0.1.0). Codes are
  unchanged (v2), and builds from alpha.13 and alpha.14 still link with
  this one in either direction.

- Device linking and relay checks reach a relay over all of its addresses
  at once (TCP, QUIC, and WebSocket over TLS on 443 once the relay serves
  it) and keep whichever answers first; weirdnet-net alone reserves a slot
  over a relay's first address only. The addresses a relay advertises in
  its info document (same peer id and host) are added to the built-in ones,
  so a relay that starts serving WSS for HTTPS-only networks is used
  without an update. The device that scans or pastes a code reaches the
  relay over every address it knows before dialing through it.

- Relays in Settings show a round trip after Check now: the best of three
  names lookups sent to the relay (weirdnet-net does not report ping
  times), e.g. "connected, slot reserved (21 ms)".

- Link nodes cap requests at 256 KiB and answers at 16 KiB, and wait 30 s
  for an answer (weirdnet-net's defaults are 8 MiB, 256 MiB and 60 s).

- Checks: link, invite and relay-check tests through an in-memory relay
  whose first address goes nowhere, and a `local-relay` example that the
  Xvfb and Wayland checks point the Relays check and a new device's link
  screen at (`--local-relay`, a dead address first), expecting a reserved
  slot and a round trip.

- The address bar never searches for `morph://` or `weirdnet-` addresses,
  on desktop and phone. `morph://about`, `bookmarks`, `downloads`,
  `history`, `identity`, `profiles`, `relays`, `search` and `settings` open
  that page or panel (`relays`, `downloads` and `search` open Settings at
  that section); any other `morph://` address shows a page listing them.
  A `weirdnet-<app>://` link (any app) is opened by calling the app over
  Weirdnet, never a local OS handler; weirdnet-net 0.4 cannot make that
  call yet, so this build shows "App call not supported yet" instead of a
  search. `weirdnet://` (internal) says it can't be opened.

- Phone: the search engine selector sits left of the address in the
  address sheet, as on desktop (Google or DuckDuckGo, per tab, the
  profile's setting by default). Phrases typed on the phone used to go to
  DuckDuckGo only.

## [0.2.0-alpha.14] - 2026-11-16

- Pages no longer lag on Linux (Gmail's background requests, Compose
  taking 20 s, more lag the more the pointer moved). The script that gives
  dark `<select>`s a dark face watched every class and style change in the
  page and, for each, read the computed style of every select on the next
  frame; a dark select's own rewrite (four attribute writes) set it off
  again, so it ran every frame forever: 240 rewrites a second at rest on
  the new hover check page, none now. It now runs only when selects come or
  go, a select itself changes, or `<html>`/`<body>` change class, and
  ignores its own writes. The favicon script likewise only looks again when
  the page's icon links change, after they settle, and never posts the same
  picture twice.

- Off-screen pages (native Wayland): `MORPH_PAGE_CPU=1` draws pages on the
  CPU instead of on the GPU and reading them back every frame on WebKit's
  compositor thread (the hot thread on an NVIDIA GPU at scale 2), and the
  About page says so; it is not the default yet (pages did not load with it
  under headless sway). Frames are copied at most 60 times a second. `MORPH_FRAME_STATS=1` logs frames
  copied per second, time per copy and frame size (`morph-frames`), and the
  shell's ticks, renders, pointer moves and page bound changes per second
  (`morph-render`).

- Device linking: invite and offer codes are v2, about a quarter the size:
  CBOR arrays, the peer id and addresses as binary multiaddrs, the built-in
  relay as one byte that the reader rebuilds from its own list, at most 3
  direct addresses (LAN first, one per host before a second transport, no
  loopback, link-local or Docker bridge) and 2 relay circuits. A realistic
  invite went from a QR version 18 to 110 bytes of CBOR (version 9 at
  medium error correction). A v1 code says to update the other device.
  The desktop draws codes with whole-pixel modules (5 px or more), a
  4-module quiet zone and medium error correction, encoded once per code
  (it was encoded on every frame); the link node starts on a thread of its
  own (building it and waiting up to 5 s for a relay circuit froze the
  window when the panel opened and whenever a code expired), and stopping
  one no longer waits on the UI thread. The phone's scanner asks for
  1920×1080 (Android defaulted to 640×480), zooms by itself and by
  pinching, and focuses where tapped; its own code is encoded once.

- The address bar clips a long address at its edge instead of running it
  under the profile chip, and scrolls to the caret while editing.

## [0.2.0-alpha.13] - 2026-11-16

- Relays: Settings has a Relays section (desktop and phone) listing the
  relays device linking uses (the built-in [Weird Brains](https://weirdbrains.com) public relay, or
  `MORPH_LINK_RELAYS`), each with its peer id, addresses and live state:
  not connected, connecting, connected, or connected with a slot reserved.
  The state is read from the running nodes' own status (weirdnet-net
  0.1.0's connected peers, accepted reservations and `/p2p-circuit`
  listeners), never assumed. Morph runs no network node outside device
  linking, so with nothing running the section says it is not connected;
  Check now starts a node like a link's for 30 seconds to show the real
  state. The link screens (showing a code, Add a device, comparing codes)
  show a one-line relay status from the link's own node. A relay's name
  comes from its `/.well-known/weirdnet-relay.json`, fetched in the
  background with a 4 s timeout and cached (only when its `peer_id`
  matches); the host shows until then. Ping round trips are not shown yet:
  weirdnet-net 0.1.0 does not report them. Unit tests cover the state
  mapping, a widget test the phone's section and status line, and the Xvfb
  settings check opens the section and starts a check.

## [0.2.0-alpha.12] - 2026-11-16

- Desktop: the frameless window's maximize button is a toggle. It maximizes
  a normal window and restores a maximized one, and its icon switches
  between maximize (one square) and restore (two). It reads the window's
  real state each time, so it stays right after Win+Up, Aero Snap, dragging
  the title bar or the window manager. A double click on the tab row does
  the same. On Windows GPUI only maximized, so Morph restores itself there
  (`ShowWindowAsync(SW_RESTORE)`). When a tiling window manager (Sway,
  Hyprland, i3 and the like) tiles the window, no maximize button is shown,
  and a double click does nothing. A tiled window never counts as
  maximized. The Xvfb check clicks the button twice.

- Windows: Settings > Default browser > Make default opens Windows Settings
  on Default apps, on Morph's entry. It launched
  `ms-settings:defaultapps?registeredAppUser=Morph` through explorer.exe,
  which garbled the query and opened a File Explorer search of Documents
  ("No items match your search"). The URI now goes to ShellExecuteW (verb
  `open`), with plain `ms-settings:defaultapps` if that fails. A test checks
  that `registeredAppUser` is the name Morph (and the MSI) registers under
  `RegisteredApplications`.

- Desktop: a tab with nothing in it (a new tab, the blank tab left after
  closing the last page, Back from About on a blank tab) shows Morph's start
  screen, as the phone app does: the lockup, "A distributed web browser with
  local AI.", a dimmer "Type an address." and the cyan and magenta glitch
  bars, on the theme's background (the light lockup on the light theme).
  Before, the empty web view showed (white on some backends). It is drawn by
  the shell on every backend (X11, Wayland, macOS, Windows), and the Xvfb
  and Wayland checks screenshot it. The phone app's tests cover every case
  with no page (a fresh start, a new tab, closing the last page, closing all
  tabs).

- iOS: the keystore uses the data protection keychain (the iOS build failed:
  the keyring crate needs its `protected` store there). macOS keeps the
  login keychain. Rust and its C dependencies build for iOS 15.0 (the
  Runner's deployment target, `.cargo/config.toml`); before, the bridge
  failed to link (`___chkstk_darwin`).

- Android: CI and release APKs are signed with one fixed test key (the
  `ANDROID_TEST_*` repository secrets; not a Play release key), so a new APK
  installs over the last one. Before, every CI run signed with a new debug
  key and updates failed. Phones with an older Morph APK uninstall it once.
  Without the secrets (forks, local builds) the debug key signs as before.

- The phone apps carry the release version: `app/pubspec.yaml` is
  `0.2.0-alpha.11+10400`, so Android shows versionName 0.2.0-alpha.11 and
  versionCode 10400 (iOS CFBundleShortVersionString and CFBundleVersion come
  from the same line). Each release bumps the name and adds one to the build
  number, and refuses a build number that does not exceed the last tag's.

- iOS builds in CI: a separate `iOS` workflow on a self-hosted Mac builds the
  app unsigned for devices and for the simulator and uploads both
  (`morph-ios-unsigned`). It never blocks CI.

## [0.2.0-alpha.11] - 2026-11-16

- Mobile answers a desktop's device-link code: the new-device screen (Link
  from another device) has "Scan the other device's code" and a paste field
  for the `weirdnet-morph://invite/…` code that Add a device shows on the
  desktop, and sends this device's offer to it; pairing then runs as before
  (same six digits on both screens). A `weirdnet-morph://invite/…` link
  opened from another app (Android intent, iOS URL scheme) opens linking
  on a profile without an identity, and an invite scanned under Add a device
  goes there too; a profile that already has an identity explains instead.
  Bridge: `link_new_device_answer`, `link_is_invite`.

- One QR scanner on Android and iOS: a Flutter screen over mobile_scanner
  (full-screen camera, the first code closes it, Cancel or Back returns
  nothing, "Place the code in front of the camera"). It replaces the
  Android CameraX + ZXing activity and the iOS AVFoundation scanner. On
  Android mobile_scanner uses the bundled ML Kit barcode model (no Play
  Services download; a larger APK). iOS scans now too (camera permission
  text in Info.plist).

- Device linking works across networks: desktop and mobile now ship the
  official Weirdnet relay (relay.net.weirdbrains.com, TCP and QUIC on 4747)
  as a built-in default. The device showing a code reserves a circuit on it
  and puts that address in the QR code next to its direct ones, so a phone
  on mobile data or on a Wi-Fi that isolates clients can still reach the
  desktop. On one network the direct addresses still win. Circuit addresses
  in a code keep their relay id (they were cut to the relay's own address).
  `MORPH_LINK_RELAYS` replaces the list (empty: none).

- Settings, Open at start: `morph://about`, `morph:settings` and the other
  Morph pages, and `weirdnet-morph://` links, are kept as typed instead of
  turning into a web search, and the start page is now used when Morph
  starts without a URL (Morph's own pages open as themselves).

## [0.2.0-alpha.10] - 2026-11-16

- Downloads ask where to save: a click on a download (a GitHub release
  asset, any attachment, through redirects) opens the save dialog with the
  suggested name (the desktop portal on Wayland, the system panel on macOS
  and Windows), and a bar under the page shows the progress and then where
  the file went. Before, Linux saved into the Downloads folder without a
  word, which on Wayland looked like nothing happened. Cancelling the dialog
  stops the download. The Xvfb and Wayland checks download through a
  redirect to an attachment.

- Linux X11: after a shell shortcut from a page (Ctrl+L, then a click back
  into the page) the page no longer loses its next key. Pages no longer get
  bare Ctrl, Alt or Super presses (the held modifiers still reach them with
  other keys and clicks).

- The ☰ menu's entries work (they did nothing: the action was sent after
  the menu had closed and dropped the keyboard focus, so it never reached
  the shell). The address dropdown, toast and morph:// actions go to the
  shell the same way now. The Identity button left the toolbar; Identity is
  in the ☰ menu (and Ctrl+Shift+L / ⌘⇧L). Xvfb and Wayland checks click
  every entry and check what it did; the smoke tests on macOS, Windows and
  Linux choose every entry too.

- Linux, native Wayland: pasting into a page no longer crashes Morph
  (SIGSEGV in WebKitGTK's clipboard code, e.g. any paste on github.com, and
  middle clicks). Pages the shell draws never use WebKit's clipboard: Morph
  hands them its own clipboard as a real `paste` event (text, or an image as
  a file, so clipboardData's types, items and files work) and puts what a
  page copies or cuts on the system clipboard. A middle click on editable
  text pastes the primary selection, on a link opens it in a new tab.
  The Xvfb and Wayland checks paste, copy and cut on a test page.

- `v0.2.0-alpha.10`, desktop chrome: preferences are a full page in a tab
  (Ctrl+, / Cmd+,) with search, sections and every setting; a search engine
  selector left of the address (Google by default, DuckDuckGo; each tab keeps
  its pick) with "Default search engine settings…"; clicking or focusing the
  address opens a dropdown that matches the mobile sheet (back, forward, copy
  link, refresh, bookmark, find, history, bookmarks, identity, settings,
  profiles), driven by arrows, Enter and Escape. Tab bar buttons switch the
  tab position (top, bottom, left, right) and collapse the tab list to icons
  with tooltips. Favicons in tabs. Pages' `<input type=file>` opens the
  system file dialog. Closing the last tab quits Morph. The star fills at
  once with a "Bookmarked" toast. morph://about and the hamburger menu.
  Linux: `<select>` lists drawn by the shell on Wayland and placed under the
  control on X11; dark sites get dark controls.

- macOS and Windows: no system title bar. The top row (tabs, or the toolbar
  when tabs are elsewhere) is the caption, with the traffic lights inset on
  macOS and Morph's own minimize, maximize and close on Windows. Morph can be
  made the default browser on both (NSWorkspace on macOS; the Default Apps
  settings page on Windows, with Morph registered under StartMenuInternet).
  The MSI has the usual install screens (licence, folder).

- Device linking works from either side: Add a device on the device that
  has the identity now shows its own QR code, link and Copy link (an invite);
  the new device pastes or scans it on its Link from another device screen,
  which also keeps its own QR. Both screens then show the same six-digit code
  as before, and nothing moves until it is confirmed on both. Pasting the new
  device's link under Add a device still works. The Xvfb, Wayland and
  macOS/Windows smoke checks decode the QR codes from screenshots.

- Back from the About or Settings page gives the tab its page's title again.

- `weirdnet-morph://` is registered on every OS (desktop file, Info.plist,
  the MSI and the per-user registry) and links go to the running Morph
  (single instance on Linux and Windows, Apple Events on macOS).

- Shortcuts: macOS uses Cmd throughout, plus Cmd+Y history (Cmd+H hides the
  app), Cmd+[ and Cmd+] back and forward, Cmd+Option+arrows to switch tabs
  and Ctrl+Cmd+F full screen. Windows and Linux add Ctrl+PgUp/PgDn,
  Ctrl+F4, F6 and Alt+D; Ctrl+Shift+R, Shift+F5 and Ctrl+F5 reload. On
  Windows, WebView2's own accelerators (Ctrl+D favourites and the like) are
  off so Morph's shortcuts reach the shell.

## [0.2.0-alpha.9] - 2026-11-15

- `v0.2.0-alpha.9`, identity: the recovery words get Copy (the clipboard
  clears itself after a minute if it still holds them) and Download (a
  native Save dialog, a file only you can read, with a note to keep it
  offline). New "Split into shards": 5 paper shards, any 3 of which restore
  the identity (weirdnet-keys Shamir shards, so Muninn reads them too), each
  with Copy, Download and a QR code, plus "Download all shards" (one file per
  shard, "shard N of 5, any 3"). Restore takes shards too: pasted into the
  words field, or chosen as files. File fields in the Identity panel open
  native dialogs (the desktop portal on Linux); the link field and the words
  field have "Paste from clipboard". Tab and Shift+Tab move between the
  panel's fields (password fields included). An Identity button in the
  toolbar, and page shortcuts on macOS: a Cmd shortcut pressed while a page
  has the keyboard now reaches the shell (Cmd+Shift+L opened nothing).
  Linux: "Make Morph the default browser" writes `mimeapps.list` itself
  (and each existing `<desktop>-mimeapps.list` for `$XDG_CURRENT_DESKTOP`,
  which wins over it) instead of calling `xdg-settings`, which failed on
  Hyprland and left the list half-written; `xdg-mime` checks every type.
  The old Flutter build's `org.weirdbrains.morph.desktop` and its
  mimeapps entries are removed at start-up when they carry Morph's marker.

- `v0.2.0-alpha.8` (phase 7), GPUI desktop shell on macOS and Windows: pages
  are WKWebView (macOS) and WebView2 (Windows) child views behind the same
  web view trait as Linux, with the page bridge, find in page, shell
  shortcuts while a page has the keyboard (and Cmd for every Ctrl shortcut on
  macOS). Downloads: a universal Morph.app (arm64 + x86_64) as a zip and a
  dmg, and a Windows zip and MSI, all unsigned (Gatekeeper and SmartScreen
  steps in `docs/install-macos-windows.md`). Linux is unchanged from alpha.7.
  The release script (weirdnet-project-helpers 0.3.0) now handles these
  pre-releases.

- `v0.2.0-alpha.7`, GPUI desktop shell: fixes for alpha.6 on a real GPU
  (NVIDIA GPU, nvidia-open, Hyprland). Native Wayland no longer aborts with
  "GDK is not able to create a GL context": GTK 3's off-screen windows have
  no GL, so off-screen pages get WebKit's shared-memory buffers (WebKit still
  renders with the GPU). Black pages under X11 ("Failed to create GBM buffer
  of size 1x1"): the start-up check now loads a real test page in a child
  process and keeps the first WebKit setting that paints it (defaults,
  `WEBKIT_DMABUF_RENDERER_DISABLE_GBM`, `..._FORCE_SHM`,
  `WEBKIT_DISABLE_DMABUF_RENDERER`), falling back to XWayland when nothing
  paints natively. It runs where a DRM device exists (`MORPH_DMABUF_PROBE=1`
  forces it, `=0` skips the page check). No vendor checks.

- `v0.2.0-alpha.6` (phase 6), GPUI desktop shell: native Wayland. Pages are
  rendered off screen (WebKitGTK in a GTK offscreen window) and drawn by the
  shell at the window's scale, with pointer, wheel, keys and input-method text
  forwarded; shell shortcuts never reach the page. `MORPH_BACKEND=x11|wayland`
  overrides the automatic choice; XWayland is the fallback. The key suite
  also runs on a headless sway (`scripts/xvfb-check.py --wayland`, new
  `morph-wl-input`), at scale 1 and 2.
  Fixed: black pages where the GPU refuses the buffers WebKit's DMA-BUF
  renderer allocates ("Failed to create GBM buffer"): Morph makes the same
  allocation in a child process at start and, only if it fails, uses
  WebKit's GL-texture export (`WEBKIT_DMABUF_RENDERER_DISABLE_GBM=1`) or
  shared-memory fallback (`MORPH_DMABUF_PROBE=0` skips the check). Pages
  twice the shell's size with `GDK_SCALE=2`: pages follow the shell's scale.
  Sign-in popups that call `window.close()` close (and the popup count goes
  down). Video plays on native Wayland. VA-API decoders, when GStreamer's `va` plugin has them, are ranked
  first for video (`MORPH_VAAPI=0` leaves ranks alone).

- `v0.2.0-alpha.5` (phase 5), GPUI desktop shell: the page bridge
  (`window.MorphBridge`) works on Linux; zip, deb, rpm and Nix flake packages,
  each with and without the desktop entry. Fixed: the window stopped
  answering while `xdg-settings` ran.

- `v0.2.0-alpha.4` (phase 4), GPUI desktop shell: the identity panel
  (Ctrl+Shift+L; create, restore from recovery words or a backup file, show the
  words, save a backup), device linking (a link with its QR code, a code to
  compare on both devices), "Make default browser" in settings
  (`xdg-settings`), single instance (a second `morph URL` opens the URL in the
  running window). Fixed: the page lost the first key after a panel closed;
  after unlocking the library the keyboard was left nowhere.

- `v0.2.0-alpha.3` (phase 3), GPUI desktop shell: find in page (a find bar
  beside the page, Ctrl+F, F3/Ctrl+G), Morph error pages for failed loads, a
  crash and hang panel per tab, the library panel (bookmarks with folders, tags
  and search; history; Ctrl+D, Ctrl+Shift+O, Ctrl+H; the password prompt for a
  locked library), the profiles panel (switch, create, rename, delete;
  Ctrl+Shift+M), the settings panel (tab position, side tab list width and
  collapse, per profile; Ctrl+,) and a frameless window with its own caption and
  buttons (close only on tiling window managers; `MORPH_WINDOW_BUTTONS`).

- `v0.2.0-alpha.2` (phase 2): the Flutter desktop app (Linux, macOS, Windows
  runners, `morph_webview_linux`, window chrome, `window_manager`,
  `scripts/build-windows.ps1`) is removed; the desktop is the GPUI shell and
  `app/` is the Android/iOS app. New `morph-services` crate with the logic both
  shells share; the mobile app uses the Rust address-bar rule; the desktop opens
  an encrypted library from the system keystore. Android Gradle Plugin 9.1.1.

- Linux builds on Flutter 3.50 / Dart 3.14. `window_manager` 0.7 brings
  `nativeapi` 0.6, whose ordinary import no longer compiles `Isolate.create`
  (removed in Dart 3.14). `nativeapi` 0.5.10, locked for Flutter 3.47, does.

- Windows: `scripts/build-windows.ps1` builds the release app and zips it.
  The build uses a short `TEMP` so vendored OpenSSL's object files fit
  under Windows' path limit, and `nuget.exe` fetches the WebView2 SDK.
  MSVC 14.51's removal of `<experimental/coroutine>` is silenced so the
  WebView2 plugin still compiles.

- Linux: on NVIDIA Wayland, start through XWayland so Flutter Impeller can
  create a GL context. This now also overrides session defaults such as
  Omarchy/Hyprland's `GDK_BACKEND=wayland,x11,*`, which previously left
  Wayland first and Morph aborted (sometimes after the first frame) with
  "GDK is not able to create a GL context: The current backend does not
  support OpenGL". `MORPH_ALLOW_WAYLAND=1` skips the override;
  `MORPH_GDK_BACKEND` forces a backend. `run-morph.sh` restores the
  terminal if Morph aborts.

- Start the Morph workspace: Rust core, identity integration with Weirdnet 0.1.0,
  a Flutter shell wired through flutter_rust_bridge, and CI for the first M1 slice.

- Linux `morph_webview` / `morph_webview_linux`: webkit2gtk-4.1 offscreen
  snapshot texture, WPE DMA-BUF feature detection, live navigation, and
  page-bridge wiring on a real view.

- In-process gRPC control layer (`morph-webview-control`): a single ordered
  `Session` stream over a Unix domain socket, or a local named pipe on Windows
  (loopback TCP remains available). The Linux plugin keeps the method channel
  for create/dispose/resize/texture and routes navigation, input, and
  page-bridge traffic through the control server, which handles page messages
  in Rust.

- macOS (WKWebView) and Windows (WebView2) backends (`morph_webview_inapp`)
  use flutter_inappwebview 6.x behind the Morph web-view interface and talk
  to the in-process control server. Dart's gRPC client falls back to loopback
  TCP on Windows because package:grpc cannot open a named pipe.

- On mobile, back/forward/reload/go are hidden. Edge-swipe walks history
  (with a visual arrow), pull-to-refresh reloads, and the system back
  gesture or button goes back in web history when possible. Tapping the
  URL field selects all of its text on every platform. Tapping the
  address bar opens a Firefox-style sheet (no VPN row) with an editable
  URL at the top; unbuilt actions show a coming soon snackbar. A tab-count
  button opens a two-column tab grid with favicon, title, close, preview,
  swipe-to-close, and a bottom search/menu pill plus a new-tab button.

- Desktop tab chrome can sit on the top, bottom, left, or right of the web
  view. The address and back/forward/reload row always stays at the top.
  Left and right use a vertical list (favicon, truncated title, close) that
  can collapse to a 48px favicon rail, with new-tab and position trailing
  the last tab and an expand control that stays visible; bottom tab
  decorations flip downward so they attach to the content above. The last
  position and collapsed-rail state are stored in `settings.json` under
  the Morph home. New-tab and tab-position always follow the last tab
  (pinned at the end only when the strip overflows) so they never cover
  tabs or push window buttons off the top-right. Close stays visible in
  every tab position; minimize and maximize still appear on non-tiling
  desktops. Switching tabs restores that tab's URL, title, and web view.

- Linux web views share one persistent WebKit session per Morph profile,
  with cookies stored in SQLite under the Morph home so logins survive
  restarts and tab recreation. `window.open` / new-window requests open a
  related view instead of being dropped. macOS, Windows, and Android keep
  the shared, non-incognito cookie store used by flutter_inappwebview.

- Windows isolates each Morph profile with a WebView2
  `WebViewEnvironment` whose `userDataFolder` is
  `<morph home>/profiles/<id>/webview2`. macOS 14+ uses
  `WKWebsiteDataStore(forIdentifier:)` via a creation hook; earlier
  macOS keeps the default store. Android still uses the process-wide
  WebView store (`dataDirectorySuffix` is process-global;
  `androidx.webkit.Profile` is not exposed by flutter_inappwebview).

- A session check covers a cross-host OAuth-style redirect (client state
  cookie set, hop to a different-host IdP, return with `code=`) so the
  callback still receives the client cookie after a simulated restart.

- Chrome-style user profiles are unlimited. Each profile keeps an isolated
  WebKit session under `<morph home>/profiles/<id>/webkit/` (cookies,
  localStorage, IndexedDB, cache). Tabs in the same profile share that
  session; cookies and localStorage set in one profile are invisible to
  the others. Shell settings live in the current profile's
  `settings.json`. Existing Morph data is migrated into the `default`
  profile. The profile catalog is available over the FRB bridge. A Glitch
  avatar on the trailing end of the address row (under the window
  buttons, on every desktop layout including macOS) opens a profile
  menu to switch, add (name and color), rename, or delete — never the
  last profile. The same picker sits in the mobile address sheet.
  Switching restores that profile's saved tabs and recreates its web
  views. Open-in-new-window is not available yet (window_manager 0.6
  is single-window).

- Shell shortcuts (Ctrl/Cmd+T, W, Tab, Shift+Tab, L, R, and 1–9) are
  handled by the shell before they are forwarded to a focused web view,
  so a page cannot swallow new-tab, close-tab, or the other chrome keys.

- When desktop tabs overflow the strip or a left/right list, Morph keeps
  the tabs that fit at their minimum size and puts the rest in a dropdown
  after the last visible tab, before the + group. Horizontal tabs share
  the strip evenly between 50 and 150 px and only move into the dropdown
  once every visible tab is at 50 px; the title hides first, then the
  close control (it stays on the active tab or on hover) so the favicon
  can stay centered. Side lists still use the sidebar width. Choosing an
  entry activates that tab and brings it into the visible set. Each
  entry has a close control.

- Favicon, title, and close sit on the vertical center of each desktop
  tab's visible body, including flipped bottom tabs, left/right list
  tiles, and overflow dropdown entries.

- The selected desktop tab is marked with a 2 px Glitch cyan (#00E5FF)
  border and a short magenta (#FF2BD6) offset: the outer top edge (and
  corners) of top tabs, the outer bottom edge of flipped bottom tabs,
  and the inner edge of a side list (right edge of the left rail, left
  edge of the right rail). Inactive tabs have no border.

- The expanded left and right tab lists have a draggable inner edge
  (resize cursor, 160–480 px, and never wider than the window).
  Double-click resets to 220 px. The width is stored in settings.json
  next to tab position and the collapsed state. Collapsing still uses
  the 48 px rail, and expanding restores the saved width.

- Linux web views present through a Flutter GL texture by default: frames
  come from the already-painted offscreen surface (BGRA upload, no CPU
  swizzle) at the display refresh rate, with pointer-move and scroll
  events coalesced. `webkit_web_view_get_snapshot` is the automatic
  fallback when that surface is missing. On NVIDIA the proprietary
  driver's WebKit DMA-BUF renderer stays disabled; true zero-copy
  DMA-BUF import remains the WPE path on Mesa when WPE is built.
  Override with `MORPH_WEBVIEW_RENDER=gl|snapshot|dmabuf`. Log fps and
  input lag with `MORPH_WEBVIEW_STATS=1`.

- Fix Linux web views rendering black on NVIDIA. Flutter populates GL
  textures in an OpenGL ES context, which rejects the `GL_RGBA8` + `GL_BGRA`
  upload (Mesa tolerated it). Uploads now use `GL_BGRA_EXT` on GLES (or an
  RGBA swizzle), and a self-check reads the first frames back: a GL error or
  mismatch drops to the RGBA upload, and an offscreen surface that stays
  blank while a WebKit snapshot has content switches the view to snapshots.
  Fallbacks are logged; `MORPH_WEBVIEW_STATS=1` adds read-back stats.

- Linux web views turn on MediaSource, encrypted media, WebGL, and always-on
  hardware acceleration so sites can play video. YouTube and Instagram still
  need the usual GStreamer codec plugins (`gst-plugins-good`,
  `gst-plugins-bad`, `gst-plugins-ugly`, and `gst-libav`).

- Desktop window buttons: Windows and Linux draw minimize, maximize, and
  close (close-only on tiling compositors such as Hyprland, Sway, i3, niri,
  and river). Override with `MORPH_WINDOW_BUTTONS=close` or
  `MORPH_WINDOW_BUTTONS=all`. macOS keeps the native traffic lights visible
  on the left of a hidden title bar; the tab strip pads to clear them.

- Android uses the same in-app backend and control layer, with the system
  WebView in a Flutter platform view. The main manifest grants INTERNET, and
  the shell can submit a typed URL before the view has finished attaching.
