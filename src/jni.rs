//! jni.rs — GG Anything como APK (o criador, não só o jogo)
//!
//! Ponte JNI entre o wrapper Android (`android-gg-anything/`, Java) e o
//! mesmo núcleo Rust do app de Windows. Não há uma segunda implementação:
//! cada método aqui só converte strings Java <-> Rust e chama o módulo
//! correspondente da biblioteca (`pipeline`, `idioma`, `ia`, `seguranca`).
//!
//! Lado Java (ver `android-gg-anything/app/src/main/java/com/gganything/app/GGBridge.java`):
//!   System.loadLibrary("gg_anything"); // libgg_anything.so, gerada por cargo-ndk
//!   GGBridge.init(filesDir, pastaSaida);
//!   String resultado = GGBridge.criarJogo(nome, prompt, alvosJson, ...);
//!
//! Compilação: feature `android` (`cargo check --features android`).
//! No Windows essa feature não é usada — lá vale `main.rs` + wry.

use std::path::PathBuf;

use jni::objects::{JClass, JString};
use jni::sys::jstring;
use jni::JNIEnv;

use crate::{ia, idioma, pipeline, seguranca};

fn jstr_para_string(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(|v| v.into()).unwrap_or_default()
}

fn string_para_jstr(env: &mut JNIEnv, s: &str) -> jstring {
    match env.new_string(s) {
        Ok(v) => v.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

fn vazio_para_none(s: &str) -> Option<&str> {
    if s.trim().is_empty() {
        None
    } else {
        Some(s)
    }
}

/// Configura as pastas do app no Android (filesDir + pasta de saída),
/// passadas pelo Java. Sem isso, o núcleo usaria as pastas de PC.
#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativeInit(
    mut env: JNIEnv,
    _class: JClass,
    jfiles_dir: JString,
    jsaida: JString,
) {
    let files_dir = jstr_para_string(&mut env, &jfiles_dir);
    let saida = jstr_para_string(&mut env, &jsaida);
    if !files_dir.is_empty() {
        idioma::set_pasta_config_override(PathBuf::from(&files_dir));
    }
    if !saida.is_empty() {
        crate::packager::set_pasta_saida_override(PathBuf::from(saida));
    }
}

#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativeVersao(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    string_para_jstr(&mut env, "1.0.0")
}

#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativePlataforma(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    string_para_jstr(&mut env, "android")
}

#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativeIdiomaSalvo(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let codigo = idioma::idioma_salvo()
        .map(|i| i.codigo().to_string())
        .unwrap_or_default();
    string_para_jstr(&mut env, &codigo)
}

#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativeSalvarIdioma(
    mut env: JNIEnv,
    _class: JClass,
    jcodigo: JString,
) {
    let codigo = jstr_para_string(&mut env, &jcodigo);
    if let Some(id) = idioma::Idioma::de_codigo(&codigo) {
        let _ = idioma::salvar_idioma(id);
    }
}

/// Detecta IA local no celular. Na prática, no Android quase nunca há
/// Ollama/LM Studio rodando no próprio celular — nesse caso devolve "" e
/// a interface usa o login na página oficial (ver ia.rs).
#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativeDetectarIaLocal(
    mut env: JNIEnv,
    _class: JClass,
) -> jstring {
    let texto = ia::detectar_ia_local()
        .map(|f| f.rotulo())
        .unwrap_or_default();
    string_para_jstr(&mut env, &texto)
}

#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativeUrlLoginOficial(
    mut env: JNIEnv,
    _class: JClass,
    jprovedor: JString,
) -> jstring {
    let provedor = jstr_para_string(&mut env, &jprovedor);
    string_para_jstr(&mut env, ia::url_login_oficial(&provedor))
}

#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativeSairIa(
    mut env: JNIEnv,
    _class: JClass,
    jprovedor: JString,
) {
    let provedor = jstr_para_string(&mut env, &jprovedor);
    ia::sair_da_ia(&provedor);
}

/// Varredura do ícone (mesma de `seguranca::verificar_icone`).
/// Devolve "OK" ou "ERRO: ...".
#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativeVerificarIcone(
    mut env: JNIEnv,
    _class: JClass,
    jbase64: JString,
    jnome: JString,
) -> jstring {
    let b64 = jstr_para_string(&mut env, &jbase64);
    let nome = jstr_para_string(&mut env, &jnome);
    use base64::Engine;
    let resultado = match base64::engine::general_purpose::STANDARD.decode(&b64) {
        Ok(bytes) => match seguranca::verificar_icone(&bytes, &nome) {
            Ok(_) => "OK".to_string(),
            Err(e) => format!("ERRO: {e}"),
        },
        Err(_) => "ERRO: ícone inválido (base64).".to_string(),
    };
    string_para_jstr(&mut env, &resultado)
}

/// Pipeline CRIAR JOGO completo (o mesmo do Windows).
/// `alvos_json`: JSON como ["windows","apk"] — no Android, "windows"
/// gera o .exe por modelo pronto (não roda no celular, serve para baixar).
#[no_mangle]
pub extern "system" fn Java_com_gganything_app_GGBridge_nativeCriarJogo(
    mut env: JNIEnv,
    _class: JClass,
    jnome: JString,
    jprompt: JString,
    jalvos_json: JString,
    jicone_base64: JString,
    jicone_nome: JString,
    jpackage_id: JString,
) -> jstring {
    let nome = jstr_para_string(&mut env, &jnome);
    let prompt = jstr_para_string(&mut env, &jprompt);
    let alvos_json = jstr_para_string(&mut env, &jalvos_json);
    let icone_base64 = jstr_para_string(&mut env, &jicone_base64);
    let icone_nome = jstr_para_string(&mut env, &jicone_nome);
    let package_id = jstr_para_string(&mut env, &jpackage_id);
    let alvos: Vec<String> = serde_json::from_str(&alvos_json).unwrap_or_else(|_| {
        alvos_json
            .split(',')
            .map(|s| s.trim().trim_matches('"').to_string())
            .filter(|s| !s.is_empty())
            .collect()
    });
    let resultado = pipeline::criar_jogo(
        &nome,
        &prompt,
        &alvos,
        vazio_para_none(&icone_base64),
        vazio_para_none(&icone_nome),
        vazio_para_none(&package_id),
    );
    string_para_jstr(&mut env, &resultado)
}
