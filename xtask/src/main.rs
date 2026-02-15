use std::io::ErrorKind;
use std::process::Command;

fn main() {
    let task = std::env::args().nth(1);
    match task.as_deref() {
        Some("codegen") => codegen(),
        Some("build-all") => build_all(),
        Some("test-all") => test_all(),
        _ => print_help(),
    }
}

/// Run a required command; exit with its status code on failure.
fn run(cmd: &str) {
    println!("Running: {}", cmd);
    let parts: Vec<&str> = cmd.split_whitespace().collect();
    let status = Command::new(parts[0])
        .args(&parts[1..])
        .status()
        .unwrap_or_else(|e| panic!("Failed to run `{}`: {}", parts[0], e));

    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
}

/// Run an optional command; print a warning and skip if the binary is not found.
fn run_optional(cmd: &str, hint: &str) {
    println!("Running: {}", cmd);
    let parts: Vec<&str> = cmd.split_whitespace().collect();
    match Command::new(parts[0]).args(&parts[1..]).status() {
        Ok(status) if status.success() => {}
        Ok(status) => std::process::exit(status.code().unwrap_or(1)),
        Err(e) if e.kind() == ErrorKind::NotFound => {
            eprintln!("warning: `{}` not found — skipping. {}", parts[0], hint);
        }
        Err(e) => panic!("Failed to run `{}`: {}", parts[0], e),
    }
}

fn codegen() {
    println!("Generating bindings...");
    run("cargo test -p dotnet --lib -- --ignored generate_csharp_bindings --nocapture");
}

fn build_all() {
    codegen();
    run("cargo build --workspace --release");
    // Build the .NET assembly (release profile picks up the release native lib)
    run("dotnet build crates/dotnet/csharp/Earth.slnx -c Release /p:CargoProfile=release");
    // Python dev install — uv manages the venv; requires `uv tool install maturin`
    run_optional(
        "uv run --directory crates/python maturin develop -m Cargo.toml",
        "Install uv: https://github.com/astral-sh/uv, then: uv tool install maturin",
    );
}

fn test_all() {
    println!("Testing Rust core...");
    run("cargo test");

    println!("Testing .NET bindings...");
    run("dotnet test crates/dotnet/csharp/Earth.slnx");

    println!("Testing Python bindings...");
    run_optional(
        "uv run --directory crates/python pytest",
        "Install uv and pytest to run Python tests.",
    );
}

fn print_help() {
    eprintln!("Usage: cargo xtask <task>");
    eprintln!("Tasks:");
    eprintln!("  codegen    Generate language bindings");
    eprintln!("  build-all  Generate bindings and build all components");
    eprintln!("  test-all   Run tests for all components");
}
