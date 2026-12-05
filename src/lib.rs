//! GG Anything — biblioteca.
//! Os módulos são usados pelo binário (src/main.rs), pelo Android
//! (src/jni.rs, feature "android") e pelos testes.
//! Nome travado: GG Anything. Linguagem do jogo travada:
//! C++ + WebGPU / WebGL + WASM (ver seguranca::LINGUAGEM_DO_JOGO).

pub mod android;
pub mod apk_template;
pub mod compiler;
pub mod ia;
pub mod idioma;
pub mod jogo;
pub mod packager;
pub mod pipeline;
pub mod seguranca;

#[cfg(feature = "android")]
pub mod jni;
