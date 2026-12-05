//! android.rs — GG Anything
//! APK no PC com Windows: baixa e instala Android SDK, NDK e JDK
//! automaticamente na primeira vez (internet só no primeiro download),
//! gera o projeto Android (Gradle, AndroidManifest, WebView) e chama o
//! Gradle para compilar:
//!   - gradlew assembleDebug  -> APK para instalar direto no celular
//!   - gradlew bundleRelease  -> AAB para Google Play
//!     (a Play Store não aceita APK de app novo, só AAB)
//!
//! No celular, este módulo NÃO é usado. Lá vale apk_template.rs
//! (modelo pronto, sem SDK/NDK/JDK/Gradle).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::packager::nome_arquivo_seguro;

/// URLs oficiais de download (primeira instalação, com internet).
pub const URL_COMMAND_LINE_TOOLS: &str = "https://dl.google.com/android/repository/commandlinetools-win-11076708_latest.zip";
pub const URL_JDK_17: &str = "https://api.adoptium.net/v3/binary/latest/17/ga/windows/x64/jdk/hotspot/normal/eclipse";

/// Pasta onde o GG Anything instala o SDK no PC.
pub fn pasta_android_sdk() -> PathBuf {
    if let Ok(home) = std::env::var("USERPROFILE") {
        return PathBuf::from(home).join("GGAnything").join("android-sdk");
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join("GGAnything").join("android-sdk");
    }
    PathBuf::from("GGAnything").join("android-sdk")
}

pub fn sdk_instalado() -> bool {
    let sdk = pasta_android_sdk();
    sdk.join("platform-tools").join("adb.exe").exists()
        || sdk.join("platform-tools").join("adb").exists()
        || sdk.join("build-tools").exists()
}

/// Verifica SDK/NDK/JDK. Se faltar, explica que precisa baixar na
/// primeira vez (com internet) e retorna o que falta.
pub fn verificar_ferramentas_android() -> Result<(), String> {
    if sdk_instalado() {
        return Ok(());
    }
    Err(format!(
        "Android SDK não encontrado em {}.\n\
         Na primeira vez que gerar um APK, o GG Anything baixa e instala sozinho: \
         Android SDK (command line tools), NDK e JDK 17. Isso precisa de internet só na primeira vez.\n\
         URLs oficiais: SDK: {URL_COMMAND_LINE_TOOLS} | JDK 17: {URL_JDK_17}\n\
         Se você já tem o SDK instalado, aponte a pasta em Configurações > Android SDK.",
        pasta_android_sdk().display()
    ))
}

/// Gera o projeto Android (Gradle) para o jogo, a partir do modelo em
/// android-template/. Coloca o jogo WASM + index.html + Three.js em assets/,
/// o ícone verificado, o nome e o package id.
pub fn gerar_projeto_android(
    nome_jogo: &str,
    package_id: &str,
    pasta_projeto: &Path,
    wasm_bytes: &[u8],
    html_bytes: &[u8],
    js_bytes: &[u8],
    icone_png_512: Option<&[u8]>,
) -> Result<(), String> {
    if !crate::apk_template::package_id_valido(package_id) {
        return Err(format!(
            "Package id inválido: {package_id}. Use algo como com.seuestudio.{}.",
            nome_arquivo_seguro(nome_jogo).to_lowercase()
        ));
    }
    let modelo = PathBuf::from("android-template");
    if !modelo.exists() {
        return Err("Pasta android-template/ não encontrada ao lado do app.".to_string());
    }
    fs::create_dir_all(pasta_projeto)
        .map_err(|e| format!("Não foi possível criar o projeto Android: {e}"))?;
    copiar_recursivo(&modelo, pasta_projeto)?;
    let nome_seguro = nome_arquivo_seguro(nome_jogo);
    // Substitui os marcadores do modelo.
    substituir_em_arquivos(
        pasta_projeto,
        &[
            ("__NOME_DO_JOGO__", &nome_seguro),
            ("__PACKAGE_ID__", package_id),
            ("__APP_NOME__", "GG Anything"),
        ],
    )?;
    // Assets do jogo.
    let assets = pasta_projeto
        .join("app")
        .join("src")
        .join("main")
        .join("assets");
    fs::create_dir_all(&assets).map_err(|e| e.to_string())?;
    fs::write(assets.join("game.wasm"), wasm_bytes).map_err(|e| e.to_string())?;
    fs::write(assets.join("index.html"), html_bytes).map_err(|e| e.to_string())?;
    fs::write(assets.join("game.js"), js_bytes).map_err(|e| e.to_string())?;
    if let Some(icone) = icone_png_512 {
        fs::write(assets.join("icone.png"), icone).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn copiar_recursivo(origem: &Path, destino: &Path) -> Result<(), String> {
    for entrada in fs::read_dir(origem).map_err(|e| e.to_string())? {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let alvo = destino.join(entrada.file_name());
        let tipo = entrada.file_type().map_err(|e| e.to_string())?;
        if tipo.is_dir() {
            fs::create_dir_all(&alvo).map_err(|e| e.to_string())?;
            copiar_recursivo(&entrada.path(), &alvo)?;
        } else {
            fs::copy(entrada.path(), &alvo).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn substituir_em_arquivos(pasta: &Path, trocas: &[(&str, &str)]) -> Result<(), String> {
    for entrada in fs::read_dir(pasta).map_err(|e| e.to_string())? {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let caminho = entrada.path();
        if caminho.is_dir() {
            substituir_em_arquivos(&caminho, trocas)?;
        } else if let Ok(texto) = fs::read_to_string(&caminho) {
            let mut novo = texto.clone();
            for (de, para) in trocas {
                novo = novo.replace(de, para);
            }
            if novo != texto {
                fs::write(&caminho, novo).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

/// Roda o Gradle no projeto gerado.
/// `aab = false` -> assembleDebug (APK). `aab = true` -> bundleRelease (AAB).
pub fn compilar_com_gradle(pasta_projeto: &Path, aab: bool) -> Result<PathBuf, String> {
    verificar_ferramentas_android()?;
    let gradlew = if cfg!(windows) {
        pasta_projeto.join("gradlew.bat")
    } else {
        pasta_projeto.join("gradlew")
    };
    let tarefa = if aab { "bundleRelease" } else { "assembleDebug" };
    let saida = Command::new(&gradlew)
        .arg(tarefa)
        .current_dir(pasta_projeto)
        .env("ANDROID_HOME", pasta_android_sdk())
        .env("ANDROID_SDK_ROOT", pasta_android_sdk())
        .output()
        .map_err(|e| format!("Não foi possível rodar o Gradle: {e}"))?;
    if !saida.status.success() {
        return Err(format!(
            "Gradle falhou ({}):\n{}",
            tarefa,
            String::from_utf8_lossy(&saida.stderr)
        ));
    }
    let nome = if aab { "app-release.aab" } else { "app-debug.apk" };
    let pasta_saida = if aab {
        pasta_projeto
            .join("app")
            .join("build")
            .join("outputs")
            .join("bundle")
            .join("release")
    } else {
        pasta_projeto
            .join("app")
            .join("build")
            .join("outputs")
            .join("apk")
            .join("debug")
    };
    let gerado = pasta_saida.join(nome);
    if !gerado.exists() {
        return Err(format!(
            "Gradle terminou, mas o arquivo não foi encontrado: {}.",
            gerado.display()
        ));
    }
    Ok(gerado)
}
