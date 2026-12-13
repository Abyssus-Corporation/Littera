fn main() {
    println!("cargo:rerun-if-changed=assets/icons/Littera.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // Resource 1 is the one GPUI uses for its windows.
    winresource::WindowsResource::new()
        .set_icon("assets/icons/Littera.ico")
        .compile()
        .expect("could not embed the Windows resources");
}
