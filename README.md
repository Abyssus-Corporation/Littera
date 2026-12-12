<div align="center">

# ✉️ Littera

> Email, minus the browser.

> A native email client for macOS and Windows, written in Rust — HTML mail rendered without a webview, without JavaScript and without phoning home.

<img alt="language" src="https://img.shields.io/badge/language-Rust-8a6d3b?style=for-the-badge&labelColor=1a1b26&logo=rust&logoColor=white" />
<img alt="ui" src="https://img.shields.io/badge/ui-GPUI-8a6d3b?style=for-the-badge&labelColor=1a1b26" />
<img alt="html" src="https://img.shields.io/badge/html-Blitz-8a6d3b?style=for-the-badge&labelColor=1a1b26" />
<img alt="platforms" src="https://img.shields.io/badge/platforms-macOS%20%7C%20Windows-8a6d3b?style=for-the-badge&labelColor=1a1b26" />
<img alt="version" src="https://img.shields.io/badge/version-0.3.0-8a6d3b?style=for-the-badge&labelColor=1a1b26" />
<img alt="license" src="https://img.shields.io/badge/license-GPL--3.0-8a6d3b?style=for-the-badge&labelColor=1a1b26" />

</div>

---

## 📌 Overview

**Littera** (Latin for *letter*) is a desktop email client built on [GPUI](https://gpui.rs), with no web stack underneath.

> [!IMPORTANT]
> Littera is at an early stage. The interface works, but there is **no account support yet**: every message you see is sample data.

---

## ⚙️ Architecture

The interface, the mail domain and the HTML renderer are kept apart:

```text
app        startup, window, key bindings, native chrome
      │
      ▼
ui         theme ─ generic components ─ mail views
      │
      ├──────────────► mail    plain message models (IMAP/SMTP to come)
      │
      └──────────────► html    HTML → bitmap, independent of the UI toolkit
                               Blitz (layout) + Vello CPU (paint)
```

Generic components know nothing about email, and the renderer knows nothing about GPUI.

---

## ✨ What it does today

- **Native interface** — floating sidebar and an inbox with the reader beside the message list.
- **HTML mail without a webview** — tables, floats and inline styles rendered by Blitz.
- **Private by default** — scripts never run and remote resources are never fetched, tracking pixels included.
- **Light and dark** — off-white and graphite themes that follow the system.
- **At home on macOS** — traffic lights inside the sidebar and native window corners.
- **Smooth resizing** — HTML is rendered off the UI thread.

---

## ⌨️ Shortcuts

| Action | macOS | Windows |
| --- | --- | --- |
| Show or hide the sidebar | `⌘ B` | `Ctrl B` |
| Close the open message | `Esc` | `Esc` |

---

## 🚧 Known limitations

- HTML mail is drawn as an image: links cannot be clicked and text cannot be selected.
- Remote images are not shown.
- Very long HTML messages are cut off.
- Search and most toolbar buttons are visual only.
- Windows support has not been tested yet.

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
│   ├── mail/             Message models and sample data
│   ├── html/             HTML email renderer
│   ├── accounts/         Planned
│   ├── storage/          Planned
│   └── config/           Planned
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
```

The first build takes a few minutes.

---

## 🎯 Roadmap

- [x] Application shell, themes and animations
- [x] HTML email rendering
- [ ] Text input (search and account setup)
- [ ] Data layer between the interface and mail sources
- [ ] Accounts and IMAP
- [ ] Sending over SMTP
- [ ] Local storage and offline cache
- [ ] Clickable links, text selection and opt-in remote images
- [ ] Windows testing and builds

---

## 📄 License

Littera is released under the [GNU General Public License v3.0](LICENSE).
