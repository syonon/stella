use serde::Deserialize;
use std::process::Command;

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    dependencies: Vec<Dependency>,
}

#[derive(Deserialize)]
struct Dependency {
    name: String,
}

#[test]
fn core_depends_only_on_the_standard_library() {
    #[expect(
        clippy::disallowed_methods,
        reason = "Only this test launches Cargo to inspect the declared dependencies"
    )]
    let mut cargo = Command::new(env!("CARGO"));
    let output = cargo
        .args(["metadata", "--format-version=1", "--locked", "--no-deps"])
        .output()
        .expect("run cargo metadata");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let metadata: Metadata = serde_json::from_slice(&output.stdout).expect("parse cargo metadata");
    let core = metadata
        .packages
        .iter()
        .find(|package| package.name == "stella-core")
        .expect("stella-core must be a workspace member");
    if let Some(dependency) = core.dependencies.first() {
        panic!(
            "stella-core must remain dependency-free. Move {} to the stella application.",
            dependency.name
        );
    }
}
