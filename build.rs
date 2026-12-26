fn main() {
    println!("cargo:rerun-if-changed=playground/icon.rc");
    println!("cargo:rerun-if-changed=assets/gpui-liquid-glass.ico");
    #[cfg(windows)]
    embed_resource::compile_for(
        "playground/icon.rc",
        ["glass-playground"],
        embed_resource::NONE,
    )
    .manifest_required()
    .expect("compile Glass Playground icon");
}
