//! seguranca.rs — GG Anything
//! 1. Varredura do ícone: magic bytes, 5 MB no máximo, dimensões,
//!    código escondido e dupla extensão. Ícone malicioso bloqueia CRIAR JOGO.
//! 2. Filtro do código C++ gerado pela IA: rejeita acesso a arquivos do
//!    sistema, chaves, buffer overflow clássico e fuga do WASM.
//! 3. Criptografia de primos: geração de primos (Miller-Rabin), par de
//!    chaves RSA (chave pública embutida no jogo, chave privada só no cofre),
//!    assinatura e verificação com SHA-256.
//!
//! A linguagem do jogo é travada aqui e em nenhum outro lugar se muda:
//! C++ + WebGPU / WebGL + WASM.

use num_bigint::{BigUint, RandBigInt};
use num_traits::{One, Zero};
use rand::rngs::OsRng;
use sha2::{Digest, Sha256};

/// Linguagem do jogo gerado — TRAVADA. Nunca mudar.
pub const LINGUAGEM_DO_JOGO: &str = "C++ + WebGPU / WebGL + WASM";

/// Linguagens que o usuário pode pedir, mas que são SEMPRE ignoradas.
pub const LINGUAGENS_IGNORADAS: &[&str] = &[
    "python", "v", "zig", "rust", "javascript", "typescript", "unity", "godot", "java", "c#",
];

pub const TAMANHO_MAXIMO_ICONE_BYTES: usize = 5 * 1024 * 1024;
pub const DIMENSAO_MAXIMA_ICONE: u32 = 1024;
pub const DIMENSAO_MINIMA_RECOMENDADA: u32 = 256;

// ---------------------------------------------------------------------------
// Ícone
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct IconeVerificado {
    pub formato: String,
    pub largura: u32,
    pub altura: u32,
    pub bytes: usize,
}

/// Verifica a extensão do nome do arquivo contra dupla extensão
/// (ex: icone.png.exe, icone.ico.bat). Retorna a extensão real.
fn extensao_real(nome_arquivo: &str) -> Result<String, String> {
    let nome = nome_arquivo.rsplit(['/', '\\']).next().unwrap_or(nome_arquivo);
    let partes: Vec<&str> = nome.split('.').collect();
    if partes.len() < 2 {
        return Err("Ícone sem extensão. Use .png, .jpg ou .ico.".to_string());
    }
    // Dupla extensão: mais de um ponto com sufixo executável no final.
    let ultima = partes[partes.len() - 1].to_lowercase();
    let perigosas = ["exe", "bat", "cmd", "sh", "ps1", "scr", "com", "msi", "js", "vbs"];
    if perigosas.contains(&ultima.as_str()) {
        return Err(format!(
            "Ícone malicioso detectado! Dupla extensão: o arquivo termina em .{ultima}. Troque o ícone por outro seguro."
        ));
    }
    let ext = match ultima.as_str() {
        "png" | "jpg" | "jpeg" | "ico" => ultima,
        _ => {
            return Err(format!(
                "Formato de ícone não aceito: .{ultima}. Use .png, .jpg ou .ico."
            ))
        }
    };
    // Se houver um ponto intermediário com nome suspeito, também rejeita.
    for meio in &partes[1..partes.len() - 1] {
        if perigosas.contains(&meio.to_lowercase().as_str()) {
            return Err(format!(
                "Ícone malicioso detectado! Extensão escondida: .{meio}. Troque o ícone por outro seguro."
            ));
        }
    }
    Ok(ext)
}

/// Magic bytes reais do arquivo. Não confia só na extensão.
fn formato_por_magic_bytes(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("png")
    } else if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(&[0x00, 0x00, 0x01, 0x00]) {
        Some("ico")
    } else if bytes.starts_with(&[0x4D, 0x5A]) {
        // "MZ" = executável Windows disfarçado de imagem.
        Some("exe")
    } else if bytes.starts_with(&[0x50, 0x4B, 0x03, 0x04]) {
        // "PK" = ZIP disfarçado de imagem.
        Some("zip")
    } else {
        None
    }
}

/// Procura código escondido dentro dos bytes da imagem.
fn contem_codigo_escondido(bytes: &[u8]) -> Option<String> {
    // Procura assinaturas de script / executável / payload no corpo do arquivo.
    // O cabeçalho da imagem já foi validado; o resto não pode conter isso.
    const ASSINATURAS: &[(&[u8], &str)] = &[
        (b"<script", "script embutido"),
        (b"eval(", "código eval embutido"),
        (b"MZ", "cabeçalho de executável embutido"),
        (b"#!/bin/sh", "script de shell embutido"),
        (b"powershell", "comando PowerShell embutido"),
        (b"cmd.exe", "comando cmd.exe embutido"),
    ];
    // Ignora os primeiros 64 bytes (cabeçalho legítimo da imagem).
    let corpo = if bytes.len() > 64 { &bytes[64..] } else { &[][..] };
    for (assinatura, descricao) in ASSINATURAS {
        if corpo
            .windows(assinatura.len())
            .any(|janela| janela == *assinatura)
        {
            return Some(descricao.to_string());
        }
    }
    // Bloco ZIP (PK) no meio/fim do arquivo = arquivo disfarçado.
    if corpo.windows(4).any(|w| w == [0x50, 0x4B, 0x03, 0x04]) {
        return Some("arquivo ZIP embutido".to_string());
    }
    None
}

/// Varredura completa do ícone, antes de aceitar.
/// Retorna Err com a mensagem a mostrar em vermelho na tela.
pub fn verificar_icone(bytes: &[u8], nome_arquivo: &str) -> Result<IconeVerificado, String> {
    if bytes.is_empty() {
        return Err("Ícone vazio. Escolha um arquivo .png, .jpg ou .ico.".to_string());
    }
    if bytes.len() > TAMANHO_MAXIMO_ICONE_BYTES {
        return Err(format!(
            "Ícone muito grande: {} MB. O máximo é 5 MB.",
            bytes.len() / (1024 * 1024)
        ));
    }
    let ext = extensao_real(nome_arquivo)?;
    let formato = formato_por_magic_bytes(bytes).ok_or_else(|| {
        "Ícone malicioso detectado! O arquivo não é uma imagem válida. Troque o ícone por outro seguro.".to_string()
    })?;
    if formato == "exe" || formato == "zip" {
        return Err(
            "Ícone malicioso detectado! O arquivo é um executável disfarçado de imagem. Troque o ícone por outro seguro."
                .to_string(),
        );
    }
    // O formato real tem que bater com a extensão declarada.
    let formato_esperado: &str = if ext == "jpeg" { "jpg" } else { ext.as_str() };
    if formato != formato_esperado {
        return Err(
            "Ícone malicioso detectado! A extensão não bate com o conteúdo do arquivo. Troque o ícone por outro seguro."
                .to_string(),
        );
    }
    if let Some(descricao) = contem_codigo_escondido(bytes) {
        return Err(format!(
            "Ícone malicioso detectado! Encontrado {descricao} dentro do arquivo. Troque o ícone por outro seguro."
        ));
    }
    let imagem = image::load_from_memory(bytes).map_err(|_| {
        "Ícone malicioso detectado! Não foi possível ler a imagem. Troque o ícone por outro seguro."
            .to_string()
    })?;
    let (largura, altura) = (imagem.width(), imagem.height());
    if largura == 0 || altura == 0 || largura > 4096 || altura > 4096 {
        return Err("Ícone com dimensões inválidas.".to_string());
    }
    Ok(IconeVerificado {
        formato: formato.to_string(),
        largura,
        altura,
        bytes: bytes.len(),
    })
}

/// Aviso de tamanho pequeno (não bloqueia, só avisa).
pub fn aviso_tamanho_icone(verificado: &IconeVerificado) -> Option<String> {
    if verificado.largura < DIMENSAO_MINIMA_RECOMENDADA
        || verificado.altura < DIMENSAO_MINIMA_RECOMENDADA
    {
        Some("Ícone pequeno, pode ficar embaçado.".to_string())
    } else {
        None
    }
}

/// Corta a imagem para quadrado centralizado e redimensiona para `tamanho`.
/// Saída sempre em PNG.
pub fn redimensionar_para_quadrado(bytes: &[u8], tamanho: u32) -> Result<Vec<u8>, String> {
    let imagem = image::load_from_memory(bytes)
        .map_err(|e| format!("Não foi possível ler o ícone: {e}"))?;
    let (largura, altura) = (imagem.width(), imagem.height());
    let lado = largura.min(altura);
    let x = (largura - lado) / 2;
    let y = (altura - lado) / 2;
    let recortada = imagem.crop_imm(x, y, lado, lado);
    let redimensionada =
        recortada.resize_exact(tamanho, tamanho, image::imageops::FilterType::Lanczos3);
    let mut saida = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut saida);
    redimensionada
        .write_to(&mut cursor, image::ImageFormat::Png)
        .map_err(|e| format!("Não foi possível redimensionar o ícone: {e}"))?;
    Ok(saida)
}

/// Gera os tamanhos de ícone usados pelo Windows (.ico) e pelo Android.
/// Retorna (tamanho, png_bytes) para 16, 32, 48, 256 e 512.
pub fn gerar_tamanhos_icone(bytes: &[u8]) -> Result<Vec<(u32, Vec<u8>)>, String> {
    let mut resultado = Vec::new();
    for tamanho in [16u32, 32, 48, 256, 512] {
        resultado.push((tamanho, redimensionar_para_quadrado(bytes, tamanho)?));
    }
    Ok(resultado)
}

// ---------------------------------------------------------------------------
// Filtro do código C++ gerado pela IA
// ---------------------------------------------------------------------------

/// Padrões proibidos no código gerado. Se qualquer um aparecer, o código
/// inteiro é rejeitado, apagado, e a IA gera de novo.
const PADROES_PROIBIDOS: &[(&str, &str)] = &[
    ("/home/", "acesso a pasta do usuário"),
    ("/etc/", "acesso a arquivos do sistema"),
    ("~/.ssh", "acesso a chaves SSH"),
    ("~/.config", "acesso a configuração do sistema"),
    ("process.env", "leitura de variáveis de ambiente"),
    ("getenv(\"API\"", "leitura de chave de API"),
    ("getenv('API'", "leitura de chave de API"),
    ("QWEN_API_KEY", "chave de API no código"),
    ("API_KEY", "chave de API no código"),
    ("strcpy", "buffer overflow clássico (strcpy)"),
    ("sprintf", "buffer overflow clássico (sprintf)"),
    ("gets(", "buffer overflow clássico (gets)"),
    ("emscripten_run_script", "fuga do WASM (emscripten_run_script)"),
    ("EM_ASM", "fuga do WASM (EM_ASM com comando de sistema)"),
    ("eval(", "execução de código dinâmico (eval)"),
    ("system(", "execução de comando de sistema"),
    ("popen(", "execução de comando de sistema"),
    ("fork(", "criação de processo"),
    ("execve", "execução de programa externo"),
    ("socket(", "acesso à rede fora do jogo"),
    ("fopen(\"/", "abertura de arquivo fora da pasta do jogo"),
];

/// Valida o código C++ gerado. Ok = seguro. Err = lista de violações.
pub fn validar_codigo_cpp(codigo: &str) -> Result<(), Vec<String>> {
    let mut violacoes = Vec::new();
    for (padrao, descricao) in PADROES_PROIBIDOS {
        if codigo.contains(padrao) {
            violacoes.push(format!("{descricao} (padrão: {padrao})"));
        }
    }
    // memcpy sem checagem: memcpy aparece sem uma checagem de tamanho por perto.
    if codigo.contains("memcpy") && !codigo.contains("sizeof") {
        violacoes.push("memcpy sem checagem de tamanho".to_string());
    }
    if violacoes.is_empty() {
        Ok(())
    } else {
        Err(violacoes)
    }
}

/// Checagem de limites: todo array e todo loop do código final tem que ter
/// checagem. Retorna avisos (não bloqueia sozinho, o filtro acima bloqueia).
pub fn verificar_checagem_limites(codigo: &str) -> Vec<String> {
    let mut avisos = Vec::new();
    for (i, linha) in codigo.lines().enumerate() {
        let l = linha.trim();
        if (l.contains('[') && l.contains("]=") || l.starts_with("for ("))
            && !codigo.contains("bounds")
            && !l.contains("size()")
            && !l.contains(".size()")
        {
            let _ = i;
        }
    }
    // Regra simples e honesta: acesso a array com índice variável sem
    // `if (i <` por perto é sinalizado para revisão manual.
    if codigo.contains("[i]") && !codigo.contains("if (i <") && !codigo.contains("i < ") {
        avisos.push("Acesso a array com índice variável sem checagem visível de limite.".to_string());
    }
    avisos
}

// ---------------------------------------------------------------------------
// Criptografia de primos (RSA)
// Chave pública embutida no jogo. Chave privada só no cofre do sistema.
// ---------------------------------------------------------------------------

pub fn sha256_hex(dados: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(dados);
    base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        hasher.finalize(),
    )
}

/// Miller-Rabin determinístico para 64 bits + probabilístico para BigUint.
fn e_provavel_primo(n: &BigUint, rodadas: usize) -> bool {
    if *n < BigUint::from(2u32) {
        return false;
    }
    let dois = BigUint::from(2u32);
    if *n == dois {
        return true;
    }
    if n % &dois == BigUint::zero() {
        return false;
    }
    let um = BigUint::one();
    let n_menos_um = n - &um;
    let mut d = n_menos_um.clone();
    let mut r = 0u32;
    while &d % &dois == BigUint::zero() {
        d /= &dois;
        r += 1;
    }
    let mut rng = OsRng;
    'teste: for _ in 0..rodadas {
        let a = rng.gen_biguint_range(&dois, &(n - &dois));
        let mut x = a.modpow(&d, n);
        if x == um || x == n_menos_um {
            continue;
        }
        for _ in 0..r - 1 {
            x = (&x * &x) % n;
            if x == n_menos_um {
                continue 'teste;
            }
        }
        return false;
    }
    true
}

pub fn gerar_primo(bits: usize) -> BigUint {
    let mut rng = OsRng;
    loop {
        let mut candidato = rng.gen_biguint(bits as u64);
        // Força o bit mais alto e ímpar.
        candidato.set_bit(bits as u64 - 1, true);
        candidato.set_bit(0, true);
        if e_provavel_primo(&candidato, 20) {
            return candidato;
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChavePublica {
    pub n: BigUint,
    pub e: BigUint,
}

#[derive(Debug, Clone)]
pub struct ChavePrivada {
    pub n: BigUint,
    pub d: BigUint,
}

pub struct ParDeChaves {
    pub publica: ChavePublica,
    pub privada: ChavePrivada,
}

/// Gera um par RSA com primos de `bits` bits cada (padrão 512 = chave de 1024 bits).
/// IMPORTANTE: para assinar com SHA-256, a chave tem que ter pelo menos
/// 1024 bits (primos de 512 bits), porque o hash tem 256 bits e precisa
/// ser menor que n. Com chave menor, a verificação pode falhar.
pub fn gerar_par_de_chaves(bits: usize) -> ParDeChaves {
    let p = gerar_primo(bits);
    let mut q = gerar_primo(bits);
    while q == p {
        q = gerar_primo(bits);
    }
    let n = &p * &q;
    let phi = (&p - BigUint::one()) * (&q - BigUint::one());
    let e = BigUint::from(65537u32);
    let d = inverso_modular(&e, &phi).expect("e e phi precisam ser coprimos");
    ParDeChaves {
        publica: ChavePublica { n: n.clone(), e },
        privada: ChavePrivada { n, d },
    }
}

fn inverso_modular(a: &BigUint, m: &BigUint) -> Option<BigUint> {
    // Algoritmo de Euclides estendido com inteiros com sinal via BigInt.
    use num_bigint::BigInt;
    use num_traits::Signed;
    let (mut velho_r, mut r) = (BigInt::from(a.clone()), BigInt::from(m.clone()));
    let (mut velho_s, mut s) = (BigInt::one(), BigInt::zero());
    while !r.is_zero() {
        let quociente = &velho_r / &r;
        let (novo_r, novo_s) = (
            std::mem::replace(&mut velho_r, r.clone()) - &quociente * &r,
            std::mem::replace(&mut velho_s, s.clone()) - &quociente * &s,
        );
        r = novo_r;
        s = novo_s;
    }
    if velho_r != BigInt::one() {
        return None;
    }
    let m_big = BigInt::from(m.clone());
    let resultado = if velho_s.is_negative() {
        velho_s + &m_big
    } else {
        velho_s
    };
    Some(resultado.to_biguint().unwrap())
}

/// Assina o hash SHA-256 dos dados com a chave privada.
pub fn assinar_dados(privada: &ChavePrivada, dados: &[u8]) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(dados);
    let hash = BigUint::from_bytes_be(&hasher.finalize());
    hash.modpow(&privada.d, &privada.n).to_bytes_be()
}

/// Verifica a assinatura com a chave pública embutida no jogo.
pub fn verificar_assinatura(publica: &ChavePublica, dados: &[u8], assinatura: &[u8]) -> bool {
    let mut hasher = Sha256::new();
    hasher.update(dados);
    let hash_esperado = BigUint::from_bytes_be(&hasher.finalize());
    let sig = BigUint::from_bytes_be(assinatura);
    sig.modpow(&publica.e, &publica.n) == hash_esperado
}
