use std::path::Path;
fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("ios") {
        return;
    }
    let root = Path::new(file!()).parent().unwrap();
    println!("cargo:rerun-if-changed=src/ui/native_select/Select.h");
    println!("cargo:rerun-if-changed=src/ui/native_sheet.h");
    for (name, path) in [
        ("nsh_toast", "src/ui/toast/swipe.m"),
        ("nsh_banner", "src/ui/native_toast/Banner.m"),
        ("nsh_sheet", "src/ui/native_sheet.m"),
        ("nsh_table", "src/ui/native_list/table.m"),
        ("nsh_basic", "src/ui/native_list/basic.m"),
        ("nsh_select", "src/ui/native_select/Select.m"),
        ("nsh_launch", "src/theme/launch.m"),
    ] {
        let source = root.join(path);
        println!("cargo:rerun-if-changed={}", source.display());
        if source.exists() {
            cc::Build::new()
                .file(source)
                .flag("-fobjc-arc")
                .compile(name);
        }
    }
    println!("cargo:rustc-link-lib=framework=UIKit");
}
