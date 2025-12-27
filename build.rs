fn main() {
    println!("cargo:rerun-if-env-changed=CARGO_CFG_TARGET_ARCH");

    // Check if the target architecture is x86_64.
    // If it is, enable AVX512 if the feature is enabled, otherwise enable AVX2.
    let is_x86_64 = std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("x86_64");
    if is_x86_64 {
        println!("cargo:rerun-if-env-changed=CARGO_FEATURE_AVX512");
        if std::env::var("CARGO_FEATURE_AVX512").is_ok() {
            println!("cargo:rustc-cpu=x86-64-v4");
        } else {
            println!("cargo:rustc-cpu=x86-64-v3");
        }
    }
}
