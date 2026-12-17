fn main() {
    println!("cargo:rustc-check-cfg=cfg(room_embedded_gestures)");
    println!("cargo:rerun-if-env-changed=OPENANIMATES_EMBED_GESTURES");
    if std::env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        if let Some(dir) = std::env::var_os("OPENANIMATES_EMBED_GESTURES").filter(|d| !d.is_empty()) {
            let dir = std::path::PathBuf::from(dir);
            assert!(dir.is_absolute() && dir.is_dir(), "Expected an absolute gesture directory");
            println!("cargo:rustc-cfg=room_embedded_gestures");
            println!("cargo:rustc-env=ROOM_GESTURE_DIR={}", dir.display());
        }
    }
    println!("cargo:rerun-if-changed=src/desktop/game/capture_macos.m");
    if std::env::var_os("CARGO_FEATURE_DESKTOP").is_some()
        && std::env::var_os("CARGO_FEATURE_ROOM_DEV").is_none() {
        let dir = "src/desktop/game/actions";
        println!("cargo:rerun-if-changed={dir}");
        let mut files: Vec<_> = std::fs::read_dir(dir).expect("room actions")
            .map(|entry| entry.unwrap().path())
            .filter(|p| p.extension().is_some_and(|ext| ext=="json") && p.is_file()).collect();
        files.sort();
        let mut list = String::from("&[\n");
        for path in files {
            let absolute = std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap()).join(&path);
            list.push_str(&format!("({:?},include_bytes!({:?}) as &[u8]),\n",path,absolute));
        }
        list.push(']');
        let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
        std::fs::write(out.join("room_actions.rs"),list).expect("embed room actions");
    }
    #[cfg(target_os = "macos")]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref()==Ok("macos")
        && std::env::var_os("CARGO_FEATURE_DESKTOP").is_some() {
        cc::Build::new().file("src/desktop/game/capture_macos.m")
            .flag("-fobjc-arc").flag("-fblocks").compile("apartment_display");
        println!("cargo:rustc-link-lib=objc");
        for name in ["Foundation","CoreVideo","CoreMedia","CoreGraphics"] {
            println!("cargo:rustc-link-lib=framework={name}");
        }
        println!("cargo:rustc-link-arg=-Wl,-weak_framework,ScreenCaptureKit");
    }
}
