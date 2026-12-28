fn main() {
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=windows.rc");
    println!("cargo:rerun-if-changed=assets/logo.ico");

    #[cfg(windows)]
    {
        // Windows stores each numeric version component in a 16-bit word.
        let [major, minor, patch] = [
            env!("CARGO_PKG_VERSION_MAJOR"),
            env!("CARGO_PKG_VERSION_MINOR"),
            env!("CARGO_PKG_VERSION_PATCH"),
        ]
        .map(|part| {
            part.parse::<u16>()
                .expect("Windows version components must fit in u16")
        });
        let version = env!("CARGO_PKG_VERSION");
        let macros = [
            format!("APP_VERSION_NUM={major},{minor},{patch},0"),
            format!(r#"APP_VERSION_STR="{version}\0""#),
        ];
        embed_resource::compile("windows.rc", macros)
            .manifest_required()
            .expect("failed to embed Windows application resources");
    }
}
