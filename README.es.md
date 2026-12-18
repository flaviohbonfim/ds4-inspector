<p align="center">
  <img src="docs/assets/icon.png" alt="Icono de DS4 Inspector" width="128" height="128" />
</p>

<h1 align="center">DS4 Inspector</h1>

<p align="center">
  <a href="README.md">English</a> · <a href="README.pt-BR.md">Português (BR)</a> · <strong>Español</strong>
</p>

<p align="center">
  Utilidad nativa para macOS creada en <strong>Rust + CPUI</strong> para monitorear batería, tiempo estimado de carga, joysticks, botones, touchpad, IMU, LED y vibración del <strong>DualShock 4</strong> por Bluetooth o USB.
</p>

<p align="center">
  <a href="https://flaviohbonfim.github.io/ds4-inspector/">
    <img src="https://img.shields.io/badge/Sitio-GitHub%20Pages-256FE5?style=flat-square&logo=github" alt="Sitio" />
  </a>
  <a href="https://github.com/flaviohbonfim/ds4-inspector/releases/latest">
    <img src="https://img.shields.io/github/v/release/flaviohbonfim/ds4-inspector?style=flat-square&color=4ADE80&label=Release" alt="Última versión" />
  </a>
  <img src="https://img.shields.io/badge/macOS-13%2B%20(Apple%20Silicon)-11151C?style=flat-square&logo=apple" alt="macOS" />
  <img src="https://img.shields.io/badge/Rust-2024%20edition-orange?style=flat-square&logo=rust" alt="Rust" />
  <a href="LICENSE">
    <img src="https://img.shields.io/badge/License-MIT-blue?style=flat-square" alt="Licencia MIT" />
  </a>
</p>

---

## Capturas de pantalla

<p align="center">
  <img src="docs/assets/screenshot-charging.jpg" alt="DS4 Inspector cargando por cable USB" width="100%" />
  <br />
  <sub><em>Interfaz oscura sin barra nativa — DualShock 4 V2 conectado por Bluetooth con cable de carga conectado.</em></sub>
</p>

<p align="center">
  <img src="docs/assets/screenshot-wireless.jpg" alt="DS4 Inspector en batería" width="100%" />
  <br />
  <sub><em>Telemetría en vivo en batería interna (~65 Hz), joysticks, botones y touchpad.</em></sub>
</p>

---

## Funciones

- **Batería y carga reales en macOS:** lee el reporte HID extendido del DualShock 4 usando el mapeo oficial `hid-playstation.c` del kernel Linux (`0..=9` → punto medio del rango de 10%, `10`/`11` → `100%`, `14`/`15` → error de carga).
- **Estimación de tiempo de carga:** inicia con la base típica (~12 min por paso de 10%) y se calibra según la tasa real medida cuando el nivel sube.
- **Notificación de carga al 100%:** envía una notificación nativa de macOS una vez por ciclo al alcanzar nivel `11` (u opcionalmente `10/10`), con botón **Probar notificación** en Ajustes.
- **Idiomas integrados:** **English** (predeterminado), **Português (BR)** y **Español** — cambio en vivo desde **Ajustes** con guardado automático.
- **HID nativo en Rust (`hidapi` / `IOKit`):** modo compartido (no bloquea juegos ni Steam), validación **CRC-32** en Bluetooth y respaldo automático a `DS4Tool`.
- **Diagnóstico completo:** Resumen, Sensores IMU, Pruebas de LED RGB y vibración, información de Dispositivo y pantalla de **Ajustes**.
- **Ventana minimalista:** sin barra de título nativa de macOS, barra propia arrastrable con un solo botón de cierre y tema oscuro/claro.

---

## Descargar e instalar (macOS)

1. Abre el [**sitio oficial**](https://flaviohbonfim.github.io/ds4-inspector/) o [**GitHub Releases**](https://github.com/flaviohbonfim/ds4-inspector/releases/latest).
2. Descarga `DS4-Inspector-<versión>-macos-arm64.dmg` (o `.zip`).
3. Arrastra **`DS4 Inspector.app`** a **`/Applications`**.

### Cómo autorizar la app sin firma de Apple (Gatekeeper)

#### Opción 1 — Desde la Terminal (más rápida)

```bash
xattr -dr com.apple.quarantine "/Applications/DS4 Inspector.app"
open "/Applications/DS4 Inspector.app"
```

#### Opción 2 — Ajustes del Sistema

1. Intenta abrir **`DS4 Inspector.app`** y pulsa **OK / Aceptar** en el aviso.
2. Abre **Ajustes del Sistema → Privacidad y seguridad**.
3. Desplázate hasta **Seguridad** y pulsa **Abrir igualmente**.
4. Confirma con tu contraseña o Touch ID y pulsa **Abrir**.

---

## Compilar desde el código fuente

```bash
git clone https://github.com/flaviohbonfim/ds4-inspector.git
cd ds4-inspector
cargo test
cargo run -- --probe
cargo build --release
./scripts/package-macos.sh
```

---

## Changelog y Licencia

Consulta [CHANGELOG.md](CHANGELOG.md), [GitHub Releases](https://github.com/flaviohbonfim/ds4-inspector/releases) y [LICENSE](LICENSE) (MIT).
