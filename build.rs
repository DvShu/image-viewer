fn main() {
    println!("cargo:rerun-if-changed=windows.rc");
    println!("cargo:rerun-if-changed=assets/logo.ico");

    #[cfg(windows)]
    embed_resource::compile("windows.rc", embed_resource::NONE)
        .manifest_required()
        .expect("failed to embed the Windows application icon");
}
