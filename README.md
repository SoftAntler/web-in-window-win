<div align="center">
  <img src="assets/icon.png" width="96" height="96" alt="Web in Window Icon" />
  <h1>Web in Window</h1>
  <p><strong>Ultra-lightweight standalone Windows WebView2 floating window written in Rust.</strong></p>
  <p>Open any website, local dev server, chat, or media player in a clean minimal window — Always on Top, opacity control, hidden toolbar mode, and CLI shortcuts in a single tiny <code>.exe</code>.</p>

  <p>
    <a href="https://softantler.github.io/web-in-window-win/"><img src="https://img.shields.io/badge/website-GitHub%20Pages-38bdf8?style=flat-square" alt="Website" /></a>
    <a href="https://github.com/SoftAntler/web-in-window-win/releases"><img src="https://img.shields.io/github/v/release/SoftAntler/web-in-window-win?style=flat-square&color=0ea5e9" alt="Release" /></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-10b981?style=flat-square" alt="MIT License" /></a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-1e293b?style=flat-square" alt="Windows" />
    <img src="https://img.shields.io/badge/language-Rust-f97316?style=flat-square" alt="Rust" />
  </p>

  <br />
  <img src="assets/preview.png" width="720" alt="Web in Window UI Preview" />
</div>

---

## Features / Funkcje

- **Native Windows WebView2 Engine**: Full modern Chromium compatibility (YouTube, Spotify, Twitch, `localhost`, web apps) without bundling Electron or QtWebEngine — under 2 MB standalone `.exe`.
- **Hideable Minimal Bar (`F9`)**: Switch between a sleek 44px dark toolbar and a pure edge-to-edge web view; hover the top-center edge or press `F9` anytime to restore.
- **Always on Top & Opacity Control**: Pin any site above games, code editors, or videos and cycle window translucency (`100%` / `90%` / `80%` / `70%` / `55%`, right-click resets to `100%`).
- **Frameless Floating Mode**: Remove window borders with one click (or `--frameless`) and drag the slim top bar freely.
- **Home Screen, Bookmarks & Persistent Logins**: Save favorite websites and `localhost` ports, view recent URLs, keep cookies/sessions across restarts, and optionally reopen your last page on startup.
- **CLI Flags for Desktop Shortcuts**: Launch dedicated single-site app windows directly from shortcuts or scripts.
- **Bilingual UI (`PL / EN`)**: Auto-detects Windows language with instant in-app switching.

## Keyboard Shortcuts / Skróty klawiszowe

| Shortcut | Action / Akcja |
|---|---|
| `F9` / `Ctrl+Shift+B` | Hide or show top bar / Schowaj lub pokaż pasek |
| `F11` | Toggle fullscreen / Pełny ekran |
| `Ctrl+L` | Show bar & focus URL input / Przejdź do paska adresu |
| `F5` / `Ctrl+R` | Reload page / Odśwież stronę |
| `Alt+Left` / `Alt+Right` | Back / Forward / Wstecz / Dalej |

## CLI Usage / Parametry uruchomienia

Create dedicated Windows shortcuts for your favorite sites or dev servers:

```powershell
web-in-window.exe http://localhost:3000 --ontop --minimal --opacity 90 --width 480 --height 720
```

Available flags:

- `<URL>` or `--url <URL>` — open URL immediately (supports shortcuts like `:3000`, `localhost:5173`, `youtube.com`)
- `--ontop` / `--no-ontop` — pin window above others
- `--minimal` — start with toolbar hidden (`F9` restores)
- `--frameless` — start without native titlebar borders
- `--opacity <30-100>` — set window opacity percentage
- `--width <px>` / `--height <px>` — initial window size
- `--title <text>` — custom window title
- `--home` — force opening the Start / Bookmarks screen

## Download / Pobieranie

Download the latest `web-in-window.exe` and `SHA256SUMS.txt` from the [Releases](https://github.com/SoftAntler/web-in-window-win/releases) page.

Verify the checksum in PowerShell:

```powershell
Get-FileHash .\web-in-window.exe -Algorithm SHA256
```

## Build from Source / Budowanie ze źródeł

Requirements: [Rust](https://rustup.rs/) (`stable-x86_64-pc-windows-msvc`).

```powershell
cargo test
cargo build --release
```

## Code Signing / Podpisywanie certyfikatem

```powershell
.\scripts\sign.ps1
```

For automated trusted signing in GitHub Actions, configure repository secrets `SIGNING_CERT_BASE64` and `SIGNING_CERT_PASSWORD`.

## License

Released under the [MIT License](LICENSE).
