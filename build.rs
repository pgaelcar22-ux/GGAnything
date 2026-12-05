//! build.rs — GG Anything
//! No Windows, embute o ícone do app (assets/icone.ico) e os metadados
//! do executável com winres. Em outros sistemas, não faz nada.
//! O ícone é um joystick com as letras GG (ver assets/icone.svg).

#[cfg(windows)]
fn main() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/icone.ico")
        .set("ProductName", "GG Anything")
        .set("FileDescription", "GG Anything - Crie seu jogo sem programar")
        .set("FileVersion", "1.0.0")
        .set("ProductVersion", "1.0.0")
        .set("CompanyName", "GG Anything")
        .set("LegalCopyright", "GG Anything");
    if let Err(e) = res.compile() {
        eprintln!("build.rs: winres falhou (continuando sem recurso): {e}");
    }
}

#[cfg(not(windows))]
fn main() {
    // Nada a embutir fora do Windows. O .exe só é gerado no Windows.
    println!("cargo:rerun-if-changed=assets/icone.ico");
}
