<div align="center">

# Xure

**Ultra-lightweight native Rust Dynamic Island notch, Liquid Glass widgets, YouTube Music-synced karaoke lyrics, Living Notch mascot, offline OCR, and Control Center for Windows 10/11.**

[![Platform](https://img.shields.io/badge/Windows-10%20%2F%2011-0078D6?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/Apexures/xure/releases/latest)
[![Built with Rust](https://img.shields.io/badge/Rust-Native%20Win32%20%2B%20D2D-F74C00?style=for-the-badge&logo=rust&logoColor=white)](https://github.com/Apexures/xure)
[![Portable](https://img.shields.io/badge/Portable-~1.25%20MB%20Single%20EXE-2EA043?style=for-the-badge)](https://github.com/Apexures/xure/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue?style=for-the-badge)](LICENSE)

[**Download Xure.exe (Latest Release)**](https://github.com/Apexures/xure/releases/latest) · [Screenshots](#-screenshots) · [Features](#-features) · [Cara Pasang](#-cara-pasang-install) · [Cara Tutup](#-cara-menutup-aplikasi) · [Cara Hapus](#-cara-hapus-uninstall)

<br/>

<img src="assets/screenshots/collapsed-karaoke.png" alt="Xure Collapsed Floating Island with Live Karaoke Lyrics and Living Notch Mascot" width="760"/>

<br/>

<img src="assets/screenshots/media-lyrics.png" alt="Xure Media Player with Spinning Vinyl, Word-by-Word Karaoke Lyrics, and 12-Band WASAPI Spectrum" width="760"/>

</div>

---

## Why Xure?

Built with pure **Rust + Win32 + Direct3D 11 + Direct2D + DirectWrite + DirectComposition + WinRT + WASAPI + Media Foundation** — **zero Electron, zero WebView2, zero external DLLs, zero API keys, zero accounts, and zero telemetry**.

- **~1.25 MB single portable `.exe`** — runs directly without an installer or Administrator privileges.
- **0% idle CPU & ~2–5 MB idle RAM** — sleeps on `GetMessageW` when idle, locks to native hardware VSync (`60–165Hz`) only while animating, and trims working-set memory automatically.
- **100% Free & Bilingual** — full **Bahasa Indonesia** and **English** UI with zero paid services.

---

## 📸 Screenshots

<table>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/widgets.png" alt="Widgets Tab with 6-Hour Weather Curve, Prayer Times, and System Monitor"/><br/>
      <sub><b>Widgets</b> — 6-hour glowing weather curve, offline Prayer Times, CPU/RAM/Net & Battery</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/focus.png" alt="Focus Tab with Tasks, Calendar, Pomodoro, and Ambient Rain Synth"/><br/>
      <sub><b>Focus</b> — Todo list, hydration tracker, month calendar, Pomodoro & offline ambient synth</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/control-center.png" alt="Control Center with Audio Output Switcher, Per-App Mixer, Brightness, OCR, Snip, and Color Loupe"/><br/>
      <sub><b>Control Center</b> — Audio switcher, per-app mixer, brightness/dimmer, Wi-Fi/BT, OCR, Snip & Loupe</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/spotlight.png" alt="Quick Tab Spotlight Launcher and Commands"/><br/>
      <sub><b>Quick Tab</b> — App launcher, <code>&gt;</code> commands, offline calculator, free translate & currency</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/media-cassette.png" alt="Cassette Deck Player Skin with Sound Jelly Visualizer"/><br/>
      <sub><b>Cassette Deck &amp; Sound Jelly</b> — Animated reels synced to track progress with reactive visualizer</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/media-holocd.png" alt="Holo CD Player Skin with Radial Halo Visualizer"/><br/>
      <sub><b>Holo CD &amp; Radial Halo</b> — Rainbow sheen disc with circular audio halo</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/theme-crt-dotmatrix.png" alt="CRT Phosphor Theme with Dot Matrix Silhouette and Scanlines"/><br/>
      <sub><b>CRT Green + Dot Matrix</b> — Retro phosphor palette with scanline overlay</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/theme-matte-paper.png" alt="Matte Paper Minimal Theme"/><br/>
      <sub><b>Matte Paper</b> — Warm high-readability editorial light surface</sub>
    </td>
  </tr>
  <tr>
    <td colspan="2" align="center">
      <img src="assets/screenshots/settings.png" alt="Settings Appearance with 7 Silhouettes, 11 Themes, Live Preview, and Accent Picker" width="680"/><br/>
      <sub><b>Settings — Appearance</b> — Live preview, 7 silhouettes, 11 themes, searchable 8-section sidebar, presets &amp; JSON export/import</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" align="center">
      <img src="assets/screenshots/settings-motion.png" alt="Settings Motion Section with Spring Presets, Ripples, Particles, and Performance Guard"/><br/>
      <sub><b>Settings — Motion</b> — Spring physics, squash &amp; stretch, ripples, particles &amp; Performance Guard</sub>
    </td>
    <td width="50%" align="center">
      <img src="assets/screenshots/settings-media.png" alt="Settings Media Section with Player Skins, Visualizers, Scrubber, and Lyrics Controls"/><br/>
      <sub><b>Settings — Media</b> — Player skins, dual visualizers, waveform scrubber &amp; karaoke options</sub>
    </td>
  </tr>
</table>

---

## ✨ Features

### Liquid Glass, Shaders, Silhouettes & Living Mascot
- **7 Silhouettes**: *Classic Notch*, *Floating Island*, *Cyber HUD*, *Minimal Edge*, *Stealth Hairline*, *Dot Matrix*, and *Cassette Frame* — plus **Split Dual-Pill Island** with true **Direct2D GPU Gooey Metaball** bridge (`GaussianBlur` + `ColorMatrix` alpha threshold).
- **11 Themes**: *Auto Windows*, *Liquid Glass* (wallpaper blur or opt-in **Live Refraction Lensing** with DRM fallback), *Obsidian OLED*, *Crystal Light*, *Midnight Nord*, *Catppuccin Mocha*, *Warm Titanium*, *Cyber Neon*, *CRT Green* (with scanlines), *Matte Paper*, and *Nothing Mono*.
- **Full Motion & FX Suite (100% Tunable in Settings)**: Spring presets (*Calm/Balanced/Snappy/Bouncy*), Velocity **Squash & Stretch**, cursor-tracking **Specular Sheen & Micro-Parallax**, click/bass **Shockwave Ripples**, milestone **Particle Bursts**, **Dock-Style Tab Magnification**, **Audio-Reactive Living Border**, **Circadian Tint & Weather Particles**, **Top-Edge Mini Ambilight**, and **Magnetic Drag-to-Reposition**.
- **Living Notch Mascot & Companion**: Expressive cursor-tracking eyes fused into the notch glass, **Bongo Cat keystroke rhythm** (count-only, zero keylogging), **Tamagotchi XP & unlockable hats**, **Drag-to-Feed hungry mouth**, **Peek-a-Boo**, and **Context-Aware App Mood** (coding / call / late night).
- **Tab-Friendly Ergonomics & Settings Everything (`780×650`, 8 Sections)**:
  - Searchable 8-section Settings (`Ctrl+F`) with Drag Sliders, **6 built-in profiles** (`balanced`, `cinematic`, `minimal`, `performance`, `gaming`, `stream`), 2 custom slots, Export/Import/Reset JSON, **Performance Guard** (Battery Saver & Fullscreen auto-throttle), custom visible tabs, and idle right-slot picker.
  - Configurable **Size** (`Small 28px` / `Medium 36px` / `Large 44px`), **Position** (`Left` / `Center` / `Right`), **Auto-Hide Slim 5px Top Strip**, **Smart 180ms Hover Delay**, and **Ghost Click-Through** (`Alt` / Right-Click).

### Synced Karaoke Lyrics, Skins & Audio
- **Dual-Engine Timed Lyrics (Zero API Keys)**: Fetches official millisecond-timed lyrics from **YouTube Music** with automatic **LRCLIB** fallback, **Kinetic Word-Pop**, depth fade, optional cached **Dual-Language sub-line**, global offset slider, click-to-seek, MV intro sync (`MV -Xs`), and draggable **Floating Desktop Karaoke**.
- **4 Player Skins & 5 Visualizers**: Switch between *Cover*, *Vinyl*, ***Cassette Deck*** (reels shift with track progress + bass shake), and ***Holo CD*** (rainbow sheen), plus independent collapsed/expanded visualizers (*Off, Bars, Sound Jelly, Radial Halo, Mirrored Wave, Analog VU*) and a **Waveform Progress Scrubber** with hover timestamps.

### Productivity, Live Activities & Control Center
- **Widgets & Live Activities**: 6-hour Bezier weather curve (MET Norway), offline Prayer Times + chime, CPU/RAM/Net sparkline, Battery/BT alerts, **USB/Hardware Plug-in HUD** (`WM_DEVICECHANGE`), **Local AI Coding Agent Status** (`agent-status.json` approval flow), **Notch Teleprompter** (auto-prompt on cam), **20-20-20 Eye-Break & Breathing Guide**, **Download Progress Watcher**, **Notification Mirror** (fallback-safe on portable EXE), Quick Timers, World Clock, Moon Phase, and Event Countdown.
- **Focus & 8-Channel Ambient Mixer**: Todo list, hydration tracker, month calendar, Pomodoro timer, and zero-asset procedural `waveOut` mixer (**Rain, Brown, Pink, Ocean, Fireplace, Wind, Crickets, Vinyl**).
- **File Shelf, Clipboard, Sound & Dev Tools**: Two-way OLE drag-and-drop File Shelf, async **ZIP**, **JPG/PNG Converter**, **1-Click SHA-256 checksum (`#`)**, optional **Shake-Cursor-to-Summon**, Rich Clipboard History, Quick Note, offline **QR Code**, offline **Mechanical Keyboard Synth** (*Thocky/Creamy/Typewriter/Soft*), opt-in **Keystroke Presenter OSD**, and inner-screen **Window Switcher (`>win`)**.
- **Quick Tab (`Cepat` / `Quick`)**: Mini Spotlight app launcher, `>` commands, offline scientific calculator, free instant **Translate**, and live **Currency Converter**.
- **Control Center Pro**: 1-click **Audio Output Switcher**, **Per-App Volume Mixer**, **Power Plan Switcher**, night **Extra Screen Dimmer**, Wi-Fi/Bluetooth toggles, Keep-Awake, **Webcam Mirror**, **Smart Offline OCR**, **Screen Snip** with **Pin to Screen (`P`)**, and **11×11 Color Picker Loupe** with live **WCAG AA/AAA Contrast & Palette Harmonies**.

---

## 📦 Cara Pasang (Install)

**Gampang banget — tanpa install, tinggal download dan klik!**

1. Klik tombol [**Download Xure.exe**](https://github.com/Apexures/xure/releases/latest) di halaman Releases.
2. Simpan file `Xure.exe` di folder mana saja (misalnya di `Documents` atau `Desktop`).
3. **Klik 2x `Xure.exe`** — Xure langsung muncul di bagian atas layar!

> **Muncul pop-up biru Windows ("Windows protected your PC")?**
> Tenang, itu wajar untuk aplikasi gratis/open-source baru. Cukup klik **More info** (Info selengkapnya) → klik **Run anyway** (Tetap jalankan).

> **Ingin otomatis nyala saat laptop hidup?**
> Buka ikon **Pengaturan (⚙️)** di Notch → **Perilaku** → nyalakan **Mulai bersama Windows**.

<details>
<summary><b>Untuk Developer: Build sendiri dari source code</b></summary>

Pastikan [Rust](https://rustup.rs/) sudah terpasang di Windows 10/11:

```powershell
git clone https://github.com/Apexures/xure.git
cd xure
cargo test
cargo build --release
.\target\release\xure.exe
```

</details>

---

## ❌ Cara Menutup Aplikasi

Karena Xure berjalan di latar belakang, menutup jendela **Pengaturan** (`×`) atau melipat Notch tidak akan mematikan aplikasi. Untuk **keluar sepenuhnya dari Xure**:

1. Lihat pojok kanan bawah taskbar Windows (**System Tray**). *(Kalau tidak langsung terlihat, klik ikon panah **`^`** / **Show hidden icons**).*
2. Cari ikon **Xure** (kotak gelap dengan huruf **X** biru).
3. **Klik kanan** ikon tersebut → pilih **Keluar dari Xure** (*Quit Xure*).

> **Tips:** Kalau hanya ingin **melipat tampilan Notch** (bukan menutup aplikasi), cukup klik di luar area Notch atau tekan `Ctrl + Alt + N`.

---

## 🗑️ Cara Hapus (Uninstall)

Tidak perlu lewat Control Panel — cukup 3 langkah:

1. **Tutup Xure** lewat **System Tray** di pojok kanan bawah layar (klik kanan ikon **Xure** → **Keluar dari Xure**). *(Jika sebelumnya menyalakan "Mulai bersama Windows", matikan dulu di Pengaturan sebelum keluar.)*
2. **Hapus file `Xure.exe`** yang kamu download tadi.
3. *(Opsional — hapus sisa pengaturan)*: Tekan `Win + R`, ketik `%LOCALAPPDATA%`, lalu hapus folder **`Xure`**.

<details>
<summary><b>Opsional: Hapus otomatis via PowerShell</b></summary>

```powershell
Stop-Process -Name Xure -Force -ErrorAction SilentlyContinue
Remove-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run" -Name "Xure" -ErrorAction SilentlyContinue
Remove-Item -Recurse -Force "$env:LOCALAPPDATA\Xure" -ErrorAction SilentlyContinue
```

Setelah itu tinggal hapus file `Xure.exe`.

</details>

---

## ⌨️ Shortcuts, Gestures & Commands

### Global Hotkeys

| Shortcut | Action |
|---|---|
| `Ctrl + Alt + N` | Toggle / open Xure Notch |
| `Ctrl + Alt + Space` | Open Quick Search / Calculator / Translate / Currency |
| `Ctrl + Alt + O` | Launch Smart Offline OCR |
| `Ctrl + Alt + S` | Launch Screen Snip (press `P` to Pin to Screen) |
| `Ctrl + Alt + C` | Launch 11×11 Color Picker Loupe (`Tab` cycles format, WCAG & harmony swatches) |
| `Ctrl + Alt + H` | Toggle Boss-Key Privacy Mask (hides lyrics, todo, clipboard & notes) |

### Mouse Gestures (on Collapsed Notch)

| Gesture | Action |
|---|---|
| **Hover / Click** | Expand Notch smoothly (180ms anti-accidental hover delay) |
| **Right-Click** or hold **`Alt`** | Instant Ghost Click-Through to browser tabs underneath |
| **Mouse Wheel** | Adjust system volume (with live HUD) |
| **`Shift` + Mouse Wheel** | Adjust monitor brightness (DDC/CI + WMI) |
| **Drag & Drop Files** | Auto-expands dropzone into File Shelf |

### Quick `>` Commands (`Ctrl + Alt + Space`)

`>awake` · `>island` · `>notch` · `>cyber` · `>edge` · `>stealth` · `>dotmatrix` · `>cassette` · `>liquid` · `>obsidian` · `>nord` · `>mocha` · `>titanium` · `>neon` · `>crt` · `>paper` · `>nothing` · `>light` · `>profile <name>` · `>privacy` · `>prompter` · `>eyebreak` · `>win` · `>ocr` · `>snip` · `>color` · `>mirror` · `>settings` · `>lock` · `>sleep`

---

## 🔒 Network & Privacy

Xure collects **zero analytics, zero crash telemetry, and requires zero accounts or API keys**. All settings, tasks, quick notes, color swatches, and shelf references are stored locally under `%LOCALAPPDATA%\Xure\`.

Optional online features connect directly from your PC to public endpoints:
- **Synced Lyrics** (`music.youtube.com`, `lrclib.net`): Enabled by default (`Auto Lyrics` in *Settings → Behavior*). Sends the active Windows SMTC track title & artist to fetch timed lyrics. Disable **Auto Lyrics** if you prefer zero automatic lookups.
- **Weather** (`api.met.no`): Sends your chosen city's latitude/longitude to MET Norway for the current forecast & 6-hour curve.
- **Free Translate** (`translate.googleapis.com`): Only called when you explicitly submit text in *Quick → Translate*.
- **Currency Rates** (`open.er-api.com`, `api.frankfurter.app`): Fetches public daily exchange-rate tables with no personal data attached.

All other features — **OCR, Calculator, Prayer Times, Calendar, QR Code generator, Ambient Sound synth, Webcam Mirror, Screen Snip, Color Picker, File ZIP/Image Converter, and Audio Mixer** — work **100% offline**.

---

## 📄 License

Licensed under the [MIT License](LICENSE).
