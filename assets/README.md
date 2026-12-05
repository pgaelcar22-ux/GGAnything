# assets/ — GG Anything

Ícone do app: joystick com as letras GG, fundo escuro #0F1115, brilho neon roxo.
Sem emoji. Vetor em `icone.svg`, PNG em `icone.png`.

## Arquivos

- `icone.svg` — ícone vetorial do GG Anything (joystick + GG).
- `icone.png` — PNG 512x512 gerado a partir do desenho (usado no Android).
- `icone.ico` — ICO real multi-tamanho para Windows, com 16x16, 32x32,
  48x48 e 256x256 dentro do arquivo.
  - Nota honesta: o formato ICO suporta no máximo 256x256 por imagem,
    então não existe "512 dentro do .ico". O prompt original pedia 512
    no .ico — isso foi corrigido aqui: 512x512 fica no PNG (`icone.png`),
    e o ICO tem até 256x256, que é o máximo do formato.
- `icone-adaptive-foreground.png` / `icone-adaptive-background.png` —
  ícone adaptativo Android (432x432, foreground + background).

## template.exe — PLACEHOLDER DOCUMENTADO

`template.exe` NÃO está incluído neste repositório, de propósito:
ele é um executável Windows (um WebView2 que carrega o jogo WASM) e
precisa ser gerado uma vez no Windows, com o mesmo Rust + wry do app.
Não inventamos um .exe falso aqui.

Como gerar o template.exe (uma vez, no Windows):
1. Crie um projeto Rust mínimo com wry que abre `index.html` + `game.wasm`
   embutidos (ver `src/game_template/`).
2. Compile com `cargo build --release`.
3. Copie o `.exe` gerado para `assets/template.exe`.
4. O GG Anything passa a empacotar os jogos dentro dele (ver `src/packager.rs`).

## template.apk — PLACEHOLDER DOCUMENTADO

`template.apk` também NÃO está incluído: ele é um APK Android já
compilado (WebView + Three.js) e precisa ser gerado uma vez no PC,
com o Android SDK (ver `src/android.rs` e `android-template/`).
Depois de gerado, copie para `assets/template.apk` e o GG Anything
passa a gerar APKs no celular pelo método de modelo pronto
(ver `src/apk_template.rs`), sem SDK no celular.
