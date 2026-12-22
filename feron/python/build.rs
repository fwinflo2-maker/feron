//! Sur macOS, un module Python laisse ses liens vers Python ouverts : c'est
//! Python qui les complète au chargement.
fn main() {
    pyo3_build_config::add_extension_module_link_args();
}
