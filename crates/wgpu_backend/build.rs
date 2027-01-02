fn main() {
    let profile = std::env::var("PROFILE").unwrap_or_default();
    let opt = std::env::var("OPT_LEVEL").unwrap_or_default();
    println!("cargo:rustc-env=ORNIS_CALIBRATION_BUILD_PROFILE={profile};opt-level={opt}");
    println!("cargo:rerun-if-changed=build.rs");
}
