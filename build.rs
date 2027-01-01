fn main() {
    println!("cargo:rustc-check-cfg=cfg(probe_groups)");
    println!("cargo:rustc-check-cfg=cfg(feature, values(\"trace\",\"coast\",\"cold\"))");
    for name in ["special", "simd_batch", "long_hold", "full", "diagnostic"] {
        println!("cargo:rustc-check-cfg=cfg({name})");
        if name != "diagnostic" && (name != "full" || cfg!(feature = "k")) {
            println!("cargo:rustc-cfg={name}");
        }
    }
}
