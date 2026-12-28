fn main() {
    std::env::remove_var("RUSTUP_TOOLCHAIN");
    let idl = anchor_lang_idl::build::IdlBuilder::new()
        .program_path(std::env::current_dir().unwrap().join("programs/raywink-registry"))
        .resolution(true)
        .cargo_args(vec!["--locked".into()])
        .build().unwrap();
    println!("{}", serde_json::to_string_pretty(&idl).unwrap());
}
