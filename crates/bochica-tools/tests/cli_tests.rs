use std::process::Command;

#[test]
fn test_cli_help() {
    let output = Command::new("cargo")
        .args(["run", "-p", "bochica-tools", "--", "--help"])
        .current_dir(env!("CARGO_MANIFEST_DIR").to_owned() + "/../..")
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("bochica-cli"));
    assert!(output.status.success());
}

#[test]
fn test_cli_gpu_info() {
    let output = Command::new("cargo")
        .args(["run", "-p", "bochica-tools", "--", "gpu-info"])
        .current_dir(env!("CARGO_MANIFEST_DIR").to_owned() + "/../..")
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("GPU") || stdout.contains("CPU"));
}
