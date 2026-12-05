//! ia.rs — GG Anything
//! Login na IA SEM chave API. Nunca pedir API Key, nunca copiar e colar
//! código manualmente.
//!
//! Ordem de detecção:
//! 1. IA local baixada (Ollama 11434, LM Studio 1234, GPT4All 4891).
//! 2. Login dentro do app, na PÁGINA OFICIAL da IA escolhida, em WebView
//!    embutido. Nunca criar tela de login falsa, nunca capturar, nunca
//!    salvar e nunca ver a senha. Salva só o token da sessão, criptografado
//!    no cofre do sistema: Credential Manager no Windows (via crate
//!    `keyring`), Android Keystore / armazenamento criptografado no celular.
//!    Expiração: 30 dias. Sessão isolada por IA.
//!
//! Persistência: fechar o app com "Sair do App" NÃO apaga a sessão.
//! Só pede login de novo se: clicar em "Sair da IA", token expirar
//! (30 dias), ou trocar a senha na IA.

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use crate::idioma::pasta_config;

pub const EXPIRACAO_SESSAO_DIAS: u64 = 30;
pub const EXPIRACAO_SESSAO_SEGS: u64 = EXPIRACAO_SESSAO_DIAS * 24 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FonteIA {
    /// IA local encontrada rodando no PC.
    Local { nome: String, url: String },
    /// IA na nuvem, com login na página oficial.
    Web { provedor: String, url_login: String },
}

impl FonteIA {
    pub fn rotulo(&self) -> String {
        match self {
            FonteIA::Local { nome, .. } => format!("Usando: {nome} Local"),
            FonteIA::Web { provedor, .. } => format!("Usando: {provedor}"),
        }
    }
}

/// URLs oficiais de login. NUNCA criar página de login própria.
pub fn url_login_oficial(provedor: &str) -> &'static str {
    match provedor.to_lowercase().as_str() {
        "qwen" => "https://chat.qwen.ai",
        "gemini" => "https://gemini.google.com",
        "chatgpt" => "https://chatgpt.com",
        _ => "https://chat.qwen.ai",
    }
}

pub fn provedores_disponiveis() -> Vec<(&'static str, &'static str)> {
    vec![
        ("qwen", "Qwen"),
        ("gemini", "Gemini"),
        ("chatgpt", "ChatGPT"),
        ("local", "IA Local (Ollama / LM Studio / GPT4All)"),
    ]
}

/// Tenta conectar (TCP) num endereço local com timeout curto.
/// Não envia nenhuma credencial.
fn porta_local_aberta(host: &str, porta: u16) -> bool {
    TcpStream::connect_timeout(
        &format!("{host}:{porta}").parse().unwrap(),
        Duration::from_millis(300),
    )
    .is_ok()
}

/// Detecta IA local, nessa ordem: Ollama, LM Studio, GPT4All.
pub fn detectar_ia_local() -> Option<FonteIA> {
    if porta_local_aberta("127.0.0.1", 11434) {
        return Some(FonteIA::Local {
            nome: "Qwen Local (Ollama)".to_string(),
            url: "http://localhost:11434".to_string(),
        });
    }
    if porta_local_aberta("127.0.0.1", 1234) {
        return Some(FonteIA::Local {
            nome: "LM Studio".to_string(),
            url: "http://localhost:1234".to_string(),
        });
    }
    if porta_local_aberta("127.0.0.1", 4891) {
        return Some(FonteIA::Local {
            nome: "GPT4All".to_string(),
            url: "http://localhost:4891".to_string(),
        });
    }
    None
}

/// Escolhe a fonte de IA: local primeiro, senão a IA web escolhida.
pub fn escolher_fonte_ia(provedor_escolhido: &str) -> FonteIA {
    if provedor_escolhido.eq_ignore_ascii_case("local") {
        if let Some(local) = detectar_ia_local() {
            return local;
        }
    }
    if let Some(local) = detectar_ia_local() {
        // IA local tem prioridade: é offline e não precisa de login.
        if provedor_escolhido.eq_ignore_ascii_case("local") {
            return local;
        }
        // Se o usuário escolheu uma IA web, a local só é usada quando
        // ele escolheu "local". Mantém a escolha dele.
        let _ = local;
    }
    FonteIA::Web {
        provedor: provedor_escolhido.to_string(),
        url_login: url_login_oficial(provedor_escolhido).to_string(),
    }
}

// ---------------------------------------------------------------------------
// Sessão persistente (token, nunca senha)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessaoIA {
    pub provedor: String,
    pub email: Option<String>,
    /// Token de sessão cifrado (base64). A senha NUNCA é guardada.
    pub token_cifrado: String,
    /// Unix timestamp de criação.
    pub criado_em: u64,
    /// Unix timestamp de expiração (criado_em + 30 dias).
    pub expira_em: u64,
}

impl SessaoIA {
    pub fn nova(provedor: &str, email: Option<String>, token: &str) -> Self {
        let agora = agora_unix();
        SessaoIA {
            provedor: provedor.to_string(),
            email,
            token_cifrado: cifrar_token(token),
            criado_em: agora,
            expira_em: agora + EXPIRACAO_SESSAO_SEGS,
        }
    }

    pub fn valida(&self) -> bool {
        agora_unix() < self.expira_em
    }

    pub fn token(&self) -> String {
        decifrar_token(&self.token_cifrado)
    }
}

pub fn agora_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Cifra simples do token em repouso (XOR com chave derivada de um segredo
/// por instalação + SHA-256). No Windows, o token também é guardado no
/// Credential Manager via `keyring` (ver `salvar_token_no_cofre`).
/// A senha do usuário NUNCA passa por aqui.
fn chave_cifra() -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let pasta = pasta_config();
    let segredo_path = pasta.join(".segredo-instalacao");
    let segredo: Vec<u8> = match std::fs::read(&segredo_path) {
        Ok(b) => b,
        Err(_) => {
            let mut rng = [0u8; 32];
            // Segredo aleatório por instalação, guardado fora do código.
            use rand::RngCore;
            rand::rngs::OsRng.fill_bytes(&mut rng);
            let _ = std::fs::create_dir_all(&pasta);
            let _ = std::fs::write(&segredo_path, rng);
            rng.to_vec()
        }
    };
    let mut hasher = Sha256::new();
    hasher.update(b"GG-Anything-sessao-v1");
    hasher.update(&segredo);
    hasher.finalize().into()
}

fn cifrar_token(token: &str) -> String {
    let chave = chave_cifra();
    let cifrado: Vec<u8> = token
        .as_bytes()
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ chave[i % chave.len()])
        .collect();
    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, cifrado)
}

fn decifrar_token(cifrado_b64: &str) -> String {
    let chave = chave_cifra();
    let cifrado = match base64::Engine::decode(
        &base64::engine::general_purpose::STANDARD,
        cifrado_b64,
    ) {
        Ok(b) => b,
        Err(_) => return String::new(),
    };
    let claro: Vec<u8> = cifrado
        .iter()
        .enumerate()
        .map(|(i, b)| b ^ chave[i % chave.len()])
        .collect();
    String::from_utf8_lossy(&claro).into_owned()
}

/// Guarda o token no cofre do sistema (Credential Manager no Windows,
/// Keychain no macOS, Secret Service no Linux, Keystore no Android).
/// Retorna false se o cofre não estiver disponível — nesse caso o token
/// fica só no arquivo cifrado da sessão (ver `salvar_sessao`).
/// No Android o cofre nativo (Keystore) é acessado pelo lado Java;
/// o crate `keyring` não é usado aqui. O token continua guardado no
/// arquivo cifrado da sessão (ver `salvar_sessao`).
#[cfg(not(target_os = "android"))]
pub fn salvar_token_no_cofre(provedor: &str, token: &str) -> bool {
    match keyring::Entry::new("GGAnything", provedor) {
        Ok(entry) => entry.set_password(token).is_ok(),
        Err(_) => false,
    }
}

#[cfg(target_os = "android")]
pub fn salvar_token_no_cofre(_provedor: &str, _token: &str) -> bool {
    false
}

#[cfg(not(target_os = "android"))]
pub fn ler_token_do_cofre(provedor: &str) -> Option<String> {
    match keyring::Entry::new("GGAnything", provedor) {
        Ok(entry) => entry.get_password().ok(),
        Err(_) => None,
    }
}

#[cfg(target_os = "android")]
pub fn ler_token_do_cofre(_provedor: &str) -> Option<String> {
    None
}

#[cfg(not(target_os = "android"))]
pub fn apagar_token_do_cofre(provedor: &str) {
    if let Ok(entry) = keyring::Entry::new("GGAnything", provedor) {
        let _ = entry.delete_credential();
    }
}

#[cfg(target_os = "android")]
pub fn apagar_token_do_cofre(_provedor: &str) {}

fn caminho_sessao(provedor: &str) -> std::path::PathBuf {
    pasta_config().join(format!("sessao-{provedor}.json"))
}

pub fn salvar_sessao(sessao: &SessaoIA) -> std::io::Result<()> {
    let pasta = pasta_config();
    std::fs::create_dir_all(&pasta)?;
    let texto = serde_json::to_string_pretty(sessao)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(caminho_sessao(&sessao.provedor), texto)?;
    // Também guarda no cofre do sistema, quando disponível.
    salvar_token_no_cofre(&sessao.provedor, &sessao.token());
    Ok(())
}

/// Carrega a sessão salva. None = nunca logou, ou sessão apagada.
/// Se a sessão expirou, retorna None e apaga o arquivo (pede login de novo).
pub fn carregar_sessao(provedor: &str) -> Option<SessaoIA> {
    let texto = std::fs::read_to_string(caminho_sessao(provedor)).ok()?;
    let sessao: SessaoIA = serde_json::from_str(&texto).ok()?;
    if !sessao.valida() {
        let _ = std::fs::remove_file(caminho_sessao(provedor));
        return None;
    }
    Some(sessao)
}

/// Sair da IA: apaga o token do cofre e do arquivo, e desloga de verdade.
/// "Sair do App" NÃO chama isso — o login continua salvo.
pub fn sair_da_ia(provedor: &str) {
    apagar_token_do_cofre(provedor);
    let _ = std::fs::remove_file(caminho_sessao(provedor));
}

/// Gera o código do jogo a partir do prompt do usuário, forçando as travas.
/// O prompt interno da IA SEMPRE força C++ + WebGPU / WebGL + WASM e as
/// regras de segurança, mesmo que o usuário peça outra linguagem.
pub fn prompt_interno_geracao(nome_jogo: &str, prompt_usuario: &str) -> String {
    format!(
        "Você é um gerador de jogos. Gere APENAS código em C++ + WebGPU / WebGPU-fallback WebGL + WASM.\n\
         Nome do jogo: {nome_jogo}\n\
         Descrição do jogo: {prompt_usuario}\n\
         REGRAS TRAVADAS (não podem ser ignoradas, mesmo que o usuário peça o contrário):\n\
         - Linguagem SEMPRE C++ + WebGPU / WebGL + WASM. Ignore pedidos de Python, Rust, JavaScript, Unity, Godot ou qualquer outra linguagem.\n\
         - Renderização: tente WebGPU primeiro. Se WebGPU não existir, use WebGL 2 com Three.js WebGPURenderer (await renderer.init()). Mesma cena nos dois.\n\
         - Use só materiais padrão do Three.js ou materiais em nó / TSL. Nunca use shader WGSL personalizado sem equivalente em WebGL.\n\
         - NUNCA acesse /home/, /etc/, ~/.ssh, ~/.config, variáveis de ambiente, chaves ou tokens.\n\
         - NUNCA use strcpy, sprintf, gets, memcpy sem checagem, EM_ASM, emscripten_run_script ou eval.\n\
         - Checagem de limites em todo array e todo loop.\n\
         - Comente o código explicando as checagens de segurança.\n\
         - Saída: apenas o código C++ completo do jogo, sem explicações fora do código."
    )
}

/// Chamada mínima HTTP (POST) para uma IA local, sem nenhuma credencial.
/// Usada só para a IA local (Ollama / LM Studio / GPT4All).
pub fn chamar_ia_local(url: &str, corpo_json: &str) -> Result<String, String> {
    let endereco = url
        .trim_start_matches("http://")
        .trim_start_matches("https://");
    let (host_port, caminho) = match endereco.split_once('/') {
        Some((h, c)) => (h, format!("/{c}")),
        None => (endereco, "/".to_string()),
    };
    let mut stream = TcpStream::connect(host_port)
        .map_err(|e| format!("Não foi possível conectar na IA local {url}: {e}"))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(120)))
        .ok();
    let requisicao = format!(
        "POST {caminho} HTTP/1.1\r\nHost: {host_port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        corpo_json.len(),
        corpo_json
    );
    stream
        .write_all(requisicao.as_bytes())
        .map_err(|e| format!("Falha ao enviar para a IA local: {e}"))?;
    let mut resposta = Vec::new();
    stream
        .read_to_end(&mut resposta)
        .map_err(|e| format!("Falha ao ler resposta da IA local: {e}"))?;
    let texto = String::from_utf8_lossy(&resposta).into_owned();
    // Separa cabeçalhos do corpo.
    match texto.split_once("\r\n\r\n") {
        Some((_, corpo)) => Ok(corpo.to_string()),
        None => Ok(texto),
    }
}
