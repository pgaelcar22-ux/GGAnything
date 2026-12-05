//! Testes do pipeline CRIAR JOGO partilhado (Windows + Android).
//! Só casos de validação (sem escrever arquivos): o pipeline completo
//! é o mesmo usado por main.rs (Windows) e por jni.rs (Android).

use gg_anything::pipeline::criar_jogo;

#[test]
fn criar_jogo_rejeita_nome_vazio() {
    let r = criar_jogo("", "um jogo de corrida 3d com carros", &[], None, None, None);
    assert!(r.contains("ERRO"), "{r}");
}

#[test]
fn criar_jogo_rejeita_prompt_curto() {
    let r = criar_jogo("Meu Jogo", "curto", &[], None, None, None);
    assert!(r.contains("ERRO"), "{r}");
}

#[test]
fn criar_jogo_rejeita_prompt_grande_demais() {
    let prompt = "x".repeat(5001);
    let r = criar_jogo("Meu Jogo", &prompt, &[], None, None, None);
    assert!(r.contains("ERRO"), "{r}");
}
