# Changelog

Todas as mudanças notáveis do **DS4 Inspector** são registradas neste arquivo.
O projeto segue versionamento semântico simplificado a partir da release `0.1.0`.

## [0.1.1] - 2026-12-18

- feat: add i18n (en/pt-BR/es), Settings tab, 100% charge notifications, and multilingual docs/site (79fb7bf)

## [0.1.0] - 2026-12-18

### Adicionado
- Interface desktop nativa para macOS construída em **Rust** + **CPUI 0.4**, com janela sem barra nativa do sistema, barra de título própria arrastável, botão único de fechar e alternância entre tema escuro/claro.
- Ícone personalizado no estilo macOS (`ds4-icon.png` / `DS4Inspector.icns`).
- Backend **HID nativo (`hidapi` / `IOKit`)** em modo compartilhado para DualShock 4 V1/V2 (Bluetooth e USB), com validação CRC-32 e **fallback automático para `DS4Tool`**.
- **Visão Geral:** porcentagem e status da bateria (escala oficial `hid-playstation.c`), detecção de cabo USB / carregamento, fone P2 e microfone, telemetria em tempo real (`Hz`, pacotes, erros CRC), gatilhos `L2`/`R2`, analógicos `L3`/`R3` com zona morta e detecção de *drift*, D-pad, botões frontais/sistema e touchpad capacitivo (2 dedos).
- **Previsão de tempo de carregamento:** começa com estimativa base típica (~12 min por degrau de 10%) e se calibra automaticamente pela taxa real medida quando o controle sobe de nível.
- **Sensores (IMU):** visualização ao vivo de giroscópio (`pitch`, `yaw`, `roll`), acelerômetro (`X`, `Y`, `Z` em raw e `g`), indicador de inclinação e contadores de report.
- **Testes (Saída):** controle da barra de luz RGB (presets, sliders e flash) e motores de vibração pesado/leve (pulsos rápidos, contínuo e parada).
- **Dispositivo:** metadados de hardware (`VID`/`PID`, firmware, serial/MAC, transporte, backend ativo) e log de conexão/testes.
- Script de empacotamento macOS (`scripts/package-macos.sh`) gerando `.app`, `.dmg`, `.zip` e checksums SHA-256.
- Automação via GitHub Actions para gerar releases, atualizar este changelog e publicar a página no GitHub Pages automaticamente a cada push na `main`.
