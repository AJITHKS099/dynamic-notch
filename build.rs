//! Adds the icon, version and manifest. `make-setup.ps1` makes `assets/app.res` from `assets/app.rc`.
fn main() {
    let res = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/app.res");
    println!("cargo:rerun-if-changed={}", res.display());
    println!("cargo:rustc-link-arg={}", res.display());
}
