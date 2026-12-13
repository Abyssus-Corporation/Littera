<div align="center">

# ✉️ Littera

> Email, minus the browser.

> A native email client for macOS and Windows, written in Rust — HTML mail rendered without a webview, without JavaScript and without phoning home.

<img alt="language" src="https://img.shields.io/badge/language-Rust-8a6d3b?style=for-the-badge&labelColor=1a1b26&logo=rust&logoColor=white" />
<img alt="ui" src="https://img.shields.io/badge/ui-GPUI-8a6d3b?style=for-the-badge&labelColor=1a1b26" />
<img alt="html" src="https://img.shields.io/badge/html-Blitz-8a6d3b?style=for-the-badge&labelColor=1a1b26" />
<img alt="platforms" src="https://img.shields.io/badge/platforms-macOS%20%7C%20Windows-8a6d3b?style=for-the-badge&labelColor=1a1b26" />
<img alt="version" src="https://img.shields.io/badge/version-0.7.0-8a6d3b?style=for-the-badge&labelColor=1a1b26" />
<img alt="license" src="https://img.shields.io/badge/license-GPL--3.0-8a6d3b?style=for-the-badge&labelColor=1a1b26" />

</div>

---

## 📌 Overview

**Littera** (Latin for *letter*) is a desktop email client built on [GPUI](https://gpui.rs), with no web stack underneath.

> [!IMPORTANT]
> Littera is at an early stage. It signs in over IMAP and reads and organises mail, but it **cannot send mail** yet, and it has not been tried against many providers.

---

## ⚙️ Architecture

The interface, the mail domain and the HTML renderer are kept apart:

```text
app        startup, window, key bindings, native chrome
      │
      ▼
ui         theme ─ generic components ─ mail views
      │
      ├──► state     accounts and inboxes, as the views see them
      │       │
      │       ├──► mail      models, IMAP, MIME parser, one thread per account
      │       └──► accounts  settings on disk, passwords in the OS keychain
      │
      └──────────────► html    HTML → bitmap, independent of the UI toolkit
                               Blitz (layout) + Vello CPU (paint)
```

Generic components know nothing about email, and the renderer knows nothing about GPUI.

---

## ✨ What it does today

- **IMAP accounts** — several at once or one at a time, over TLS only, with passwords in the system keychain.
- **Real folders** — Sent, Drafts, Archive, Spam, Trash and your own, as the server lists them.
- **Instant and offline** — the newest messages of each folder opened are cached on disk.
- **New mail as it arrives** — IMAP IDLE on the inbox, with a periodic check as a fallback.
- **Notifications** — native ones for new mail, optionally with the app closed (see below).
- **Organise** — archive, move to Trash and star, all reflected on the server.
- **Links and selection** — the address shows on hover; only web, mail and phone links open.
- **Native interface** — floating sidebar and an inbox with the reader beside the message list.
- **HTML mail without a webview** — tables, floats and inline styles rendered by Blitz.
- **Private by default** — scripts never run, and remote images (tracking pixels included) are only fetched when you ask.
- **Light and dark** — off-white and graphite themes that follow the system.
- **At home on macOS** — traffic lights inside the sidebar and native window corners.
- **Smooth resizing** — HTML is rendered off the UI thread.

---

## ⌨️ Shortcuts

| Action | macOS | Windows |
| --- | --- | --- |
| Show or hide the sidebar | `⌘ B` | `Ctrl B` |
| Close the open message | `Esc` | `Esc` |
| Zoom in / out / reset | `⌘ +` `⌘ -` `⌘ 0` | `Ctrl +` `Ctrl -` `Ctrl 0` |
| Expand the reader over the list | `⌘ ⇧ F` | `Ctrl Shift F` |
| Copy the selected text | `⌘ C` | `Ctrl C` |
| Quit (keeps checking mail if background is on) | `⌘ Q` | `Ctrl Q` |

---

## 📦 Install

**macOS**

```sh
curl -fsSL https://raw.githubusercontent.com/Abyssus-Corporation/Littera/main/scripts/install.sh | sh
```

**Windows** (PowerShell)

```powershell
irm https://raw.githubusercontent.com/Abyssus-Corporation/Littera/main/scripts/install.ps1 | iex
```

Both download the latest release, check it against its SHA-256 and install for your user, without
administrator rights. Running the same line again updates. To uninstall, keeping your accounts and
cached mail:

```sh
curl -fsSL https://raw.githubusercontent.com/Abyssus-Corporation/Littera/main/scripts/install.sh | sh -s -- --uninstall
```

```powershell
& ([scriptblock]::Create((irm https://raw.githubusercontent.com/Abyssus-Corporation/Littera/main/scripts/install.ps1))) -Uninstall
```

---

## 🔔 Notifications and background

Both are set in **Settings**, in the account menu. Running in the background is off by default:
turning it on adds a login item (a LaunchAgent on macOS, a `Run` registry value on Windows), and
closing or quitting then only closes the window. **Quit Littera** in Settings stops it for real.

On macOS both need the app bundle:

```sh
./scripts/bundle-macos.sh
open target/Littera.app
```

Copy it to `/Applications` before turning background mode on, so the login item keeps pointing at it.
The bundle is only signed ad hoc, so macOS asks for keychain access again after each rebuild.

On Windows, install a release build for the current user, with a Start menu shortcut:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\install-windows.ps1
```

Background mode is only offered in release builds. Opening Littera again while it runs in the
background brings its window back.

---

## 🚧 Known limitations

- Only password sign-in: no OAuth, so Microsoft accounts do not work. Gmail and iCloud need an app password.
- Only the newest 50 messages of each folder. Starred shows the starred ones among the inbox's.
- The cache is not encrypted: it relies on your user account's file permissions.
- Archiving, deleting and starring need a connection; nothing is queued while offline.
- Nothing is deleted for good: there is no way to empty the Trash yet.
- Text selection works in HTML mail only; plain-text mail has clickable links.
- Notifications cover the inbox only, and only while the app or its background process is running.
- Loading remote images fetches all of them, including any tracking pixel.
- Very long HTML messages are cut off.
- Search, compose, reply and forward are visual only.
- The Windows version compiles but has not been tried on a real Windows machine yet.

---

## 🗺️ Project structure

```text
Littera/
├── src/
│   ├── app/              Startup, window options, key bindings
│   │   └── platform/     Native tweaks per operating system
│   ├── ui/
│   │   ├── theme/        Colour and metric tokens
│   │   ├── components/   Reusable widgets
│   │   └── views/        Sidebar, message list, reader
│   ├── state/            Shared application state
│   ├── mail/             Models, IMAP, parser, background engine
│   ├── accounts/         Account list and keychain
│   ├── notifications/    What to announce and when
│   ├── config/           Where files live on each system
│   ├── i18n/             Interface text
│   ├── html/             HTML email renderer
│   └── storage/          Mail cache
│
├── CHANGELOG.md
└── Cargo.toml
```

---

## 🧪 Development

### Prerequisites

| Component | Requirement |
| --- | --- |
| Rust | latest stable, `1.100` or newer |
| macOS | Xcode |
| Windows | Visual Studio Build Tools with the C++ workload |

```sh
rustup update stable
git clone https://github.com/Abyssus-Corporation/Littera.git
cd Littera
```

### Commands

```sh
cargo run              # Debug build (dependencies are optimised)
cargo run --release    # Release build
cargo test             # Protocol, cache, renderer, formatting and sign-in form tests
```

The first build takes a few minutes.

---

## 🎯 Roadmap

- [x] Application shell, themes and animations
- [x] HTML email rendering
- [x] Text input and account setup
- [x] Data layer between the interface and mail sources
- [x] Accounts and IMAP
- [ ] OAuth sign-in
- [x] Folders, archive, delete and star
- [ ] Search
- [ ] Sending over SMTP
- [x] Local storage and offline cache
- [x] Clickable links, text selection and opt-in remote images
- [x] Windows builds
- [ ] Testing on real Windows

---

## 📄 License

Littera is released under the [GNU General Public License v3.0](LICENSE).
