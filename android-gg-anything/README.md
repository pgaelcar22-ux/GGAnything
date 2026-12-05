# android-gg-anything/ — GG Anything COMO APK (o criador, não só o jogo)
#
# Isto é o projeto Android do PRÓPRIO GG Anything. Não confundir com:
# - android-template/ : modelo do JOGO gerado pelo GG Anything (APK dos jogos).
# - src/android.rs / src/apk_template.rs : código Rust que GERA APKs dos jogos.
#
# Matriz 2x2 (ver README.md):
#   criador no Windows (.exe) + criador como APK (este projeto),
#   jogos para Windows (.exe) + jogos para APK.
#
# Como funciona:
# - O mesmo núcleo Rust do app de Windows (src/lib.rs) é compilado como
#   biblioteca .so (libgg_anything.so) para arm64-v8a / armeabi-v7a / x86_64,
#   com cargo-ndk (feature "android", src/jni.rs).
# - A mesma interface app/ (index.html, criador.js, style.css, lang.json)
#   é copiada para app/src/main/assets/creator/ pelo script
#   tools/sync-creator-assets.sh — NÃO edite os arquivos copiados, edite app/.
# - MainActivity.java abre essa interface num WebView do sistema.
#   O JavaScript chama window.GGBridge.* (ver GGBridge.java), que chama
#   o Rust via JNI. Sem API Key, sem emoji, sem Linux.
#
# Package id (travado, não mude sem motivo — mudar quebra atualizações):
#   com.gganything.app
# App: GG Anything, version 1.0.0 (versionCode 1).
#
# Build (ver .github/workflows/build-android.yml — GitHub Actions):
#   1. rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
#   2. cargo install cargo-ndk
#   3. cargo ndk -t arm64-v8a -t armeabi-v7a -t x86_64 \
#        -o android-gg-anything/app/src/main/jniLibs \
#        build --release --features android --no-default-features --lib
#      (o .so gerado é libgg_anything.so)
#   4. tools/sync-creator-assets.sh
#   5. cd android-gg-anything && gradle assembleDebug
#      -> app/build/outputs/apk/debug/app-debug.apk
#      Para a Play Store: gradle bundleRelease (gera .aab, com chave de
#      assinatura — a Play Store não aceita APK de app novo, só AAB).
#
# O que NÃO funciona igual no celular (honesto, ver README.md):
# - IA local (Ollama/LM Studio/GPT4All em localhost:11434/1234/4891)
#   quase nunca existe no próprio celular. Nesse caso o app usa o login
#   na página oficial da IA, dentro do WebView.
# - Compilar C++ para WASM no celular precisa do clang.wasm + runtime;
#   sem ele, o CRIAR JOGO gera os arquivos do jogo e avisa o que falta,
#   igual no Windows sem o compilador.
# - SDK/NDK/JDK/Gradle NÃO são embutidos no APK do criador. O criador
#   como APK gera APKs dos jogos pelo método de modelo pronto
#   (src/apk_template.rs), sem SDK no celular.
