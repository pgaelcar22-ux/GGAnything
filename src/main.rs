//! main.rs — GG Anything
//! App criador em Rust + WebView (wry). Não é Electron.
//! Janela: "GG Anything - Criador de Jogos".
//! A interface é app/index.html. A comunicação JS -> Rust usa IPC
//! (window.ipc.postMessage). A comunicação Rust -> JS usa
//! webview.evaluate_script("window.__ggResultado(...)").
//!
//! Sair do App NÃO apaga o login da IA (ver ia.rs). Só "Sair da IA" apaga.

use gg_anything::{ia, idioma, pipeline};
use gg_anything::idioma::{idioma_salvo, Idioma};
use serde::Deserialize;
use std::path::PathBuf;
use std::sync::mpsc;
#[cfg(feature = "desktop")]
use tao::{
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};
#[cfg(feature = "desktop")]
use wry::WebViewBuilder;

/// Mensagem que o frontend envia pelo IPC.
#[derive(Debug, Deserialize)]
struct MensagemIpc {
    #[serde(rename = "tipo")]
    tipo: String,
    #[serde(default)]
    idioma: Option<String>,
    #[serde(default)]
    nome_jogo: Option<String>,
    #[serde(default)]
    prompt: Option<String>,
    #[serde(default)]
    alvos: Option<Vec<String>>,
    #[serde(default)]
    icone_base64: Option<String>,
    #[serde(default)]
    icone_nome: Option<String>,
    #[serde(default)]
    provedor: Option<String>,
    #[serde(default)]
    package_id: Option<String>,
}

fn pasta_app() -> PathBuf {
    // app/index.html fica ao lado do executável (app/) ou na pasta atual.
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join("app");
            if p.join("index.html").exists() {
                return p;
            }
        }
    }
    PathBuf::from("app")
}

#[cfg(feature = "desktop")]
fn main() {
    let idioma_inicial = idioma_salvo().map(|i| i.codigo().to_string());
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("GG Anything - Criador de Jogos")
        .with_inner_size(tao::dpi::LogicalSize::new(1100.0, 780.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(900.0, 650.0))
        .build(&event_loop)
        .expect("Não foi possível criar a janela do GG Anything");

    let index = pasta_app().join("index.html");
    let url = format!("file://{}", index.display());
    let idioma_js = idioma_inicial
        .clone()
        .unwrap_or_default();
    let init_script = format!(
        "window.__GG_IDIOMA_SALVO = {idioma_js:?}; window.__GG_VERSAO = '1.0.0';"
    );

    let (tx, rx) = mpsc::channel::<MensagemIpc>();

    let webview = WebViewBuilder::new()
        .with_url(url)
        .with_initialization_script(&init_script)
        .with_ipc_handler(move |request| {
            let corpo = request.body().as_str();
            if let Ok(msg) = serde_json::from_str::<MensagemIpc>(corpo) {
                // Sair do App: fecha o app. NÃO apaga o login da IA.
                if msg.tipo == "sair_app" {
                    std::process::exit(0);
                }
                if msg.tipo == "escolher_idioma" {
                    if let Some(codigo) = &msg.idioma {
                        if let Some(id) = Idioma::de_codigo(codigo) {
                            let _ = idioma::salvar_idioma(id);
                        }
                    }
                    return;
                }
                if msg.tipo == "trocar_idioma" {
                    if let Some(codigo) = &msg.idioma {
                        if let Some(id) = Idioma::de_codigo(codigo) {
                            let _ = idioma::trocar_idioma(id);
                        }
                    }
                    return;
                }
                if msg.tipo == "sair_ia" {
                    if let Some(p) = &msg.provedor {
                        ia::sair_da_ia(p);
                    }
                    return;
                }
                let _ = tx.send(msg);
            }
        })
        .build(&window)
        .expect("Não foi possível criar o WebView do GG Anything");

    // Thread que processa CRIAR JOGO e devolve o resultado por canal.
    // O loop de eventos (dono do WebView) chama evaluate_script.
    let (tx_resultado, rx_resultado) = mpsc::channel::<String>();
    std::thread::spawn(move || {
        while let Ok(msg) = rx.recv() {
            if msg.tipo == "criar_jogo" {
                let resultado = pipeline::criar_jogo(
                    &msg.nome_jogo.clone().unwrap_or_default(),
                    &msg.prompt.clone().unwrap_or_default(),
                    &msg.alvos.clone().unwrap_or_default(),
                    msg.icone_base64.as_deref(),
                    msg.icone_nome.as_deref(),
                    msg.package_id.as_deref(),
                );
                let _ = tx_resultado.send(resultado);
            }
        }
    });

    event_loop.run(move |_event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(
            std::time::Instant::now() + std::time::Duration::from_millis(100),
        );
        while let Ok(resultado) = rx_resultado.try_recv() {
            let js = format!(
                "window.__ggResultado && window.__ggResultado({});",
                serde_json::to_string(&resultado).unwrap_or_else(|_| "\"\"".to_string())
            );
            let _ = webview.evaluate_script(&js);
        }
    });
}

/// Sem a feature "desktop" não há WebView para abrir.
/// O binário explica e sai — a lib e os testes continuam compilando.
#[cfg(not(feature = "desktop"))]
fn main() {
    eprintln!(
        "GG Anything precisa da feature \"desktop\" (WebView wry).\n\
         No Windows, compile com: cargo build --release\n\
         (a feature desktop é padrão e usa o WebView2 do Windows).\n\
         Neste ambiente, rode: cargo test --no-default-features"
    );
    std::process::exit(2);
}
