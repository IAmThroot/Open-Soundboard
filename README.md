# Open Soundboard

Built by [IAmThroot](https://github.com/IAmThroot).

A fast, lightweight desktop soundboard for Windows. Map audio clips to global keyboard hotkeys and play them through your speakers, headphones, or a virtual audio cable routed into Discord, Zoom, OBS, or in-game voice chat.

No accounts, no ads, and no telemetry. Everything lives locally on your machine.

---

## Features

- **Global System-Wide Hotkeys**
  Trigger sounds from anywhere—even while tabbed into full-screen games or minimized to the system tray. Supports single keys (`F1`–`F24`, letters, numbers, numpad, arrows, media keys) and chords (e.g. `Ctrl+Alt+1`, `Ctrl+Numpad 5`). Top-row digits and numpad keys can be bound independently on Windows.
- **Custom Boards & Accent Colors**
  Organize sounds into dedicated boards (e.g. *Gaming*, *Memes*, *Alerts*). Search within the active board, pick a per-board accent color, and undo recent edits (up to 20 session snapshots).
- **Compact Sound Cards**
  Circular Play/Stop buttons colored by the active board, duration and volume metadata, drag-to-reorder handles, and `kbd`-style keycap hotkey chips (dashed when unbound).
- **Visual Waveform & Trim Editor**
  Non-destructively trim long clips directly in the app. Inspect the streamed waveform, drag start and end handles, preview the cut, and save.
- **In-App Microphone Recording**
  Record directly from your microphone into 16-bit WAV files added straight to your board. Includes a live input meter, timer, stream-death recovery, 10-minute take cap, dropped-chunk warnings, and a startup watchdog.
- **Device Routing & Master Controls**
  Switch output devices on the fly—route to your headset or a virtual audio cable (like VB-Cable). Footer status shows the actual output device and warns on fallback or disconnect without overwriting your preference. Includes per-sound volume, master volume, and a global Stop All hotkey.
- **Portable `.osboard` Bundles**
  Export and import self-contained `.osboard` bundles (up to 64 MB of audio per board). Imported boards receive fresh IDs and unassigned hotkeys.
- **System Tray, Atomic Saves & Single Instance**
  Optional close-to-tray keeps global hotkeys active in the background. Config writes run atomically on a background thread (`fsync` before rename), and a single-instance lock prevents two windows from overwriting the same config.
- **Opt-In Update Checks & Local Logs**
  No telemetry. Update checks are **off by default** in Settings (with a manual **Check for updates now** button, 24-hour throttle, and persisted banner dismissal). Rotating local logs are stored on disk with zero audio data.
- **Lightweight & Native**
  Written in Rust using `eframe`/`egui`, `rodio`, and `cpal`. Uses minimal resources at idle and starts quickly.

---

## Installation

Open Soundboard runs on **64-bit Windows 10 and Windows 11**.

### Option 1: Windows Installer (Recommended)

1. Download **`OpenSoundboard-Setup-0.1.5.exe`** from the [Releases](https://github.com/IAmThroot/Open-Soundboard/releases) page.
2. Run the installer.
   - **Fresh install:** Installs per-user into `%LOCALAPPDATA%\Programs\Open Soundboard` (no admin rights required). Optionally create a Desktop shortcut.
   - **Upgrade:** Run the new installer over your existing installation. Your boards, settings, and recordings in `%APPDATA%\OpenSoundboard\Open Soundboard` are preserved.
3. Launch Open Soundboard from your Start Menu or Desktop.

### Option 2: Portable ZIP

1. Download **`OpenSoundboard-0.1.5-portable.zip`** from the [Releases](https://github.com/IAmThroot/Open-Soundboard/releases) page.
2. Extract it anywhere (e.g., `Documents` or a USB drive).
3. Run `open-soundboard.exe`.
   - Your config (`config\config.json`), recordings (`data\recordings\`), and logs (`data\logs\`) are still stored per-user under `%APPDATA%\OpenSoundboard\Open Soundboard`, so upgrading by replacing the folder keeps your data intact.

### Verifying Downloads (SHA-256)

Every release attaches **`SHA256SUMS.txt`**. In PowerShell:

```powershell
Get-FileHash -Algorithm SHA256 .\OpenSoundboard-Setup-0.1.5.exe
```

Compare the output hash against `SHA256SUMS.txt`. Because Open Soundboard is an independent unsigned binary, Windows SmartScreen may warn on first launch—click **More info → Run anyway** after verifying the checksum.

---

## Usage Guide

### 1. Adding & Managing Sounds
- Click **Add sound** to pick one or more files, or drag and drop `.mp3`, `.wav`, `.ogg`, `.flac`, `.m4a`, or `.aac` files onto the window.
- Open a tile's **…** menu to adjust per-sound volume, rename, move earlier/later, trim, replace the file, clear the hotkey, or remove the sound. Drag the **⠿** grip onto another tile to reorder.
- Per-sound volume multiplies master volume and applies to both clicks and global hotkeys.
- **Undo** restores recent board edits (up to 20 snapshots per session; audio files on disk are retained).

### 2. Binding Global Hotkeys
- Click a sound's hotkey chip (or **Set stop key** in the footer), then press a key or chord (`F7`, `Ctrl+Shift+D`, `Ctrl+Numpad 5`).
- Press `Esc` to cancel recording. Right-click a bound chip to clear it.
- To disable confirmation dialogs for standalone typing keys, open **Settings** and uncheck **Warn before binding plain typing keys**.

### 3. Routing Audio into Discord / Games / Zoom
1. Install a virtual audio device such as **[VB-Audio Virtual Cable](https://vb-audio.com/Cable/)** (free).
2. Select **`CABLE Input (VB-Audio Virtual Cable)`** as the **Output** device in Open Soundboard.
3. In Discord, Zoom, or your game, set your **Input Device (Microphone)** to **`CABLE Output (VB-Audio Virtual Cable)`**.
4. *(Optional)* To hear your own sounds, enable "Listen to this device" for CABLE Output in Windows Sound Control Panel, or use a mixer like Voicemeeter or SteelSeries Sonar.

### 4. Trimming Audio Clips
- Open a sound tile's **…** menu and choose **Trim sound**.
- Drag the **blue start/end handles** to isolate the segment you want, click **▶ Play** to preview, and click **Save**.

### 5. Recording from your Microphone
- Click **Record** beside the board name, pick your microphone, and click **Start recording**.
- Click **Stop and save**, or **Cancel take** to discard.
- Takes are streamed directly to `%APPDATA%\OpenSoundboard\Open Soundboard\data\recordings\` and capped at 10 minutes. If opening a microphone takes longer than 8 seconds, the attempt is cancelled and Record stays disabled until the driver returns (restart the app if it stays stuck).

### 6. Boards, Colors & Bundles
- Click **+ New board** in the sidebar to create a board.
- Click a board's **…** menu to **Rename / color** or **Delete** it.
- Use **Export board** / **Import board** to share self-contained `.osboard` bundles.

### 7. System Tray & Updates
- Open **Settings** to toggle:
  - **Close the window → hide to the system tray** (left-click the tray icon to restore, right-click to quit).
  - **Warn before binding plain typing keys**.
  - **Check for updates on startup** (off by default; checks at most once every 24 hours).
- Use **Check for updates now** for one-click manual checks, or **Open logs folder** to inspect local diagnostic logs.

---

## Troubleshooting

- **Hotkey won't trigger or shows ⚠:** Another program already owns that key, or a game is running as Administrator. Pick another key, or launch Open Soundboard as Administrator.
- **Numpad keys & `Shift`:** Top-row digits and numpad keys (`Numpad 0`–`Numpad 9`, `Numpad +`, `Numpad -`, `Numpad /`, `Numpad .`) can be bound separately on Windows. Holding `Shift` temporarily inverts NumLock on Windows (`Shift + Numpad 5` sends `VK_CLEAR`), so `Ctrl+Numpad` and `Alt+Numpad` are more reliable. `global-hotkey` maps `Numpad Enter` to `VK_RETURN` (same as main `Enter`), and `egui-winit` does not emit `Numpad *`.
- **Audio device unavailable:** Check the output status in the footer, reconnect the device, and click **↻** to refresh and reopen it.
- **Missing audio file:** Click the red **!** circle or **Find Again** on the tile to re-link the moved file.
- **Microphone won't open:** Check Windows microphone privacy permissions and make sure no other app has exclusive access.
- **Diagnostic logs:** Open **Settings → Open logs folder** to view `open-soundboard.log` (rotated at 1 MB, up to 3 files, local only, no audio data).

---

## Limits & Platform Notes

- **Supported Formats:** MP3, WAV, OGG (Vorbis), FLAC, and common AAC/M4A containers.
- **Limits:** Up to **50 boards**, **150 sounds per board**, **64-character** board names, **256-character** sound names, **10-minute** microphone takes, and **64 MB** of audio (256 MB encoded) per `.osboard` bundle.
- **Platform Scope:** The core audio engine and UI are cross-platform Rust, but global hotkeys (`RegisterHotKey`), numpad physical-key disambiguation, and the system tray icon are tailored for **Windows**.

---

## Building from Source

Requires Rust 1.95 or newer.

```bash
git clone https://github.com/IAmThroot/Open-Soundboard.git
cd Open-Soundboard

cargo test --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo run --release
```

To compile the Windows installer locally with [Inno Setup 6](https://jrsoftware.org/isdl.php):

```powershell
cargo build --locked --release
iscc /DMyAppVersion=0.1.5 packaging\installer.iss
```

---

## License

This project is licensed under the [MIT License](LICENSE).
