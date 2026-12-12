# Changelog

All notable changes to Littera are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/). Until 1.0.0, any release may break things.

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
