//! idioma.rs — GG Anything
//! Sistema de idioma travado: pt / en / es, salvo em config.json.
//! A tela de idioma só reaparece na primeira abertura, se o config.json
//! for apagado, ou se o usuário trocar o idioma nas Configurações.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

/// Pasta de configuração forçada (Android: filesDir do app, passado via
/// JNI em `jni::init_android`). Sem override, vale a regra de sempre.
static PASTA_CONFIG_OVERRIDE: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn set_pasta_config_override(pasta: PathBuf) {
    if let Ok(mut g) = PASTA_CONFIG_OVERRIDE.lock() {
        *g = Some(pasta);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Idioma {
    Pt,
    En,
    Es,
}

impl Idioma {
    pub fn codigo(self) -> &'static str {
        match self {
            Idioma::Pt => "pt",
            Idioma::En => "en",
            Idioma::Es => "es",
        }
    }

    pub fn de_codigo(codigo: &str) -> Option<Idioma> {
        match codigo.trim().to_lowercase().as_str() {
            "pt" | "pt-br" | "portugues" | "português" => Some(Idioma::Pt),
            "en" | "en-us" | "english" => Some(Idioma::En),
            "es" | "es-es" | "espanol" | "español" => Some(Idioma::Es),
            _ => None,
        }
    }

    /// Nome exibido na tela de escolha de idioma.
    pub fn nome(self) -> &'static str {
        match self {
            Idioma::Pt => "Português",
            Idioma::En => "English",
            Idioma::Es => "Español",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    /// Código do idioma escolhido: "pt" | "en" | "es".
    #[serde(default)]
    pub idioma: Option<String>,
    /// Provedor de IA escolhido: "qwen" | "gemini" | "chatgpt" | "local".
    #[serde(default)]
    pub ia: Option<String>,
    /// Pasta onde os jogos gerados são salvos (vazia = Área de Trabalho / Downloads).
    #[serde(default)]
    pub pasta_saida: Option<String>,
}

/// Pasta de configuração do GG Anything (ao lado do executável, ou
/// %APPDATA%/GGAnything no Windows quando não há permissão de escrita).
pub fn pasta_config() -> PathBuf {
    if let Ok(g) = PASTA_CONFIG_OVERRIDE.lock() {
        if let Some(p) = g.as_ref() {
            return p.clone();
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            // Tenta usar a pasta do executável (instalação portátil).
            if dir.join("config.json").exists() || fs::create_dir_all(dir).is_ok() {
                return dir.to_path_buf();
            }
        }
    }
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("GGAnything");
        }
    }
    std::env::var("HOME")
        .map(|h| PathBuf::from(h).join(".gg-anything"))
        .unwrap_or_else(|_| PathBuf::from(".gg-anything"))
}

pub fn caminho_config() -> PathBuf {
    pasta_config().join("config.json")
}

pub fn carregar_config() -> Config {
    let caminho = caminho_config();
    match fs::read_to_string(&caminho) {
        Ok(texto) => serde_json::from_str(&texto).unwrap_or_default(),
        Err(_) => Config::default(),
    }
}

pub fn salvar_config(config: &Config) -> std::io::Result<()> {
    let pasta = pasta_config();
    fs::create_dir_all(&pasta)?;
    let texto = serde_json::to_string_pretty(config)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    fs::write(caminho_config(), texto)
}

/// Idioma salvo, se houver. None = primeira abertura -> mostrar tela de idioma.
pub fn idioma_salvo() -> Option<Idioma> {
    carregar_config().idioma.as_deref().and_then(Idioma::de_codigo)
}

pub fn salvar_idioma(idioma: Idioma) -> std::io::Result<()> {
    let mut config = carregar_config();
    config.idioma = Some(idioma.codigo().to_string());
    salvar_config(&config)
}

/// Troca de idioma nas Configurações (botão com ícone de globo SVG).
/// Apaga apenas a escolha de idioma e grava a nova; o login da IA não é tocado.
pub fn trocar_idioma(idioma: Idioma) -> std::io::Result<()> {
    salvar_idioma(idioma)
}
