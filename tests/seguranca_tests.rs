//! Testes de segurança do GG Anything.
//! Rode com: cargo test

use gg_anything::seguranca::{
    gerar_par_de_chaves, validar_codigo_cpp, verificar_assinatura, verificar_icone,
};
use gg_anything::apk_template::package_id_valido;
use gg_anything::idioma::Idioma;

#[test]
fn linguagem_do_jogo_travada() {
    assert_eq!(
        gg_anything::seguranca::LINGUAGEM_DO_JOGO,
        "C++ + WebGPU / WebGL + WASM"
    );
}

#[test]
fn codigo_seguro_passa() {
    let codigo = "int main() { float x[10]; for (int i = 0; i < 10; i++) { x[i] = 0; } return 0; }";
    assert!(validar_codigo_cpp(codigo).is_ok());
}

#[test]
fn codigo_com_strcpy_e_rejeitado() {
    let codigo = "char buf[10]; strcpy(buf, entrada);";
    assert!(validar_codigo_cpp(codigo).is_err());
}

#[test]
fn codigo_com_chave_api_e_rejeitado() {
    let codigo = "const char* k = getenv(\"API\");";
    assert!(validar_codigo_cpp(codigo).is_err());
}

#[test]
fn codigo_com_em_asm_e_rejeitado() {
    let codigo = "EM_ASM({ console.log(1); });";
    assert!(validar_codigo_cpp(codigo).is_err());
}

#[test]
fn icone_exe_disfarcado_e_rejeitado() {
    let mut bytes = vec![0x4D, 0x5A]; // MZ
    bytes.extend_from_slice(&[0u8; 100]);
    assert!(verificar_icone(&bytes, "icone.png").is_err());
}

#[test]
fn icone_dupla_extensao_e_rejeitado() {
    let bytes = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0];
    assert!(verificar_icone(&bytes, "icone.png.exe").is_err());
}

#[test]
fn package_id_valido_teste() {
    assert!(package_id_valido("com.seuestudio.meujogo"));
    assert!(!package_id_valido("MeuJogo"));
    assert!(!package_id_valido("com.123abc.jogo"));
}

#[test]
fn idioma_de_codigo() {
    assert_eq!(Idioma::de_codigo("pt"), Some(Idioma::Pt));
    assert_eq!(Idioma::de_codigo("en"), Some(Idioma::En));
    assert_eq!(Idioma::de_codigo("es"), Some(Idioma::Es));
    assert_eq!(Idioma::de_codigo("xx"), None);
}

#[test]
fn assinatura_rsa_verifica() {
    let par = gerar_par_de_chaves(512); // chave de 1024 bits: n > hash SHA-256 (256 bits), obrigatório para a assinatura verificar sempre.
    let dados = b"codigo do jogo";
    let assinatura = gg_anything::seguranca::assinar_dados(&par.privada, dados);
    assert!(verificar_assinatura(&par.publica, dados, &assinatura));
    assert!(!verificar_assinatura(&par.publica, b"outro codigo", &assinatura));
}
