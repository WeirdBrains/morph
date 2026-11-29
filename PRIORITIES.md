# Priorities 1

Adopted 2026-11-11, replacing the earlier list. Same items, reordered so each step lands in a working
app. Changes are marked _(changed)_. Items from m3talsmith's 2026-11-11 feedback are marked
_(changed 2026-11-11)_ or _(new 2026-11-11)_; details are in ARCHITECTURE.md (sections 5b,
6b, 7 and 8).

Implementation started 2026-11-11 on M1's first slice: the Rust workspace, Flutter shell,
flutter_rust_bridge wiring, and Weirdnet 0.1.0 identity helpers. As of 2026-11-12 the
Linux `morph_webview` plugin loads pages through the webkit2gtk-4.1 snapshot texture
fallback (WPE DMA-BUF is feature-detected and compiled when the libraries are present).
The Linux plugin now talks to that view over the in-process gRPC control
stream for navigation, input, and page-bridge handling (the method channel
remains for create/dispose/resize and the texture id). The Windows app builds
with `scripts/build-windows.ps1` (short `TEMP`, `nuget.exe` for the WebView2 SDK).
macOS (WKWebView) and Windows (WebView2) backends now share that
control layer through flutter_inappwebview 6.x. The Android in-app
web view is registered on that same path (system WebView platform
view, address-bar navigation). Each Android profile now has its own
androidx.webkit WebView profile, verified on the API 37 emulator. Bookmarks, history, find in page,
settings and Android sharing work on desktop and phone, with bookmarks and history kept per
profile, and each profile is onboarded to its own Weirdnet identity on first use. A crashed or hung tab now shows its own "page crashed, reload" panel while the shell and other tabs keep running (Linux runs a web process per tab; Android shares one renderer, see ARCHITECTURE.md §2). DMA-BUF frame-rate measurements and
hidden-text-layer alignment tests are still ahead in M1.

2026-11-14: the `gpui` branch is exploring a GPUI desktop shell (Linux first), with Flutter
kept for mobile (Android, iOS, F-Droid). Only the plan is written so far. The desktop shell
is a host for swappable components, so item 2 (UI Components) is its backbone and the
browser is one component. Dart was dropped along with Flutter desktop: it stays only as the
mobile UI language, and the Dart lines below (items 5 and 8) are kept as written but no
longer plan Dart extensions, page scripts or templates. Items that depend on Flutter on
desktop are open decisions in ARCHITECTURE.md (2026-11-14 entries). Plan and progress:
`docs/handoff.md`.

2026-11-14, later: the GPUI work is merged into `main`. Phase 1 is in: a GPUI desktop shell
on Linux (XWayland on Wayland sessions) hosting the browser component (tabs, address bar
with phrases as searches, back/forward/reload/stop, history, Morph-made popups), with key
handling in pages and popups checked in Xvfb, and Arch packages (`morph`, `morph-bin`).
Build `v0.2.0-alpha.1`.

2026-11-15: phase 2 is in. The Flutter desktop app is removed (the desktop is the GPUI
shell only; Flutter is the Android/iOS app), and the logic both shells share (profiles,
identity onboarding, library unlock, device linking) is in the `morph-services` crate. The
mobile app uses the Rust address-bar rule, and the desktop opens an encrypted library from
the system keystore. Build `v0.2.0-alpha.2`.

2026-11-15, later: phase 3 is in. The GPUI desktop shell has find in page, Morph error
pages, a crash and hang panel per tab, bookmarks (folders, tags, search) and history with
the library's password prompt, profiles (switch, create, rename, delete), settings (tab
position, side tab list) and a frameless window (close only on tiling window managers), each
a component beside the page. Downloads to a chosen folder are not in yet. Build
`v0.2.0-alpha.3`.

2026-11-15, phase 4: the GPUI desktop shell has the identity panel (create, restore from
the recovery words or a backup file, show the words, save a backup), device linking with a
QR link and a code to compare, "make default browser" through `xdg-settings`, and single
instance (a second launch hands its URL to the running window). The first key after closing
a panel no longer goes missing. The page bridge round trip is not in yet. Build
`v0.2.0-alpha.4`.

2026-11-15, phase 5: the page bridge works in the GPUI shell on Linux, and Morph ships as a
zip, deb, rpm and Nix flake (each with and without the desktop entry) besides the tarball
and Arch packages. The shared release script is vendored with Morph's `release.toml`; it
does not cut pre-releases yet. Native Wayland is not in yet (XWayland, checked under a
headless sway). Build `v0.2.0-alpha.5`.

2026-11-15, phase 6: the GPUI shell runs natively on Wayland. Pages render off screen and
the shell draws them, with pointer, wheel, keys (the keyboard's own keycodes) and input
method text forwarded; `MORPH_BACKEND=x11|wayland` overrides the choice, XWayland stays
the fallback. The key suite runs on headless sway (scale 1 and 2) as well as Xvfb. Also:
a start-up DMA-BUF check with WebKit's own fallbacks (black pages on some GPUs), pages at
the shell's scale whatever GDK_SCALE says, popups that close themselves, VA-API video
decoders first. Build `v0.2.0-alpha.6`.

2026-11-15, alpha.7: alpha.6 on m3talsmith's GPU aborted on Wayland (no GL for off-screen
windows) and showed black pages on X11 (WebKit's GBM buffers refused). The start-up check
now tries real pages in a child process and keeps what paints; off-screen pages use
shared-memory buffers. Build `v0.2.0-alpha.7`.

2026-11-15, phase 7: the GPUI desktop shell builds and runs on macOS (WKWebView) and
Windows (WebView2) through the same web view trait; CI builds an Apple Silicon Morph.app
(arm64 only since 2026-11-29; zip, dmg) and a Windows zip and MSI and smoke-tests a real window and page on both. Unsigned.
The release script (weirdnet-project-helpers 0.3.0) now cuts the pre-releases. Build
`v0.2.0-alpha.8`.

2026-11-15, identity: recovery words copy and download, 3-of-5 paper shards (copy,
download, QR, download all, restore), native file dialogs, Tab between fields; page Cmd
shortcuts reach the shell on macOS; Linux default browser writes mimeapps.list itself.
Build `v0.2.0-alpha.9`.

1. Webview _(moved up: everything else plugs into it)_
    - System web views: WebView2 (Windows), WKWebView (Apple), WebKit (Linux: WPE + webkit2gtk), Android WebView _(changed 2026-11-11)_
        - Linux: build our own WebKit plugin _(changed 2026-11-11)_
            - GTK 3 (webkit2gtk-4.1) now; GTK 4 (WebKitGTK 6.0) later
            - Render the page into a texture: DMA-BUF sharing is the default, with
              offscreen snapshot copying as the fallback (ARCHITECTURE.md section 2)
            - Wayland first; X11 later, initially via XWayland
            - Hidden text layer, for copying (early drift is accepted; alignment
              work and tests stay planned)
            - Control layer, to interact with JavaScript and Rust scripts, over a
              gRPC channel
        - Other platforms: flutter_inappwebview behind the same Morph interface _(changed)_
    - Navigation components
2. UI Components (a plugin system)
    - Build a core set of components for the browser, chat, notes and projects _(changed: core set first)_
3. Key Identity (a plugin system)
    - Use key identities (Weirdnet: `weirdnet-keys`, `weirdnet-net` identities and user certificates)
    - Same keys as Muninn: one identity across Weirdnet apps _(changed)_
    - Recovery words and linking your own devices
4. Local AI models
    - Optional: on by default, with one toggle to turn it off _(new 2026-11-11)_
        - Off means no model loaded, no inference, no AI panels or suggestions; downloaded models stay on disk unless removed
        - One "Clear AI context and history" action wipes the local model's stored context, chats, embeddings and memory
        - Separate from browsing-history collection for the Student layer, which stays opt-in (off by default)
    - Integration
        - Share Mouser's Hugging Face and model code through `weirdnet-model` (new Weirdnet crate) _(changed)_
        - Search Hugging Face
        - Download models
        - Embed inference engine
        - Mobile: small quantized models only _(changed)_
    - Chat
        - build chat component
5. Projects
    - Manage projects
        - Support Rust first; Dart later _(changed 2026-11-11)_
            - A system web view can't host the Dart VM, so Dart can't run "inside the browser" as a
              Morph runtime. Dart reaches the page only as compiled JavaScript or WasmGC, with
              page privileges only (ARCHITECTURE.md section 7, "Dart")
            - Dart arrives with out-of-process extensions in Priorities 2 (`dart compile exe`)
        - Templates (Rust first)
        - Code Spaces: a collection of code within a project (a grouping of repos and code folders) _(defined)_
            - Local folders, shared with peers _(defined)_
            - Sharing follows the project's visibility and membership _(changed)_
            - Peers get read-only copies; sending changes back comes later _(changed)_
        - Notes
6. Be decentralized
    - Dynamic dns (Grindvakt) _(before peer to peer: stable names are the groundwork for sharing)_
        - Manage dns entries against
            - DNSimple
            - Digital Ocean
        - A and AAAA (IPv6) records _(changed)_
        - Desktop: address records; phones and carrier NAT go through relays _(changed)_
        - Mobile: bind the name, don't track the address _(new 2026-11-11)_
            - DNS holds a rarely-changing `_weirdnet.<name>` TXT record that binds the name to
              your user key, not the phone's IP address
            - The phone's current address (direct addresses + its relay address) travels
              through Weirdnet as a signed peer record: trusted peers, your home relay
              (rendezvous) and, only while you host a site, the Kademlia DHT. Peers resolve the
              name, then dial the peer id
            - DHT records only while a site is hosted, private sites included, and withdrawn
              with a signed removal record when hosting stops _(changed 2026-11-11)_
                - Private sites: encrypted records only trusted peers can find and read
            - Hole punching first (DCUtR; roughly 70-80% success, much less behind symmetric
              carrier NAT), relays as the fallback that always works
            - Phones are reachable only while Morph is open (iOS) or a foreground service runs
              (Android)
            - A [Weird Brains](https://weirdbrains.com) push service wakes phones, carrying only small encrypted wake-ups
              _(changed 2026-11-11)_
                - APNs/FCM push is on by default; a clear per-device toggle in Settings turns
                  it off, falling back to reachable only while open
                - Apple/Google and our service see only an encrypted, minimal wake payload with
                  no content
                - Phase 1 also offers wake-ups over Weirdnet relays (self-hostable, no Google
                  services) so F-Droid builds can stay reachable. That keeps a background
                  connection to the home relay through an Android foreground service; it is
                  **opt-in, off by default**, with a clear explanation of the battery cost.
                  iOS background wake still needs Apple's push service (APNs). UnifiedPush
                  comes later
    - Peer to peer web client and server (Weirdnet)
        - Share Muninn's Weirdnet network _(changed)_
        - Stay on libp2p; contribute key-only dialing, data-capable relays and seamless
          relay/direct path switching to Weirdnet _(agreed 2026-11-11)_
        - Relays for peers DNS can't reach _(changed)_
            - [Weird Brains](https://weirdbrains.com) runs public relays. In Priorities 1 they also forward public HTTPS for
              users without their own relay, with no bandwidth limits yet _(changed 2026-11-11)_
            - Every relay serves a page that broadcasts its name and connection details
              _(added 2026-11-16)_
            - Relays also host the name lookup (rendezvous) for devices holding a slot there
              _(new 2026-11-11)_
            - Running your own relay is optional, and needs a domain tied to your browser (Grindvakt)
        - Missing transports get contributed to Weirdnet, not built in Morph _(changed)_
            - Straight to main, no PRs; Morph tracks Weirdnet main while developing and pins crates.io versions for releases
        - Streaming with rsync-based chunking and no size caps (Weirdnet) _(changed)_
    - Anything reusable beyond Morph becomes a weirdnet-* crate; morph-* stays Morph-specific _(changed)_
        - weirdnet-morph:// protocol for browsing peer sites _(moved from Webview)_
        - A Weirdnet scheme registry ties signed, prefixed URL schemes
          (`weirdnet-morph://`, `weirdnet-muninn://`) to apps so every Weirdnet app
          resolves and broadcasts them the same way. `weirdnet://` is reserved for
          internal messages and is not registered with the OS
          _(changed 2026-11-11; ARCHITECTURE.md section 5c)_
7. Host projects
    - Private (default) or Public
        - Private: not visible outside trusted peers
        - Public: visible to anyone with the link and to all peers
        - Public projects can also be served over HTTPS to anyone with a normal browser, at your
          own dynamic DNS name _(changed 2026-11-11: replaces "Morph users only, no web gateway")_
            - Let's Encrypt certificates through `weirdnet-tls`, a new shared crate that
              combines the ACME code from Mouser, Muninn, itcmdr and TAUR, with DNS-01 through
              grindvakt-core _(agreed 2026-11-11)_
            - When the host has no public address, traffic is routed through your own relay, a
              trusted Weirdnet peer or a [Weird Brains](https://weirdbrains.com) public relay _(changed 2026-11-11)_, which
              reads only the TLS server name and forwards the encrypted bytes (TLS stays end to
              end; the relay never holds the key)
            - Abuse reports about sites forwarded through [Weird Brains](https://weirdbrains.com) relays go to a contact
              address; [Weird Brains](https://weirdbrains.com) may revoke forwarding per site on its own relays. Every
              device can blacklist a forwarded site or turn off site forwarding
              _(new 2026-11-11)_
            - Still no [Weird Brains](https://weirdbrains.com)-run gateway or shared [Weird Brains](https://weirdbrains.com) domain: the site keeps your
              domain and TLS terminates on your host _(changed 2026-11-11)_
            - Public + Open: the full site; Public + Gated: only the public card; Private: never
    - Gated or Open (default)
        - Gated: requires membership
        - Open: no membership needed
    - Visibility and membership are separate settings _(defined)_
    - Public + Gated: non-members see the title, owner and description, and can ask to become a member, moderated by the owner _(changed)_
    - This access policy lives in `weirdnet-access`, so Muninn and Morph behave the
      same way: `Gated` on the wire (Muninn keeps `members`/`closed` as CLI aliases
      only), a small shared permission core that apps extend, and Muninn's rank
      rules and permission implications as the default model. Morph-only glue
      (including forums later) stays in `morph-access`
      _(changed 2026-11-11)_
    - Add Notes to projects
8. App updates _(changed 2026-11-11)_
    - Updates come from Salty Gull (plan by 0072); Morph uses it, rather than
      designing its own
    - Signed updates, distributed over Weirdnet; every relay can carry update
      announcements from [Weird Brains](https://weirdbrains.com) so devices behind NAT can receive them
    - Never forced: the user opts in per update, or opts in to all updates
    - No fees beyond our own server costs; self-hostable
    - Store builds: asset, downloaded-UI (Remote Flutter Widgets) and WASM updates;
      no Dart patches on iOS until the engine fork
    - Desktop and sideloaded builds: signed full updates
    - F-Droid uses stock Flutter, with updates off until the user opts in
    - Sideloading is always a fallback on Android and iOS

# Roadmap after 0.2.0 _(decided 2026-11-15)_

- **v0.3: peer-to-peer, plus the password saver**
    - weirdnet-net peers and relays, Grindvakt DDNS
    - `weirdnet-morph://` resolves real peer content, plus the scheme registry
    - Password saver
- **v0.4: local AI and projects**
    - Local AI, projects, and hosting projects: private or public, access control, optional
      HTTPS through weirdnet-tls
- **v0.5: extensions** (see Extensions below)

# Priorities 2

- Password saver _(new 2026-11-15: v0.3; on by default once a profile has an identity,
  decided 2026-11-22; left: mobile biometrics, password sync)_
- Extensions _(new; redesigned 2026-11-11; decided 2026-11-15: **v0.5 is dedicated to
  extensions**; until then menus list Extensions as coming soon)_
    - Chrome and Firefox extensions run unchanged _(decided 2026-11-15)_
        - The WebExtensions API is implemented in Rust
        - A thin JS shim exposes `chrome.*` / `browser.*` and forwards every call to Rust
        - Loader for manifest v2 and v3, `.crx` and `.xpi`, with a signature check and the
          manifest permissions mapped to Morph's access model
        - Hosting for background pages (hidden page or service worker), popups and options
          pages
        - Content scripts are injected through the page bridge, in isolated worlds
        - A Rust DOM API (selectors, read/mutate, observers) over the page bridge, shared
          with native Rust extensions
        - API coverage grows in order: storage, tabs, runtime messaging, content scripts,
          contextMenus
        - The hard part: webRequest / declarativeNetRequest, which needs network
          interception per web view backend
        - Later: an optional AI-assisted import tool that ports an extension to Rust for
          review
        - Acceptance target: password managers work unchanged: 1Password, Bitwarden
          and LastPass _(decided 2026-11-15)_.
          They need:
            - Content scripts in all frames, iframes and dynamic pages included
            - Autofill with trusted input events
            - Popup and options pages, and in-page overlays
            - Runtime messaging, storage, alarms and idle
            - A nativeMessaging host per OS (desktop app unlock and biometrics)
            - contextMenus, commands, tabs and webNavigation
            - WebAuthn / passkey interception (the hardest)
    - Not only WASM: platform-native binaries too _(changed 2026-11-11)_
        - Downloaded and installed only with your permission, signed by the author's key
        - Each extension runs in its own sandboxed process
        - Talks to Morph over message-passing RPC with a gRPC design: protobuf schema as the
          contract, tonic over a local Unix socket or named pipe
        - So Dart or any compiled language can be used
    - WASM is the fallback where native code can't be downloaded (iOS, Android) _(changed 2026-11-11)_
        - The iOS App Store build allows downloadable WASM extensions; sideloading is always a
          fallback _(changed 2026-11-11)_
    - macOS: native extensions are re-signed into the App Sandbox (spike first), with
      `sandbox-exec` as the fallback _(changed 2026-11-11)_
    - Rust first; the Rust SDK ships before the Dart SDK _(changed)_
    - Phase 1 builds the same hooks for Morph's own features first
- Linux web view: GTK 4 (WebKitGTK 6.0), and native X11 beyond XWayland
  _(moved later, 2026-11-11)_
- Relays: bandwidth controls and rate limits for [Weird Brains](https://weirdbrains.com) relays and HTTPS forwarding
  _(moved from Priorities 1, 2026-11-11)_
- Phone wake: UnifiedPush support _(moved later, 2026-11-11; phase 1 uses APNs/FCM on
  by default, and an opt-in Weirdnet-relay wake path that is off by default)_
- Modified Flutter engine fork (later): a Dart interpreter for App Store patches (used
  by Salty Gull) and a BSD (FreeBSD/OpenBSD) port; design owned by Salty Gull's plan
  _(new 2026-11-11)_
- Themeing
    - Allow all components to be themed
- UI Components
    - Build a drag a drop design mode to allow the user to layout where they want components, and what to hide/show by default _(moved from Priorities 1)_
    - Polish
- AI integration
    - Student
        - Add a layer of memory/cache in front of the inference engine
        - Collect browsing history and summaries: opt-in, inspectable, deletable _(changed)_
            - Classify this: run classifiers over the data to label and structure it for later AI
              use (topic, content type, entities, project relevance, sensitivity), with labels
              you can see and correct _(defined 2026-11-11)_
    - Researcher
        - Start a research journal
        - AI researches across
            - The web
            - Peers
            - Chats
                - AI
                - Peers
            - Resource from student layer
        - Keeps entries and footnote notes in journals dedicated to this
            - Started by user as a project
            - Feeds back data to project for actionable items
- Projects
    - Code Spaces: members send changes back to the owner _(moved from Priorities 1)_
    - Code Spaces: code reviews on changes sent back by members _(added 2026-11-11, later date)_
- Decentralization
    - Chat
        - Chat with other peers you know or discover
        - Supports media types
        - Timestamped
        - Searchable
    - Forums
        - Support for forum style system
        - All users are peers
        - Can be public (default) or private (same meaning as hosting)
        - Gated or Open (default) (same meaning as hosting)
        - Forums stay Morph-only: `morph-access` maps forum resources and roles
          (including moderator) onto `weirdnet-access` _(new 2026-11-11)_
