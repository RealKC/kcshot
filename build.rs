use core::panic;
use std::{env, process::Command};

fn main() {
    if std::option_env!("KCSHOT_LINTING").is_some() {
        println!("cargo:rustc-cfg=kcshot_linting");
    }

    let mut blueprintc = "blueprint-compiler".to_owned();

    // A hack to make the build work when building using meson and blueprint-compiler isn't in the path
    if let Ok(blueprint_path) = env::var("BLUEPRINT_PATH") {
        let path = env::var("PATH").unwrap();
        println!("cargo:rustc-env=PATH={path}:{blueprint_path}");
        blueprintc = format!("{blueprint_path}/{blueprintc}");
    }

    let blueprint_dir = env::var("OUT_DIR").unwrap() + "/resources";
    compile_blueprints(
        &blueprintc,
        &["src/history/context_menu.blp"],
        &blueprint_dir,
    );

    glib_build_tools::compile_resources(
        &["resources", &blueprint_dir],
        "resources/resources.gresource.xml",
        "compiled.gresource",
    );
}

fn compile_blueprints(blueprintc: &str, blueprints: &[&str], target: &str) {
    let mut blueprint = Command::new(blueprintc);

    let blueprintc_dir = std::fs::canonicalize("subprojects/blueprint-compiler").unwrap();
    if std::fs::exists(&blueprintc_dir).unwrap_or(false) {
        blueprint.current_dir(blueprintc_dir);
    }

    // blueprintc.args(["batch-compile", target, "src/"]);
    blueprint.arg("batch-compile");
    blueprint.arg(target);
    blueprint.arg(std::fs::canonicalize("src/").unwrap());

    for blueprint_file in blueprints {
        println!("cargo:rerun-if-changed={blueprint_file}");
        blueprint.arg(blueprint_file);
    }

    let output = blueprint
        .output()
        .expect("Failed to execute blueprint-compiler");

    if !output.status.success() {
        panic!(
            "blueprint-compiler returned {}, with stdout=:\n{}\n\t and stderr:\n{}",
            output.status,
            std::str::from_utf8(&output.stdout).unwrap(),
            std::str::from_utf8(&output.stderr).unwrap()
        );
    }
}
