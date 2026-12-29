fn main() {
    println!("cargo:rustc-check-cfg=cfg(m02_sqlite_sondeos)");
    println!("cargo:rerun-if-env-changed=SIRCLE_SQLITE_SONDEOS");
    if std::env::var_os("CARGO_FEATURE_SONDEOS_SQLITE_EXPERIMENTAL").is_some()
        && std::env::var("SIRCLE_SQLITE_SONDEOS").as_deref() == Ok("1")
    {
        println!("cargo:rustc-cfg=m02_sqlite_sondeos");
    }
}
