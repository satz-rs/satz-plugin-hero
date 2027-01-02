fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("wasm32") {
        let out =
            std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"));
        std::fs::write(
            out.join("test_host.rs"),
            format!(
                "wasmtime::component::bindgen!({{inline: {:?}, world: \"components\"}});",
                satz_wit::PLUGIN_WIT,
            ),
        )
        .expect("write native test bindings");
    }
    satz_wit::build::Plugin::builder(env!("CARGO_PKG_NAME"))
        .components()
        .build()
}
