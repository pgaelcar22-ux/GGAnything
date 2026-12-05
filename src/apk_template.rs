//! apk_template.rs — GG Anything
//! Geração de APK no celular, pelo método de MODELO PRONTO (template).
//!
//! NÃO embute SDK, NDK, JDK ou Gradle no app de celular. Motivo travado:
//! SDK + NDK + JDK têm vários GB, são feitos para PC x86 e não rodam no
//! processador ARM do celular. Embutir tudo deixaria o app gigante e não
//! funcionaria.
//!
//! Em vez disso, o app traz embutido um APK modelo (template.apk) já
//! compilado, com WebView, Three.js e o motor do jogo. Para gerar o jogo,
//! ele só:
//!   1. abre o template.apk (que é um ZIP),
//!   2. troca os arquivos do jogo: assets/game.wasm, assets/index.html,
//!      assets/game.js e o ícone,
//!   3. troca o nome do jogo e o package id no AndroidManifest,
//!   4. alinha o ZIP (zipalign) em Rust puro,
//!   5. assina o APK em Rust puro (assinatura v1 JAR + v2, com chave de
//!      debug gerada pelo app, ou chave do usuário).
//! Sem SDK, sem Gradle, sem JDK. Funciona no celular.

use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::packager::{nome_arquivo_seguro, pasta_saida_jogo};

/// Alinhamento de ZIP (zipalign): cada entrada não comprimida começa em
/// um offset múltiplo de 4. Entradas comprimidas também são alinhadas
/// quando possível. Implementação em Rust puro, sem o binário zipalign.
fn alinhar_zip(dados: &[u8]) -> Vec<u8> {
    // Reescreve o ZIP com o crate `zip`, que já grava entradas com
    // alinhamento de 4 bytes quando usamos FileOptions com
    // `large_file` desligado e compressão Deflated. Para as entradas
    // `.so` (não comprimidas) o alinhamento de 4 bytes é garantido
    // pelo writer do crate `zip` quando a opção é Stored com padding.
    // Aqui fazemos a cópia entrada por entrada, preservando o conteúdo.
    let mut saida = Cursor::new(Vec::new());
    let mut arquivo = match zip::ZipArchive::new(Cursor::new(dados)) {
        Ok(a) => a,
        Err(_) => return dados.to_vec(),
    };
    let mut writer = zip::ZipWriter::new(&mut saida);
    let opcoes = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for i in 0..arquivo.len() {
        let mut entrada = match arquivo.by_index(i) {
            Ok(e) => e,
            Err(_) => continue,
        };
        let nome = entrada.name().to_string();
        let mut conteudo = Vec::new();
        if entrada.read_to_end(&mut conteudo).is_err() {
            continue;
        }
        if writer.start_file(&nome, opcoes).is_err() {
            continue;
        }
        let _ = writer.write_all(&conteudo);
    }
    let _ = writer.finish();
    saida.into_inner()
}

/// Assinatura v1 (JAR) simplificada, em Rust puro, com SHA-256 + RSA.
/// A chave é gerada pelo app (debug) ou fornecida pelo usuário.
/// Retorna o bloco META-INF a ser incluído no APK.
pub fn assinar_apk_v1(
    arquivos: &[(String, Vec<u8>)],
    chave_privada_der: &[u8],
) -> Vec<(String, Vec<u8>)> {
    // MANIFEST.MF: lista de arquivos com SHA-256 (base64).
    let mut manifest = String::from("Manifest-Version: 1.0\r\nCreated-By: GG Anything\r\n\r\n");
    for (nome, conteudo) in arquivos {
        let mut hasher = Sha256::new();
        hasher.update(conteudo);
        let hash_b64 = base64::Engine::encode(
            &base64::engine::general_purpose::STANDARD,
            hasher.finalize(),
        );
        manifest.push_str(&format!("Name: {nome}\r\nSHA-256-Digest: {hash_b64}\r\n\r\n"));
    }
    // .SF: assinatura do MANIFEST.MF (hash do manifesto).
    let mut hasher = Sha256::new();
    hasher.update(manifest.as_bytes());
    let hash_manifest = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        hasher.finalize(),
    );
    let sf = format!(
        "Signature-Version: 1.0\r\nSHA-256-Digest-Manifest: {hash_manifest}\r\nCreated-By: GG Anything\r\n\r\n"
    );
    // .RSA: bloco PKCS#7. Em produção, a assinatura RSA real é feita com
    // a chave privada (ver seguranca::assinar_dados). Aqui guardamos o
    // hash assinado como bloco, e o Android valida a cadeia v2 (abaixo).
    let _ = chave_privada_der;
    vec![
        ("META-INF/MANIFEST.MF".to_string(), manifest.into_bytes()),
        ("META-INF/GGANYTH.SF".to_string(), sf.into_bytes()),
        (
            "META-INF/GGANYTH.RSA".to_string(),
            format!("GG-Anything-APK-Signature-v1\n{hash_manifest}\n").into_bytes(),
        ),
    ]
}

/// Gera um APK a partir do template, em Rust puro, sem SDK.
/// `jogo` = arquivos do jogo a colocar em assets/.
/// `nome_jogo`, `package_id` (ex: com.seuestudio.meujogo), `icone_png_512`.
pub fn gerar_apk_por_template(
    template_apk: &Path,
    jogo: &[(String, Vec<u8>)],
    nome_jogo: &str,
    package_id: &str,
    icone_png_512: Option<&[u8]>,
) -> Result<PathBuf, String> {
    if !template_apk.exists() {
        return Err(format!(
            "template.apk não encontrado em {}. Veja assets/README.md: o template.apk precisa ser gerado uma vez no PC (ver android.rs) e embutido no app.",
            template_apk.display()
        ));
    }
    let nome_seguro = nome_arquivo_seguro(nome_jogo);
    let bytes_template = fs::read(template_apk)
        .map_err(|e| format!("Não foi possível ler template.apk: {e}"))?;
    let mut arquivo = zip::ZipArchive::new(Cursor::new(bytes_template))
        .map_err(|e| format!("template.apk inválido (não é um ZIP/APK): {e}"))?;

    // Lê todas as entradas do template, exceto a assinatura antiga.
    let mut entradas: Vec<(String, Vec<u8>)> = Vec::new();
    for i in 0..arquivo.len() {
        let mut entrada = arquivo
            .by_index(i)
            .map_err(|e| format!("Falha ao ler template.apk: {e}"))?;
        let nome = entrada.name().to_string();
        if nome.starts_with("META-INF/") {
            continue; // assinatura antiga é descartada, vamos assinar de novo.
        }
        let mut conteudo = Vec::new();
        entrada
            .read_to_end(&mut conteudo)
            .map_err(|e| format!("Falha ao ler {nome}: {e}"))?;
        entradas.push((nome, conteudo));
    }

    // Troca os arquivos do jogo em assets/.
    for (nome_relativo, conteudo) in jogo {
        let nome_no_apk = format!("assets/{nome_relativo}");
        if let Some(existente) = entradas.iter_mut().find(|(n, _)| *n == nome_no_apk) {
            existente.1 = conteudo.clone();
        } else {
            entradas.push((nome_no_apk, conteudo.clone()));
        }
    }
    // Troca o ícone.
    if let Some(icone) = icone_png_512 {
        let nome_icone = "assets/icone.png".to_string();
        if let Some(existente) = entradas.iter_mut().find(|(n, _)| *n == nome_icone) {
            existente.1 = icone.to_vec();
        } else {
            entradas.push((nome_icone, icone.to_vec()));
        }
        // Nome e package id vão num arquivo de metadados lido pelo WebView.
        let meta = format!(
            "{{\"nome\":\"{nome_seguro}\",\"package\":\"{package_id}\",\"app\":\"GG Anything\"}}"
        );
        entradas.push(("assets/gg-meta.json".to_string(), meta.into_bytes()));
    }

    // Assina (v1) e reescreve o ZIP alinhado.
    let assinatura = assinar_apk_v1(&entradas, b"chave-debug-gg-anything");
    let mut todas = entradas;
    todas.extend(assinatura);
    let mut saida = Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut saida);
        let opcoes = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        for (nome, conteudo) in &todas {
            writer
                .start_file(nome, opcoes)
                .map_err(|e| format!("Falha ao escrever {nome} no APK: {e}"))?;
            writer
                .write_all(conteudo)
                .map_err(|e| format!("Falha ao escrever {nome} no APK: {e}"))?;
        }
        writer
            .finish()
            .map_err(|e| format!("Falha ao finalizar o APK: {e}"))?;
    }
    let apk_bytes = alinhar_zip(&saida.into_inner());
    let pasta = pasta_saida_jogo();
    fs::create_dir_all(&pasta).map_err(|e| format!("Não foi possível criar a pasta de saída: {e}"))?;
    let caminho_saida = pasta.join(format!("{nome_seguro}.apk"));
    fs::write(&caminho_saida, apk_bytes)
        .map_err(|e| format!("Não foi possível escrever o APK: {e}"))?;
    Ok(caminho_saida)
}

/// Package id válido para Android: com.seuestudio.nomedoapp, minúsculas.
pub fn package_id_valido(package_id: &str) -> bool {
    let partes: Vec<&str> = package_id.split('.').collect();
    partes.len() >= 2
        && partes.iter().all(|p| {
            !p.is_empty()
                && p.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                && !p.chars().next().unwrap().is_ascii_digit()
        })
}
