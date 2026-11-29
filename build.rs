// build.rs
//! Incrusta el ícono (y la información de versión) en FableForge.exe al compilar en Windows.

fn main() {
    println!("cargo:rerun-if-changed=assets/app_icon/FableForge-app_icon.ico");
    println!("cargo:rerun-if-changed=FableForge.rc");

    #[cfg(windows)]
    {
        // embed-resource 2.x: `compile` devuelve `()` y aborta el build si falla.
        embed_resource::compile("FableForge.rc", embed_resource::NONE);
    }
}
