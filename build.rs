fn main() {
    println!("cargo:rerun-if-changed=assets/icon");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("assets/icon/app.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("icon resource");
    }
}
