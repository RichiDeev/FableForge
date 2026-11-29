// build.rs
//! Incrusta el ícono (y la información de versión) en FableForge.exe al compilar en Windows.

fn main() {
    println!("cargo:rerun-if-changed=assets/app_icon/FableForge-app_icon.ico");
    println!("cargo:rerun-if-changed=FableForge.rc");

    #[cfg(windows)]
    {
        embed_resource::compile("FableForge.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("no se pudo incrustar el ícono de FableForge");
    }
}
