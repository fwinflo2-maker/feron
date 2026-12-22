//! La pile WebAssembly vaut 1 Mio par défaut : trop peu pour l'arbre le plus
//! haut accepté par le parser et pour les appels imbriqués.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo:rustc-link-arg-cdylib=-zstack-size=33554432");
    }
}
