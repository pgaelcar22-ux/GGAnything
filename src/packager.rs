//! packager.rs — GG Anything
//! Empacotamento automático: Windows (.exe) + APK (Android).
//! REMOVIDO O LINUX: não existe .desktop, não existe pacote Linux.
//!
//! - Windows (.exe): template.exe embutido + rcedit (só no Windows)
//!   para colocar o ícone verificado. Salva na Área de Trabalho.
//! - APK no PC: gera o projeto Android e chama o Gradle (ver android.rs).
//! - APK / EXE no celular: método de modelo pronto (ver apk_template.rs),
//!   sem SDK, sem NDK, sem JDK e sem Gradle.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

/// Pasta de saída forçada (Android: pasta de arquivos do app, passada
/// via JNI). Sem override, vale a regra de sempre (Desktop no Windows).
static PASTA_SAIDA_OVERRIDE: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn set_pasta_saida_override(pasta: PathBuf) {
    if let Ok(mut g) = PASTA_SAIDA_OVERRIDE.lock() {
        *g = Some(pasta);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alvo {
    WindowsExe,
    Apk,
}

impl Alvo {
    pub fn extensao(self) -> &'static str {
        match self {
            Alvo::WindowsExe => "exe",
            Alvo::Apk => "apk",
        }
    }
}

/// Pasta onde o jogo final é salvo.
/// Windows: Área de Trabalho. Celular: Downloads / pasta do GG Anything.
pub fn pasta_saida_jogo() -> PathBuf {
    if let Ok(g) = PASTA_SAIDA_OVERRIDE.lock() {
        if let Some(p) = g.as_ref() {
            return p.clone();
        }
    }
    #[cfg(windows)]
    {
        if let Ok(userprofile) = std::env::var("USERPROFILE") {
            let desktop = PathBuf::from(userprofile).join("Desktop");
            if desktop.exists() {
                return desktop;
            }
        }
    }
    // Celular / outros: pasta Downloads do usuário, ou a pasta atual.
    if let Ok(home) = std::env::var("HOME") {
        let downloads = PathBuf::from(&home).join("Download");
        if downloads.exists() {
            return downloads;
        }
        let downloads_en = PathBuf::from(home).join("Downloads");
        if downloads_en.exists() {
            return downloads_en;
        }
    }
    PathBuf::from("GGAnything")
}

pub fn nome_arquivo_seguro(nome_jogo: &str) -> String {
    nome_jogo
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect::<String>()
        .trim()
        .to_string()
}

fn pasta_assets() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join("assets");
            if p.exists() {
                return p;
            }
        }
    }
    PathBuf::from("assets")
}

pub fn caminho_template_exe() -> PathBuf {
    pasta_assets().join("template.exe")
}

pub fn caminho_template_apk() -> PathBuf {
    pasta_assets().join("template.apk")
}

// ---------------------------------------------------------------------------
// Windows (.exe)
// ---------------------------------------------------------------------------

/// Empacota o jogo em .exe no Windows.
/// Usa o template.exe embutido e o rcedit para colocar o ícone verificado.
/// Retorna o caminho do .exe final.
/// Fora do Windows, retorna erro claro (o .exe só é montado no Windows).
#[cfg(windows)]
pub fn empacotar_windows_exe(
    nome_jogo: &str,
    wasm_bytes: &[u8],
    html_bytes: &[u8],
    icone_png_512: Option<&[u8]>,
) -> Result<PathBuf, String> {
    let template = caminho_template_exe();
    if !template.exists() {
        return Err(format!(
            "template.exe não encontrado em {}. Veja assets/README.md.",
            template.display()
        ));
    }
    let nome_seguro = nome_arquivo_seguro(nome_jogo);
    let saida = pasta_saida_jogo().join(format!("{nome_seguro}.exe"));
    fs::create_dir_all(pasta_saida_jogo())
        .map_err(|e| format!("Não foi possível criar a pasta de saída: {e}"))?;
    // Copia o template e anexa os arquivos do jogo no final do .exe
    // (o template sabe ler esse bloco anexado na inicialização).
    let mut exe = fs::read(&template).map_err(|e| format!("Não foi possível ler template.exe: {e}"))?;
    // Marcador + tamanho do bloco de jogo, para o template encontrar.
    let mut bloco = Vec::new();
    bloco.extend_from_slice(b"GGANYTHING-GAME-V1");
    bloco.extend_from_slice(&(wasm_bytes.len() as u64).to_le_bytes());
    bloco.extend_from_slice(wasm_bytes);
    bloco.extend_from_slice(&(html_bytes.len() as u64).to_le_bytes());
    bloco.extend_from_slice(html_bytes);
    exe.extend_from_slice(&bloco);
    fs::write(&saida, &exe).map_err(|e| format!("Não foi possível escrever o .exe: {e}"))?;
    // rcedit: coloca o ícone verificado no .exe (só existe no Windows).
    if let Some(icone) = icone_png_512 {
        let icone_path = pasta_saida_jogo().join(format!("{nome_seguro}-icone.png"));
        fs::write(&icone_path, icone).ok();
        let _ = std::process::Command::new("rcedit")
            .arg(&saida)
            .arg("--set-icon")
            .arg(&icone_path)
            .arg("--set-file-version")
            .arg("1.0.0")
            .arg("--set-product-version")
            .arg("1.0.0")
            .output();
        let _ = fs::remove_file(&icone_path);
    }
    Ok(saida)
}

#[cfg(not(windows))]
pub fn empacotar_windows_exe(
    _nome_jogo: &str,
    _wasm_bytes: &[u8],
    _html_bytes: &[u8],
    _icone_png_512: Option<&[u8]>,
) -> Result<PathBuf, String> {
    Err(
        "O .exe só é montado no Windows (precisa do template.exe e do rcedit). \
         Rode o GG Anything no Windows para gerar o .exe, ou gere o APK no celular."
            .to_string(),
    )
}

/// Versão em Rust puro do empacotamento .exe, usada no celular.
/// Não usa rcedit (que só roda no Windows): copia o template.exe embutido,
/// anexa o jogo e grava nome/versão num bloco de metadados no final.
/// O .exe gerado no celular NÃO roda no celular — serve para baixar e
/// mandar para o PC.
pub fn empacotar_windows_exe_rust_puro(
    nome_jogo: &str,
    wasm_bytes: &[u8],
    html_bytes: &[u8],
) -> Result<PathBuf, String> {
    let template = caminho_template_exe();
    if !template.exists() {
        return Err(format!(
            "template.exe não encontrado em {}. Veja assets/README.md.",
            template.display()
        ));
    }
    let nome_seguro = nome_arquivo_seguro(nome_jogo);
    let saida = pasta_saida_jogo().join(format!("{nome_seguro}.exe"));
    fs::create_dir_all(pasta_saida_jogo())
        .map_err(|e| format!("Não foi possível criar a pasta de saída: {e}"))?;
    let mut exe = fs::read(&template).map_err(|e| format!("Não foi possível ler template.exe: {e}"))?;
    let mut bloco = Vec::new();
    bloco.extend_from_slice(b"GGANYTHING-GAME-V1");
    bloco.extend_from_slice(&(wasm_bytes.len() as u64).to_le_bytes());
    bloco.extend_from_slice(wasm_bytes);
    bloco.extend_from_slice(&(html_bytes.len() as u64).to_le_bytes());
    bloco.extend_from_slice(html_bytes);
    // Metadados em texto, para o template ler sem rcedit.
    let meta = format!("GG-META nome={nome_seguro} versao=1.0.0 app=GG Anything");
    bloco.extend_from_slice(meta.as_bytes());
    exe.extend_from_slice(&bloco);
    fs::write(&saida, &exe).map_err(|e| format!("Não foi possível escrever o .exe: {e}"))?;
    Ok(saida)
}

// ---------------------------------------------------------------------------
// Pasta do jogo (arquivos gerados, antes de empacotar)
// ---------------------------------------------------------------------------

pub struct ArquivosDoJogo {
    pub pasta: PathBuf,
    pub wasm: PathBuf,
    pub html: PathBuf,
    pub js: PathBuf,
    pub cpp: PathBuf,
}

pub fn salvar_arquivos_do_jogo(
    nome_jogo: &str,
    codigo_cpp: &str,
    html: &str,
    js: &str,
    wasm_bytes: &[u8],
) -> Result<ArquivosDoJogo, String> {
    let nome_seguro = nome_arquivo_seguro(nome_jogo);
    let pasta = pasta_saida_jogo().join(format!("{nome_seguro}-src"));
    fs::create_dir_all(&pasta).map_err(|e| format!("Não foi possível criar a pasta do jogo: {e}"))?;
    let cpp = pasta.join("main.cpp");
    let html_path = pasta.join("index.html");
    let js_path = pasta.join("game.js");
    let wasm = pasta.join("game.wasm");
    fs::write(&cpp, codigo_cpp).map_err(|e| e.to_string())?;
    fs::write(&html_path, html).map_err(|e| e.to_string())?;
    fs::write(&js_path, js).map_err(|e| e.to_string())?;
    fs::write(&wasm, wasm_bytes).map_err(|e| e.to_string())?;
    Ok(ArquivosDoJogo {
        pasta,
        wasm,
        html: html_path,
        js: js_path,
        cpp,
    })
}
