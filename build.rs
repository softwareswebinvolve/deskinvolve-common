#[path = "build_brand.rs"]
mod brand;

fn check_brand() {
    let names = [
        "DESKINVOLVE_FLAVOUR",
        "DESKINVOLVE_SERVER_KEY",
        "DESKINVOLVE_UPDATE_KEY",
        "DESKINVOLVE_TEST_KEYS",
    ];
    for name in names {
        println!("cargo:rerun-if-env-changed={name}");
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_brand.rs");
    println!("cargo:rerun-if-changed=protos");
    let var = |name: &str| std::env::var(name).ok();
    let brand = match brand::check(&brand::Inputs {
        flavour: var(names[0]),
        server_key: var(names[1]),
        update_key: var(names[2]),
        test_keys: var(names[3]).as_deref() == Some("1"),
        release: var("PROFILE").as_deref() == Some("release"),
    }) {
        Ok(brand) => brand,
        Err(err) => {
            eprintln!("DeskInvolve build: {err}");
            std::process::exit(1);
        }
    };
    println!("cargo:rustc-env=BRAND_FLAVOUR={}", brand.flavour);
    println!("cargo:rustc-env=BRAND_SERVER_KEY={}", brand.server_key);
    println!("cargo:rustc-env=BRAND_UPDATE_KEY={}", brand.update_key);
}

fn main() {
    check_brand();
    let out_dir = format!("{}/protos", std::env::var("OUT_DIR").unwrap());

    std::fs::create_dir_all(&out_dir).unwrap();

    protobuf_codegen::Codegen::new()
        .pure()
        .out_dir(out_dir)
        .inputs(["protos/rendezvous.proto"])
        .include("protos")
        .customize(protobuf_codegen::Customize::default().tokio_bytes(true))
        .run()
        .expect("Codegen failed.");
}
