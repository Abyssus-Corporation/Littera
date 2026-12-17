# Changelog

All notable changes to Littera are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/). Until 1.0.0, any release may break things.

## [Unreleased]

### Changed

- Redesigned settings screen: a larger sheet with grouped cards, page descriptions,
  segmented controls and keyboard shortcuts shown as keys. The window behind it is dimmed.

## [0.8.0] - 2026-12-13

### Added

- Writing, replying and forwarding over SMTP, with attachments, signatures, undo send,
  drafts and address suggestions.
- Search with operators, filters, selecting several messages, a context menu, unsubscribe
  and keyboard shortcuts.
- A full settings screen, themes, and Portuguese.
- Sign-in with Google and Microsoft, once client IDs are configured.
- Built-in updater on macOS and Windows: checks GitHub releases, verifies the download and
  offers to restart.

### Changed

- Builds and tests run on GitHub only when a version is tagged.

## [0.7.0] - 2026-12-13

### Added

- Windows: app icon, notification sound and its setting, and `scripts/install-windows.ps1`.
- Windows: a single running copy; opening Littera again brings its window up.
- Continuous integration on macOS and Windows.
- One-line installers for macOS (`curl | sh`) and Windows (`irm | iex`), with checksum
  verification and uninstall, and a workflow that publishes what they download.

### Fixed

- Windows: the login item no longer flashes a console window, and debug builds do not register one.

## [0.6.0] - 2026-12-12

### Added

- Native notifications for new mail, with sender and subject optional; clicking one opens it.
- Background mode: keeps checking with the window closed and starts at login. Off by default.
- Settings panel.
- The system's notification sound, and an app icon on macOS.
- `scripts/bundle-macos.sh`, which builds `Littera.app`.

### Fixed

- Tests no longer read the accounts and mail cache of whoever runs them.

## [0.5.0] - 2026-12-12

### Added

- Server folders (Sent, Drafts, Archive, Spam, Trash and custom ones) and a Starred view.
- On-disk mail cache, so the app opens at once and works offline; removed on sign-out.
- New mail shows up as it arrives, through IMAP IDLE.
- Archive, move to Trash and star buttons.
- Clickable links, with the address shown on hover, and text selection in HTML mail.

### Changed

- The periodic check for mail runs every two minutes, as a fallback to IDLE.

## [0.4.0] - 2026-12-12

### Added

- Sign-in screen and IMAP accounts over TLS; the newest 50 inbox messages of each account.
- Passwords kept in the macOS Keychain or Windows Credential Manager.
- One background thread per account, checking for mail every minute.
- Account switcher at the bottom of the sidebar, with "All accounts", adding and signing out.
- Opening a message marks it as read on the server.
- HTML mail follows the window while resizing and is redrawn without loading again.
- Reading zoom (50% to 300%), remembered between launches, and an expanded reader that covers
  the message list.
- "Load images" button for a message's remote images, which stay blocked until then.
- Wide HTML mail is shrunk to fit the reader, and gradient-coloured text is shown.
- Text input component, refresh button and interface text in an `i18n` module (English).

### Removed

- Sample messages and sample folders.

## [0.3.0] - 2026-12-12

### Changed

- HTML bodies are rendered off the UI thread; the reader shows "Loading…" until the first
  render is ready.
- While resizing, the last rendered body stays on screen and is redrawn once the width settles.
- Dependencies are optimised in development builds.

### Fixed

- Severe lag when resizing or maximising the window with an HTML email open.

## [0.2.0] - 2026-12-12

### Added

- HTML email rendering with [Blitz](https://github.com/DioxusLabs/blitz): no webview and no
  JavaScript. Remote resources are never fetched.
- Sample newsletter message to exercise the renderer.

## [0.1.0] - 2026-12-12

### Added

- GPUI application shell for macOS and Windows.
- Floating sidebar and an inbox panel with message list and reader, using placeholder data.
- Animated opening and closing of the reader and sidebar, with keyboard shortcuts.
- Light (off-white) and dark (graphite) themes that follow the system appearance.
- Native macOS window chrome with traffic lights inside the sidebar.
- Lucide icons.
- GPL-3.0 license.
