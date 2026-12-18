<p align="center">
  <img src="docs/assets/icon.png" alt="DS4 Inspector Icon" width="128" height="128" />
</p>

<h1 align="center">DS4 Inspector</h1>

<p align="center">
  Utilitário nativo para macOS feito em <strong>Rust + CPUI</strong> para monitorar bateria, carregamento, analógicos, botões, touchpad, IMU, LED e vibração do <strong>DualShock 4</strong> via Bluetooth ou USB.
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
  <sub><em>Modo escuro sem barra de título nativa — DualShock 4 V2 conectado via Bluetooth com cabo de carga ligado.</em></sub>
</p>

<p align="center">
  <img src="docs/assets/screenshot-wireless.jpg" alt="DS4 Inspector na bateria" width="100%" />
  <br />
  <sub><em>Leitura em tempo real na bateria interna, com telemetria (~65 Hz), analógicos, botões e touchpad.</em></sub>
</p>

---

## Funcionalidades

- **Bateria e carregamento reais no macOS:** lê o report HID estendido do DualShock 4 mesmo quando o macOS não mostra a porcentagem nos Ajustes de Bluetooth. Usa o mapeamento oficial do driver `hid-playstation.c` do kernel Linux (`0..=9` → ponto médio da faixa de 10%, `10`/`11` → `100%`, `14`/`15` → erro de carga).
- **Previsão de tempo de carregamento:** estima o tempo restante usando base típica (~12 min por degrau de 10%) e se calibra automaticamente pela taxa real medida quando o nível sobe durante a sessão.
- **HID nativo em Rust (`hidapi` / `IOKit`):** abre o controle em modo compartilhado (não bloqueia jogos nem a Steam), com validação **CRC-32** no Bluetooth e fallback automático para `DS4Tool` se necessário.
- **Diagnóstico completo:**
  - **Visão Geral:** bateria, cabo USB, fone P2, microfone, taxa (`Hz`), pacotes, erros CRC, gatilhos `L2`/`R2`, analógicos `L3`/`R3` com zona morta e detecção de *drift*, D-pad, botões frontais/sistema e touchpad (2 dedos).
  - **Sensores (IMU):** giroscópio (`pitch`, `yaw`, `roll`), acelerômetro (`X`, `Y`, `Z` em raw e `g`), indicador visual de inclinação e contadores de pacote.
  - **Testes:** controle da barra de luz RGB (presets, sliders, piscar) e motores de vibração (pesado/leve, pulsos rápidos, contínuo e parada).
  - **Dispositivo:** `VID`/`PID`, firmware, serial/MAC, transporte, backend ativo e log de eventos.
- **Interface minimalista:** janela sem barra nativa do macOS, barra própria arrastável com botão único de fechar e alternância entre tema escuro e claro.

---

## Baixar e instalar (macOS)

1. Acesse a [**página oficial**](https://flaviohbonfim.github.io/ds4-inspector/) ou [**Releases no GitHub**](https://github.com/flaviohbonfim/ds4-inspector/releases/latest).
2. Baixe o arquivo `DS4-Inspector-<versão>-macos-arm64.dmg` (ou `.zip`).
3. Arraste **`DS4 Inspector.app`** para a pasta **Aplicativos (`/Applications`)**.

### Como liberar o app (não assinado pela Apple)

Como o **DS4 Inspector** é um app open source gratuito **sem assinatura paga de desenvolvedor Apple** (assinado apenas em modo *ad-hoc*), o macOS Gatekeeper pode exibir um aviso na primeira abertura dizendo que não é possível verificar o desenvolvedor ou que o app está danificado.

Você pode liberar de **duas formas**:

#### Opção 1 — Pelo Terminal (mais rápida)

Após copiar o app para `/Applications`, abra o Terminal e rode:

```bash
xattr -dr com.apple.quarantine "/Applications/DS4 Inspector.app"
open "/Applications/DS4 Inspector.app"
```

*(Se preferir deixar na pasta Downloads ou Desktop, troque o caminho pelo local onde o `.app` está.)*

#### Opção 2 — Pela tela de Ajustes do Sistema

1. Tente abrir o **`DS4 Inspector.app`** normalmente (dê duplo clique). Quando o aviso do macOS aparecer, clique em **OK** / **Concluído** (não clique em "Mover para o Lixo").
2. Abra **Ajustes do Sistema** (*System Settings*) → **Privacidade e Segurança** (*Privacy & Security*).
3. Role até a seção **Segurança** (*Security*).
4. Você verá a mensagem: *"`DS4 Inspector.app` foi bloqueado porque não é de um desenvolvedor identificado."* Clique em **Abrir Mesmo Assim** (*Open Anyway*).
5. Confirme com sua senha ou Touch ID e clique em **Abrir** (*Open*).

> **Dica (macOS mais antigo):** você também pode segurar `Control` + clicar no app → **Abrir** → **Abrir**.

---

## Como compilar na sua máquina

### Requisitos

- **macOS 13+** (Apple Silicon ou Intel)
- **Xcode Command Line Tools** (`xcode-select --install`)
- **Rust 1.89+** (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)

### Passo a passo

```bash
git clone https://github.com/flaviohbonfim/ds4-inspector.git
cd ds4-inspector

# Executar testes unitários
cargo test

# Teste rápido de leitura pelo terminal (com o DualShock 4 conectado)
cargo run -- --probe

# Compilar e abrir a interface em modo release
cargo build --release
./target/release/ds4-inspector
```

### Gerar o `.app`, `.dmg` e `.zip` localmente

```bash
./scripts/package-macos.sh
```

Os arquivos gerados ficam em `dist/`:
- `DS4 Inspector.app`
- `DS4-Inspector-<versão>-macos-arm64.dmg` (+ `.sha256`)
- `DS4-Inspector-<versão>-macos-arm64.zip` (+ `.sha256`)

---

## Estrutura do projeto

```text
ds4-inspector/
├── crates/
│   ├── core/        # Protocolo DS4 (USB/BT + CRC-32), HID nativo, fallback DS4Tool, ETA e diagnósticos
│   ├── ui/          # Interface CPUI 0.4, barra de título customizada, tema escuro/claro e abas
│   └── app/         # Entrypoint binário, flag --probe e integração de ícone no Dock macOS
├── assets/          # Ícones PNG e DS4Inspector.icns
├── docs/            # Site do GitHub Pages + screenshots + releases.json
├── scripts/         # Empacotamento macOS e atualização automática de changelog/site
└── .github/         # GitHub Actions (build, release, changelog e deploy Pages)
```

---

## Changelog e Releases

- Veja todas as mudanças em [CHANGELOG.md](CHANGELOG.md).
- Baixe versões anteriores em [GitHub Releases](https://github.com/flaviohbonfim/ds4-inspector/releases).
- A cada push na branch `main`, o GitHub Actions compila uma nova versão macOS, publica a Release com `.dmg`/`.zip`/`.sha256`, atualiza o `CHANGELOG.md` e republica o site no GitHub Pages automaticamente.

---

## Notas sobre a bateria do DualShock 4

O DualShock 4 **não expõe** voltagem (`mV`) nem corrente de carga (`mA`) via HID — apenas um nível bruto de `0` a `10` (e `11` quando a carga termina no cabo). Ao desconectar o carregador, é normal o valor cair 1 degrau (ex.: `8` → `7`) porque a tensão estabiliza sem a corrente externa.

---

## Licença

Distribuído sob a licença **MIT**.
