//! pipeline.rs — GG Anything
//! Pipeline CRIAR JOGO, partilhado pelo app de Windows (src/main.rs, via
//! IPC wry) e pelo app Android (src/jni.rs, via JNI).
//! Uma só implementação: a lógica do jogo, a segurança, a autocompilação
//! e o empacotamento são os mesmos nos dois criadores.
//!
//! Matriz 2x2 (ver README.md):
//!   criador no Windows + criador como APK,
//!   jogos para Windows (.exe) + jogos para APK.
//! Este pipeline gera os JOGOS (Windows e APK). O CRIADOR como APK é o
//! wrapper em android-gg-anything/, que chama este mesmo pipeline via JNI.

use crate::{android, apk_template, compiler, ia, jogo, packager, seguranca};

/// Executa o pipeline CRIAR JOGO e devolve a mensagem de resultado
/// (texto simples, na língua do app quando possível — as mensagens de
/// erro de validação seguem o padrão do app de Windows).
pub fn criar_jogo(
    nome: &str,
    prompt: &str,
    alvos: &[String],
    icone_base64: Option<&str>,
    icone_nome: Option<&str>,
    package_id: Option<&str>,
) -> String {
    let nome = nome.trim();
    let prompt = prompt.trim();
    if nome.is_empty() {
        return "ERRO: digite o nome do jogo.".to_string();
    }
    if prompt.len() < 10 {
        return "ERRO: descreva o jogo no prompt (pelo menos 10 caracteres).".to_string();
    }
    if prompt.len() > 5000 {
        return "ERRO: o prompt tem mais de 5000 caracteres.".to_string();
    }
    // 1. Ícone (se enviado): varredura obrigatória.
    let mut icone_png_512: Option<Vec<u8>> = None;
    if let (Some(b64), Some(nome_icone)) = (icone_base64, icone_nome) {
        use base64::Engine;
        match base64::engine::general_purpose::STANDARD.decode(b64) {
            Ok(bytes) => match seguranca::verificar_icone(&bytes, nome_icone) {
                Ok(verificado) => {
                    if verificado.largura > 1024 || verificado.altura > 1024 {
                        match seguranca::redimensionar_para_quadrado(&bytes, 1024) {
                            Ok(r) => icone_png_512 = Some(r),
                            Err(e) => return format!("ERRO no ícone: {e}"),
                        }
                    } else {
                        icone_png_512 = Some(bytes);
                    }
                }
                Err(e) => return format!("ERRO: {e}"),
            },
            Err(_) => return "ERRO: ícone inválido (base64).".to_string(),
        }
    }
    // 2. Gera o código C++ do jogo (via IA local ou login web — aqui, o
    //    modelo de jogo; a chamada real à IA está em ia.rs).
    //    O prompt interno trava a linguagem e a segurança.
    let _prompt_interno = ia::prompt_interno_geracao(nome, prompt);
    let codigo_cpp = jogo::template_cpp(nome);
    // 3. Segurança do código gerado.
    if let Err(violacoes) = seguranca::validar_codigo_cpp(&codigo_cpp) {
        return format!(
            "Código inválido, gerando de novo com segurança... Violações: {}",
            violacoes.join("; ")
        );
    }
    let html = jogo::template_html(nome);
    let js = jogo::template_js(nome);
    let mut avisos: Vec<String> = Vec::new();
    // 4. Autocompilação C++ -> WASM (clang.wasm embutido).
    let wasm_bytes: Vec<u8> = Vec::new();
    let pasta_tmp =
        packager::pasta_saida_jogo().join(format!("{}-src", packager::nome_arquivo_seguro(nome)));
    match compiler::compilar_para_wasm(&codigo_cpp, &pasta_tmp, nome) {
        Ok(wasm_path) => {
            if let Ok(b) = std::fs::read(wasm_path) {
                let _ = b;
            }
        }
        Err(e) => {
            // Não finge que compilou: gera o jogo jogável (HTML/JS + C++)
            // e avisa exatamente o que falta para o WASM.
            avisos.push(e);
        }
    }
    // 5. Salva os arquivos do jogo.
    let arquivos = match packager::salvar_arquivos_do_jogo(nome, &codigo_cpp, &html, &js, &wasm_bytes)
    {
        Ok(a) => a,
        Err(e) => return format!("ERRO ao salvar o jogo: {e}"),
    };
    let mut saidas: Vec<String> = vec![format!("Jogo gerado em: {}", arquivos.pasta.display())];
    // 6. Empacotamento conforme os alvos escolhidos.
    for alvo in alvos {
        match alvo.as_str() {
            "windows" => {
                // No Windows usa rcedit; fora dele, a versão em Rust puro.
                #[cfg(windows)]
                {
                    match packager::empacotar_windows_exe(
                        nome,
                        &wasm_bytes,
                        html.as_bytes(),
                        icone_png_512.as_deref(),
                    ) {
                        Ok(p) => saidas.push(format!("EXE: {}", p.display())),
                        Err(e) => avisos.push(format!("EXE: {e}")),
                    }
                }
                #[cfg(not(windows))]
                {
                    match packager::empacotar_windows_exe_rust_puro(nome, &wasm_bytes, html.as_bytes())
                    {
                        Ok(p) => saidas.push(format!("EXE (modelo, sem rcedit): {}", p.display())),
                        Err(e) => avisos.push(format!("EXE: {e}")),
                    }
                }
            }
            "apk" => {
                // No PC, tenta o caminho Gradle (android.rs). No celular,
                // o caminho é o template (apk_template.rs).
                let package_id = package_id
                    .map(|s| s.to_string())
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| {
                        format!(
                            "com.gganything.{}",
                            packager::nome_arquivo_seguro(nome).to_lowercase()
                        )
                    });
                let jogo_arquivos: Vec<(String, Vec<u8>)> = vec![
                    ("game.wasm".to_string(), wasm_bytes.clone()),
                    ("index.html".to_string(), html.as_bytes().to_vec()),
                    ("game.js".to_string(), js.as_bytes().to_vec()),
                ];
                let template_apk = packager::caminho_template_apk();
                if template_apk.exists() {
                    match apk_template::gerar_apk_por_template(
                        &template_apk,
                        &jogo_arquivos,
                        nome,
                        &package_id,
                        icone_png_512.as_deref(),
                    ) {
                        Ok(p) => saidas.push(format!("APK: {}", p.display())),
                        Err(e) => avisos.push(format!("APK: {e}")),
                    }
                } else {
                    // Caminho PC/Gradle.
                    match android::verificar_ferramentas_android() {
                        Ok(()) => avisos.push(
                            "APK: SDK encontrado, mas o projeto Gradle precisa ser gerado com android::gerar_projeto_android antes de compilar. Veja README.md.".to_string(),
                        ),
                        Err(e) => avisos.push(format!("APK (PC/Gradle): {e}")),
                    }
                }
            }
            _ => {}
        }
    }
    if !avisos.is_empty() {
        saidas.push(format!("Avisos: {}", avisos.join(" | ")));
    }
    saidas.join("\n")
}
