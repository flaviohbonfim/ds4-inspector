<p align="center">
  <img src="docs/assets/icon.png" alt="Ícone DS4 Inspector" width="128" height="128" />
</p>

<h1 align="center">DS4 Inspector</h1>

<p align="center">
  <a href="README.md">English</a> · <strong>Português (BR)</strong> · <a href="README.es.md">Español</a>
</p>

<p align="center">
  Utilitário nativo para macOS feito em <strong>Rust + CPUI</strong> para monitorar bateria, previsão de carregamento, analógicos, botões, touchpad, IMU, LED e vibração do <strong>DualShock 4</strong> via Bluetooth ou USB.
</p>

<p align="center">
  <a href="https://flaviohbonfim.github.io/ds4-inspector/">
    <img src="https://img.shields.io/badge/Site-GitHub%20Pages-256FE5?style=flat-square&logo=github" alt="Site" />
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
  <img src="docs/assets/screenshot-charging.jpg" alt="DS4 Inspector carregando via cabo USB" width="100%" />
  <br />
  <sub><em>Interface escura sem barra nativa — DualShock 4 V2 conectado via Bluetooth com cabo de carga ligado.</em></sub>
</p>

<p align="center">
  <img src="docs/assets/screenshot-wireless.jpg" alt="DS4 Inspector na bateria" width="100%" />
  <br />
  <sub><em>Leitura em tempo real na bateria interna (~65 Hz), analógicos, botões e touchpad.</em></sub>
</p>

---

## Funcionalidades

- **Bateria e carregamento reais no macOS:** lê o report HID estendido do DualShock 4 usando o mapeamento oficial `hid-playstation.c` do kernel Linux (`0..=9` → ponto médio da faixa de 10%, `10`/`11` → `100%`, `14`/`15` → erro de carga).
- **Previsão de tempo de carregamento:** começa com estimativa base típica (~12 min por degrau de 10%) e se calibra pela taxa real medida quando o nível sobe durante a sessão.
- **Notificação de 100% carregado:** envia notificação nativa do macOS uma vez por ciclo de carga ao atingir nível `11` (ou opcionalmente `10/10`), com botão **Testar notificação** nas Configurações.
- **Idiomas integrados:** **English** (padrão), **Português (BR)** e **Español** — troca instantânea na aba **Configurações** com persistência local.
- **HID nativo em Rust (`hidapi` / `IOKit`):** modo compartilhado (não bloqueia jogos nem a Steam), validação **CRC-32** no Bluetooth e fallback automático para `DS4Tool`.
- **Diagnóstico completo:** Visão Geral, Sensores IMU, Testes de LED RGB e vibração, informações de Dispositivo e tela de **Configurações**.
- **Janela minimalista:** sem barra de título nativa do macOS, barra própria arrastável com botão único de fechar e tema escuro/claro.

---

## Baixar e instalar (macOS)

1. Acesse o [**site oficial**](https://flaviohbonfim.github.io/ds4-inspector/) ou [**GitHub Releases**](https://github.com/flaviohbonfim/ds4-inspector/releases/latest).
2. Baixe `DS4-Inspector-<versão>-macos-arm64.dmg` (ou `.zip`).
3. Arraste **`DS4 Inspector.app`** para **`/Applications`**.

### Liberando o app não assinado (Gatekeeper)

#### Opção 1 — Pelo Terminal (mais rápida)

```bash
xattr -dr com.apple.quarantine "/Applications/DS4 Inspector.app"
open "/Applications/DS4 Inspector.app"
```

#### Opção 2 — Ajustes do Sistema

1. Tente abrir **`DS4 Inspector.app`** e clique em **OK / Concluído** no aviso.
2. Abra **Ajustes do Sistema → Privacidade e Segurança**.
3. Role até **Segurança** e clique em **Abrir Mesmo Assim**.
4. Confirme com senha/Touch ID e clique em **Abrir**.

---

## Como compilar na sua máquina

```bash
git clone https://github.com/flaviohbonfim/ds4-inspector.git
cd ds4-inspector
cargo test
cargo run -- --probe
cargo build --release
./scripts/package-macos.sh
```

---

## Changelog e Licença

Veja [CHANGELOG.md](CHANGELOG.md), [GitHub Releases](https://github.com/flaviohbonfim/ds4-inspector/releases) e [LICENSE](LICENSE) (MIT).
