use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=wrapper.h");

    let lib = pkg_config::Config::new()
        .probe("libpcre2-8")
        .expect("libpcre2-8 not found via pkg-config");

    let bindings = bindgen::Builder::default()
        .header("wrapper.h")
        .clang_args(
            lib.include_paths
                .iter()
                .map(|path| format!("-I{}", path.display())),
        )
        .allowlist_function("pcre2_.*_8")
        .allowlist_type("pcre2_.*_8")
        .allowlist_var("PCRE2_.*")
        .generate()
        .expect("unable to generate PCRE2 bindings");

    bindings
        .write_to_file(PathBuf::from(env::var("OUT_DIR").unwrap()).join("pcre2_bindings.rs"))
        .expect("unable to write PCRE2 bindings");
}
