import 'package:jaspr/dom.dart';
import 'package:jaspr/jaspr.dart';

import '../components/layout.dart';
import '../site.dart';

/// Files on the v0.3.0 GitHub release (name, what it is, size).
const _linux = [
  ('morph-$latestVersion-x86_64-unknown-linux-gnu.tar.gz', 'Tarball', '21.1 MB'),
  ('morph-$latestVersion-x86_64-unknown-linux-gnu.zip', 'Zip', '21.1 MB'),
  ('morph_$latestVersion-1_amd64.deb', 'Debian package, with desktop entry', '15.1 MB'),
  ('morph-standalone_$latestVersion-1_amd64.deb', 'Debian package, binary only', '15.1 MB'),
  ('morph-$latestVersion-1.x86_64.rpm', 'RPM package, with desktop entry', '20.9 MB'),
  ('morph-standalone-$latestVersion-1.x86_64.rpm', 'RPM package, binary only', '20.9 MB'),
];
const _mac = [
  ('morph-$latestVersion-aarch64-apple-darwin.dmg', 'Disk image', '16.7 MB'),
  ('morph-$latestVersion-aarch64-apple-darwin.zip', 'Zip with Morph.app', '15.5 MB'),
];
const _windows = [
  ('morph-$latestVersion-x86_64-pc-windows-msvc.msi', 'Installer', '13.6 MB'),
  ('morph-$latestVersion-x86_64-pc-windows-msvc.zip', 'Zip, no installation', '15.8 MB'),
];
const _android = [
  ('morph-$latestVersion-android-arm64.apk', 'arm64 release APK, signed with a test key', '23.5 MB'),
  ('morph-$latestVersion-android-debug.apk', 'Debug APK', '131.2 MB'),
];

class DownloadPage extends StatelessComponent {
  const DownloadPage({super.key});

  @override
  Component build(BuildContext context) {
    return Component.fragment([
      pageHero(
        eyebrow: 'Download',
        title: 'Get Morph $latestVersion',
        lede:
            'Released $latestDate. Every file is on the GitHub release, listed in SHA256SUMS so you can check it '
            'before you open it.',
      ),
      section([
        div([
          div([
            extLink('Release notes', latestReleaseUrl),
            extLink('SHA256SUMS', assetUrl('SHA256SUMS')),
            extLink('Changelog', changelogUrl),
            extLink('All releases', releasesUrl),
          ], classes: 'pill-links'),
          _platform('linux', 'Linux', 'x86_64. Needs WebKitGTK 4.1, GTK 3 and a Vulkan driver.', _linux, [
            h3([Component.text('Arch Linux')]),
            p([
              Component.text('The prebuilt '),
              code([Component.text('morph-bin')]),
              Component.text(' package ($latestVersion-1) is on the '),
              a([Component.text('Weird Brains')], href: weirdBrainsUrl),
              Component.text(' '),
              extLink('TAUR server', taurUrl),
              Component.text(':'),
            ]),
            pre([
              code([Component.text('yay --aururl https://pkg.taur.weirdbrains.com -S morph-bin')]),
            ]),
            h3([Component.text('Nix')]),
            p([Component.text('The flake in the repository packages the release tarball:')]),
            pre([
              code([Component.text('nix run github:WeirdBrains/morph')]),
            ]),
          ]),
          _platform('macos', 'macOS', 'Apple silicon (aarch64), macOS 11 or later. Intel Macs are not supported.', _mac, [
            p([
              Component.text(
                'The app is ad-hoc signed, not notarized, so macOS warns before the first start. ',
              ),
              extLink('How to open it', unsignedDocsUrl),
              Component.text('.'),
            ], classes: 'callout'),
          ]),
          _platform(
            'windows',
            'Windows',
            'x64, Windows 10 21H2 or later, or Windows 11. Uses the WebView2 runtime.',
            _windows,
            [
              p([
                Component.text('The files are not code-signed yet, so SmartScreen asks before the first start. '),
                extLink('How to run it', unsignedDocsUrl),
                Component.text('.'),
              ], classes: 'callout'),
            ],
          ),
          _platform('android', 'Android', 'Sideload the APK. Store and F-Droid builds are planned.', _android, []),
          section(
            [
              h2([Component.text('iOS')]),
              p([
                Component.text(
                  'iOS builds run in CI, but there is no public iOS build yet. TestFlight and the App Store are planned.',
                ),
              ]),
            ],
            classes: 'platform',
            id: 'ios',
          ),
          section(
            [
              h2([Component.text('Build from source')]),
              p([
                Component.text('You need Rust 1.99 or newer, and Flutter 3.50 (Dart 3.14) for the phone app in '),
                code([Component.text('app/')]),
                Component.text('. On Arch, the desktop shell needs these libraries:'),
              ]),
              pre([
                code([
                  Component.text(
                    'sudo pacman -S --needed webkit2gtk-4.1 gtk3 libxkbcommon-x11 libxcb vulkan-icd-loader \\\n'
                    '  fontconfig freetype2 clang cmake pkgconf',
                  ),
                ]),
              ]),
              p([Component.text('Then build and run the desktop shell, with its data in a separate folder:')]),
              pre([
                code([
                  Component.text(
                    'git clone https://github.com/WeirdBrains/morph.git\n'
                    'cd morph\n'
                    'MORPH_HOME=\$(mktemp -d) cargo run -p morph-desktop --release -- example.com',
                  ),
                ]),
              ]),
              p([
                Component.text('On Debian or Ubuntu, the build packages are listed in '),
                code([Component.text('DESKTOP_DEPS')]),
                Component.text(' in the CI workflow. See the '),
                extLink('README', '$githubUrl#build'),
                Component.text(' for the rest.'),
              ]),
            ],
            classes: 'platform',
            id: 'source',
          ),
        ], classes: 'wrap'),
      ], classes: 'band'),
    ]);
  }
}

Component _platform(String id, String name, String about, List<(String, String, String)> files, List<Component> extra) {
  return section(
    [
      h2([Component.text(name)]),
      p([Component.text(about)]),
      ul([
        for (final (file, what, size) in files)
          li([
            a([Component.text(file)], href: assetUrl(file), classes: 'file'),
            span([Component.text('$what · $size')], classes: 'file-meta'),
          ]),
      ], classes: 'files'),
      ...extra,
    ],
    classes: 'platform',
    id: id,
  );
}
