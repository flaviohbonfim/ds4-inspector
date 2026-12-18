<p align="center">
  <img src="docs/assets/icon.png" alt="DS4 Inspector Icon" width="128" height="128" />
</p>

<h1 align="center">DS4 Inspector</h1>

<p align="center">
  <strong>English</strong> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  Native macOS utility built in <strong>Rust + CPUI</strong> to monitor <strong>DualShock 4</strong> battery, charging ETA, sticks, buttons, touchpad, IMU sensors, RGB light bar, and rumble over Bluetooth or USB.
</p>

<p align="center">
  <a href="https://flaviohbonfim.github.io/ds4-inspector/">
    <img src="https://img.shields.io/badge/Website-GitHub%20Pages-256FE5?style=flat-square&logo=github" alt="Website" />
  </a>
  <a href="https://github.com/flaviohbonfim/ds4-inspector/releases/latest">
    <img src="https://img.shields.io/github/v/release/flaviohbonfim/ds4-inspector?style=flat-square&color=4ADE80&label=Release" alt="Latest Release" />
  </a>
  <img src="https://img.shields.io/badge/macOS-13%2B%20(Apple%20Silicon)-11151C?style=flat-square&logo=apple" alt="macOS" />
  <img src="https://img.shields.io/badge/Rust-2024%20edition-orange?style=flat-square&logo=rust" alt="Rust" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-blue?style=flat-square" alt="MIT License" />
  </a>
</p>

---

## Screenshots

<p align="center">
  <img src="docs/assets/screenshot-charging.jpg" alt="DS4 Inspector charging over USB cable" width="100%" />
  <br />
  <sub><em>Frameless dark UI — DualShock 4 V2 connected via Bluetooth with USB charging cable attached.</em></sub>
</p>

<p align="center">
  <img src="docs/assets/screenshot-wireless.jpg" alt="DS4 Inspector running on battery" width="100%" />
  <br />
  <sub><em>Live wireless telemetry (~65 Hz), analog sticks, face buttons, and 2-finger touchpad.</em></sub>
</p>

---

## Features

- **Real battery & charging status on macOS:** reads the DualShock 4 extended HID report directly even when macOS hides battery info in Bluetooth settings. Uses the official Linux kernel `hid-playstation.c` mapping (`0..=9` → 10% bucket midpoint, `10`/`11` → `100%`, `14`/`15` → charge error).
- **Charging ETA estimator:** starts with a typical DualShock 4 baseline (~12 min per 10% step) and automatically calibrates to the measured charge rate once the battery steps up during a session.
- **100% full-charge notification:** sends a native macOS notification once per charge cycle when charging completes (level `11`, or optionally level `10/10`), with a **Test notification** button in Settings.
- **Multi-language UI:** **English** (default), **Português (BR)**, and **Español** — switch live in **Settings** with automatic persistence.
- **Native Rust HID (`hidapi` / `IOKit`):** opens the controller in shared mode (never blocks games or Steam), validates Bluetooth **CRC-32**, and falls back to `DS4Tool` automatically if native HID cannot open the device.
- **Complete diagnostics:**
  - **Overview:** battery, charging ETA, USB cable, headphones/mic jack, telemetry (`Hz`, packets, CRC errors), `L2`/`R2` triggers, `L3`/`R3` sticks with deadzone ring and drift detection, D-pad, face/system buttons, and 2-finger touchpad.
  - **Sensors (IMU):** live gyroscope (`pitch`, `yaw`, `roll`), accelerometer (`X`, `Y`, `Z` in raw & `g`), tilt horizon, and report counters.
  - **Tests:** RGB light bar (presets, sliders, flash) and dual rumble motors (heavy/light, timed pulses, continuous, stop).
  - **Device:** `VID`/`PID`, firmware, serial/MAC, transport, active backend, and connection log.
  - **Settings:** language, dark/light theme, full-charge notifications, and persistent config file.
- **Minimal frameless window:** custom draggable title bar with a single close button and custom macOS icon.

---

## Download & Install (macOS)

1. Open the [**official website**](https://flaviohbonfim.github.io/ds4-inspector/) or [**GitHub Releases**](https://github.com/flaviohbonfim/ds4-inspector/releases/latest).
2. Download `DS4-Inspector-<version>-macos-arm64.dmg` (or `.zip`).
3. Drag **`DS4 Inspector.app`** into **Applications (`/Applications`)**.

### Unlocking the unsigned app (macOS Gatekeeper)

Because **DS4 Inspector** is a free open-source app **without a paid Apple Developer certificate** (ad-hoc signed only), macOS Gatekeeper may block it on first launch.

You can allow it in **two ways**:

#### Option 1 — Terminal (fastest)

After moving the app to `/Applications`, run:

```bash
xattr -dr com.apple.quarantine "/Applications/DS4 Inspector.app"
open "/Applications/DS4 Inspector.app"
```

*(If you kept it in `Downloads` or `Desktop`, adjust the path accordingly.)*

#### Option 2 — System Settings

1. Double-click **`DS4 Inspector.app`**. When macOS displays the warning, click **OK** / **Done** (do not move it to Trash).
2. Open **System Settings** → **Privacy & Security**.
3. Scroll down to the **Security** section.
4. Click **Open Anyway** next to the `DS4 Inspector.app` message.
5. Confirm with your password or Touch ID and click **Open**.

> **Older macOS tip:** hold `Control` + click the app → **Open** → **Open**.

---

## Build from Source

### Requirements

- **macOS 13+** (Apple Silicon or Intel)
- **Xcode Command Line Tools** (`xcode-select --install`)
- **Rust 1.89+** (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)

### Commands

```bash
git clone https://github.com/flaviohbonfim/ds4-inspector.git
cd ds4-inspector

# Run unit tests
cargo test

# Quick terminal probe (with DualShock 4 connected)
cargo run -- --probe

# Build and launch release app
cargo build --release
./target/release/ds4-inspector
```

### Package `.app`, `.dmg`, and `.zip` locally

```bash
./scripts/package-macos.sh
```

Artifacts are saved under `dist/`:
- `DS4 Inspector.app`
- `DS4-Inspector-<version>-macos-arm64.dmg` (+ `.sha256`)
- `DS4-Inspector-<version>-macos-arm64.zip` (+ `.sha256`)

---

## Project Structure

```text
ds4-inspector/
├── crates/
│   ├── core/        # DS4 USB/BT protocol + CRC-32, native HID, DS4Tool fallback, ETA & diagnostics
│   ├── ui/          # CPUI 0.4 UI, custom title bar, i18n (locales/*.json), Settings & macOS alerts
│   └── app/         # Binary entrypoint, --probe flag & macOS Dock icon helper
├── assets/          # PNG icons and DS4Inspector.icns
├── docs/            # Multilingual GitHub Pages site + screenshots + releases.json
├── scripts/         # macOS packaging & automated release metadata scripts
└── .github/         # GitHub Actions (test, build, release, changelog & Pages deploy)
```

---

## Changelog & Releases

- See [CHANGELOG.md](CHANGELOG.md) for all changes.
- Download past versions on [GitHub Releases](https://github.com/flaviohbonfim/ds4-inspector/releases).
- Every push to `main` triggers GitHub Actions to run tests, package macOS `arm64`, publish a new GitHub Release, update `CHANGELOG.md`, and redeploy GitHub Pages.

---

## Battery Reading Note

The DualShock 4 does **not** expose raw battery voltage (`mV`) or charge current (`mA`) over HID — only a discrete level `0..=10` (and `11` when fully charged on USB). Unplugging the cable can normally drop the reading by 1 step (e.g., `8` → `7`) once charger voltage stabilizes.

---

## License

Licensed under the **MIT License**.
