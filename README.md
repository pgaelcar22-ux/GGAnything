# GG Anything

**GG Anything — Criador de Jogos em C++ + WebGPU / WebGL**

App criador em Rust + WebView (wry). Você descreve o jogo, o app gera o
código em C++, compila para WASM e empacota o jogo final em
**Windows (.exe)** e **APK (Android)**.

- Nome travado: **GG Anything**, sempre.
- Linguagem do jogo travada: **C++ + WebGPU / WebGL + WASM**.
- Renderização: tenta **WebGPU** primeiro. Se WebGPU não funcionar,
  cai automaticamente para **WebGL 2 / Three.js** (`WebGPURenderer`,
  `await renderer.init()`), com a mesma cena. Sem erro, sem quebrar.
- Sem emoji em nenhuma tela — só ícones SVG profissionais.
- Sem chave API — nunca. Login na IA é na página oficial, dentro do app.
- **Sem Linux**: não existe pacote `.desktop` nem nada para Linux.

## A matriz 2x2 — o que o GG Anything é e o que ele gera

|  | Para Windows | Para APK (Android) |
|---|---|---|
| **O criador GG Anything** | `.exe` (workflow `build-windows.yml`) | APK `com.gganything.app` (workflow `build-android.yml`, projeto `android-gg-anything/`) |
| **Os jogos criados por ele** | `.exe` com `template.exe` + rcedit | APK com Gradle no PC (`src/android.rs`) ou por modelo pronto no celular (`src/apk_template.rs`) |

Os quatro lados são independentes: o APK do criador NÃO substitui o APK
dos jogos, e o `.exe` do criador NÃO substitui o `.exe` dos jogos.
O criador no Windows e o criador como APK usam o MESMO núcleo Rust
(`src/lib.rs`, `src/pipeline.rs`) e a MESMA interface (`app/`).

## O que tem neste projeto

```
Cargo.toml                  name = "GGAnything", version "1.0.0"
build.rs                    winres: ProductName "GG Anything", ícone assets/icone.ico
src/main.rs                 janela wry "GG Anything - Criador de Jogos", IPC, pipeline CRIAR JOGO
src/lib.rs                  biblioteca (módulos abaixo, usados pelos testes)
src/pipeline.rs             pipeline CRIAR JOGO partilhado (Windows + Android)
src/jni.rs                  ponte JNI do criador como APK (feature "android")
android-gg-anything/        projeto Android do PRÓPRIO GG Anything (APK do criador)
tools/sync-creator-assets.sh  copia app/ para o wrapper Android (não edite a cópia)
.github/workflows/build-android.yml  GitHub Actions: APK do criador
tests/pipeline_tests.rs    testes do pipeline partilhado
src/idioma.rs               pt / en / es, config.json, trocar idioma
src/seguranca.rs            varredura de ícone, filtro de código C++, criptografia de primos (RSA)
src/ia.rs                   IA local (Ollama 11434, LM Studio 1234, GPT4All 4891) + login web persistente
src/compiler.rs             autocompilação com clang.wasm embutido (compiler/)
src/packager.rs             empacotamento Windows (.exe) + arquivos do jogo
src/apk_template.rs         APK no celular por modelo pronto, em Rust puro, sem SDK
src/android.rs              APK no PC: SDK/NDK/JDK + Gradle (assembleDebug / bundleRelease)
src/jogo.rs                 modelo de jogo C++ + Three.js WebGPURenderer
app/index.html              interface completa (tela de idioma, cabeçalho, IA, nome, ícone, prompt, CRIAR JOGO)
app/criador.js              lógica da interface + traduções embutidas (fallback de lang.json)
app/style.css               tema escuro premium #0F1115, gradiente #7C3AED -> #2563EB
app/lang.json               traduções completas pt / en / es
src/game_template/          jogo de exemplo jogável (main.cpp, index.html, game.js)
android-template/           modelo de projeto Android (Gradle, AndroidManifest, MainActivity)
assets/                     icone.svg, icone.png 512x512, icone.ico, ícones adaptativos Android
compiler/                   pasta do clang.wasm + wasm-ld.wasm (ver compiler/README.md)
tests/seguranca_tests.rs    cargo test
```

## Como compilar no GitHub (sem PC com Windows)

O app em si pode ser compilado no GitHub Actions, num PC Windows do GitHub:
1. Crie um repositório no GitHub e suba a pasta `gg-anything` inteira.
2. Vá em Actions e rode o workflow "Build GG Anything (Windows)" (`.github/workflows/build-windows.yml`).
3. Baixe o artefato `GGAnything-Windows` — dentro vem o `GGAnything.exe`.

Isso compila só o app GG Anything. O `template.exe` e o `clang.wasm` são outra coisa (ver abaixo) e não vêm prontos nesse build.

## GG Anything como APK (o criador, não só o jogo)

O criador em si também roda como APK no celular, com o mesmo núcleo
Rust e a mesma interface do Windows.

**Como foi feito (sem reescrever o app):** não houve migração para
Tauri 2 — isso reescreveria o shell inteiro (main.rs, IPC, Cargo.toml)
e quebraria a verificação do build Windows aqui. Em vez disso, foi
criado um wrapper Android separado, `android-gg-anything/`:
- `MainActivity.java` abre a mesma interface `app/` num WebView do
  sistema, em tela cheia, com seletor de arquivo para o ícone.
- `GGBridge.java` expõe `window.GGBridge.*` ao JavaScript e chama o
  mesmo núcleo Rust via JNI (`src/jni.rs`, `libgg_anything.so`).
- O Rust é compilado como `.so` para arm64-v8a / armeabi-v7a / x86_64
  com cargo-ndk (feature `android`, `crate-type = ["cdylib", "rlib"]`).
- Package id travado: `com.gganything.app`. App: GG Anything, 1.0.0.
- Ícone: `assets/icone.png` 512x512 gerado em mipmap 48/72/96/144/192
  + ícones adaptativos Android.
- A interface foi adaptada para toque: alvos de no mínimo 48px,
  botões e campos maiores em telas até 768px, sem hover obrigatório
  (ver o final de `app/style.css`). A interface do Windows não mudou.

**Como compilar o APK do criador no GitHub:**
1. Suba o projeto para o GitHub.
2. Vá em Actions e rode "Build GG Anything (Android APK)"
   (`.github/workflows/build-android.yml`).
3. Baixe o artefato `GGAnything-Android-APK` — dentro vem o
   `app-debug.apk` (para instalar direto no celular).
   Para a Play Store, use `gradle bundleRelease` (gera `.aab`) com
   uma chave de assinatura — a Play Store não aceita APK de app novo.

**Como compilar o APK do criador no PC:**
```
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
cargo install cargo-ndk
sh tools/sync-creator-assets.sh
cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
  -o android-gg-anything/app/src/main/jniLibs \
  build --release --features android --no-default-features --lib
cd android-gg-anything && gradle assembleDebug
# APK em: app/build/outputs/apk/debug/app-debug.apk
```
Precisa de JDK 17 + Android SDK + NDK 27 (o workflow do GitHub
instala tudo isso sozinho).

**O que é diferente no celular (honesto):**
- IA local (Ollama/LM Studio/GPT4All em localhost) quase nunca existe
  no próprio celular. Nesse caso o app usa o login na página oficial
  da IA, dentro do WebView — o botão voltar do Android volta ao criador.
- O token da IA no Android fica no arquivo cifrado da sessão; o cofre
  nativo (Android Keystore) é acessado pelo lado Java, não pelo crate
  `keyring` (desligado no target Android).
- Compilar C++ para WASM no celular precisa do clang.wasm + runtime;
  sem ele, o CRIAR JOGO gera os arquivos do jogo e avisa o que falta,
  igual no Windows sem o compilador.
- SDK/NDK/JDK/Gradle NÃO são embutidos no APK do criador. O criador
  como APK gera APKs dos jogos pelo método de modelo pronto
  (`src/apk_template.rs`), sem SDK no celular — e gera o .exe dos jogos
  também por modelo pronto (não roda no celular, serve para baixar).

## Como compilar no Windows (o alvo principal)

Pré-requisitos:
1. Rust (rustup): https://rustup.rs — instale a toolchain estável.
2. WebView2 Runtime (já vem no Windows 10/11 atualizado).
3. Para gerar APK no PC: na primeira vez, o GG Anything baixa sozinho
   Android SDK, NDK e JDK 17 (precisa de internet só na primeira vez).
   Ou instale o Android Studio e aponte a pasta do SDK nas Configurações.

Compilar e rodar:
```
cd gg-anything
cargo build --release
.\target\release\GGAnything.exe
```

Para desenvolvimento (com logs):
```
cargo run
```

Testes:
```
cargo test
```

Sem WebView (só a lógica + testes, sem abrir janela):
```
cargo test --no-default-features
```
A feature `desktop` (padrão) liga o WebView (wry/tao). Sem ela, o
binário só explica que precisa do WebView — a lib e os testes
continuam compilando. Isso existe porque, no Linux, o WebView precisa
das libs de sistema GTK/WebKit2GTK instaladas.

## Como usar

1. Abra o app. Na primeira vez, escolha o idioma: toque numa das
   3 linhas (English, Português ou Español). **1 clique só** — não tem
   botão Entrar.
2. Escolha a IA (Qwen, Gemini, ChatGPT ou IA Local). Se tiver Ollama /
   LM Studio / GPT4All rodando no PC, o app usa a IA local sozinho.
   Senão, faça login 1 vez na página oficial da IA, dentro do app.
   O login fica salvo por 30 dias. Sair do App **não** apaga o login.
3. Digite o nome do jogo, suba o ícone (o app verifica se é seguro),
   escreva o prompt do jogo (até 5000 caracteres).
4. Marque os alvos: Windows (.exe) e/ou Android (APK).
5. Clique em **CRIAR JOGO**. O app gera o código, verifica a segurança,
   autocompila para WASM e empacota.
6. O jogo final vai para a **Área de Trabalho** (Windows) ou para a
   pasta Downloads (celular).

## APK: no PC x no celular

- **No PC (Windows):** o GG Anything baixa e instala Android SDK, NDK
  e JDK na primeira vez e chama o Gradle:
  `gradlew assembleDebug` (APK) ou `gradlew bundleRelease` (AAB para
  a Play Store — a Play Store não aceita APK de app novo, só AAB).
- **No celular (GG Anything como APK):** NÃO embute SDK, NDK e JDK
  (vários GB, feitos para PC x86, não rodam em ARM). Usa o método de
  modelo pronto (`src/apk_template.rs`): abre o `template.apk` embutido,
  troca os arquivos do jogo, o nome, o package id e o ícone, alinha o
  ZIP e assina em Rust puro. O `.exe` no celular usa o mesmo princípio
  com o `template.exe` (sem rcedit) — o .exe não roda no celular, serve
  para baixar e mandar para o PC.

## O que NÃO está incluído (de propósito, documentado)

- `compiler/clang.wasm` e `compiler/wasm-ld.wasm` (~35 MB): precisam ser
  baixados uma vez (ver `compiler/README.md`). O código verifica e
  explica o que falta, em vez de fingir que compilou.
- `assets/template.exe` e `assets/template.apk`: precisam ser gerados
  uma vez no Windows / no PC (ver `assets/README.md`). Nenhum binário
  falso foi inventado.
- **Linux:** removido por decisão do Joe. Não há `.desktop`, keyring
  do Linux, nem empacotamento para Linux neste projeto.
- **Chave API:** removida por decisão do Joe. O app nunca pede API Key.

## Verificado nesta máquina (Linux)

- `cargo test --no-default-features` — **13/13 passaram**
  (10 de segurança + 3 do pipeline partilhado, `tests/pipeline_tests.rs`).
- `cargo check` (feature desktop, wry/tao) — **passou**.
- `cargo check --no-default-features --features android` (JNI) — **passou**.
- Frontend: `lang.json` válido, `criador.js` com sintaxe OK
  (`node --check`), XML do Android e YAML dos workflows validados,
  nomes JNI conferidos 1 a 1 com os métodos nativos Java
  (`GGBridge.java`) e com o JavaScript (`criador.js`).
- O `.exe` do Windows **não** foi gerado aqui: ele só é montado no
  Windows (template.exe + rcedit). O código do empacotador Windows é
  compilado condicionalmente (`#[cfg(windows)]`) e a versão em Rust puro
  (para celular) é verificada aqui.
- O APK real (Gradle) também **não** foi gerado aqui: precisa do
  Android SDK + JDK no PC. O caminho de modelo pronto (Rust puro) é
  testado pelos testes unitários.
- O APK do criador **não** foi gerado aqui: o check do target
  `aarch64-linux-android` falha nesta VM por falta do clang do NDK
  (`aarch64-linux-android-clang` não encontrado — não há NDK instalado
  aqui). O workflow do GitHub (`build-android.yml`) instala o NDK 27
  e é lá que o APK é gerado de verdade. Também não foi testado instalar
  o APK num celular real, nem publicar na Play Store (precisa de chave
  de assinatura e de conta de desenvolvedor).

## Licença

MIT — GG Anything.
