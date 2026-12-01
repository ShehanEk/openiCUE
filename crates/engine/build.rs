fn main() {
    // The openiCUE icon and version info (assets/openicue.rc). Signing needs
    // the product name and version set in every signed exe.
    let res = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/openicue.res");
    println!("cargo:rerun-if-changed={}", res.display());
    println!("cargo:rustc-link-arg-bins={}", res.display());
}
