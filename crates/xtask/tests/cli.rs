//! 通过真实 CLI 检查选择计划，并在隔离的 PATH 中记录 Cargo 参数和失败传播。

use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::process::{Command, Stdio};

use yuki_xtask::{Result, tools::Staging};

fn main() -> Result {
    if let Some(path) = env::var_os("VIBESTEM_CLI_TRACE") {
        let args = env::args().skip(1).collect::<Vec<_>>();
        if args[0] == "component" {
            println!("miri\nrust-src");
            return Ok(());
        }
        writeln!(
            OpenOptions::new().append(true).open(path)?,
            "{}",
            args.join(" ")
        )?;
        if env::var_os("VIBESTEM_FAIL_CHECK").is_some() && args[0] == "check" {
            std::process::exit(37);
        }
        return Ok(());
    }
    check_plans()?;
    check_dispatch()
}

fn check_plans() -> Result {
    for (args, input, expected) in [
        (
            &[][..],
            "crates/vibestem-grid-layout/src/lib.rs\n",
            &[
                "changed_files=1",
                "packages_l1=[\"vibestem-grid-layout\"]",
                "packages_l2=[]",
                "miri=true",
            ][..],
        ),
        (
            &[],
            "crates/vibestem-dsl-core/src/lib.rs\n",
            &[
                "packages_l1=[\"vibestem-dsl-core\"]",
                "packages_l2=[\"vibestem-dslc\"]",
                "miri=false",
            ],
        ),
        (
            &[],
            "crates/vibestem-dslc/src/main.rs\n",
            &[
                "packages_l1=[\"vibestem-dslc\"]",
                "packages_l2=[]",
                "miri=false",
            ],
        ),
        (
            &[],
            "crates/xtask/src/main.rs\n",
            &["rust=true", "packages=[\"xtask\"]", "miri=false"],
        ),
        (
            &[],
            "README.md\nLICENSE\n",
            &["docs_only=true", "packages=[]", "miri=false"],
        ),
        (
            &[],
            "",
            &[
                "changed_files=0",
                "full_scope=true",
                "packages_l1=[]",
                "miri=true",
            ],
        ),
        (
            &["--force-full"],
            "",
            &[
                "full_scope=true",
                "packages_l1=[]",
                "packages_l2=[\"vibestem-dsl-core\",\"vibestem-dslc\",\"vibestem-grid-layout\",\"xtask\"]",
                "miri=true",
            ],
        ),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_xtask"))
            .args(["test-plan", "--ci"])
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        child
            .stdin
            .take()
            .ok_or("未连接标准输入")?
            .write_all(input.as_bytes())?;
        let output = child.wait_with_output()?;
        assert!(output.status.success(), "{output:?}");
        let stdout = String::from_utf8(output.stdout)?;
        for line in expected {
            assert!(
                stdout.lines().any(|actual| actual == *line),
                "{line}: {stdout}"
            );
        }
    }
    Ok(())
}

fn check_dispatch() -> Result {
    let dir = Staging::create(&env::temp_dir(), "vibestem-cli")?;
    let trace = dir.path().join("trace");
    fs::write(&trace, "")?;
    fs::copy(
        env::current_exe()?,
        dir.path().join(format!("cargo{}", env::consts::EXE_SUFFIX)),
    )?;
    fs::copy(
        env::current_exe()?,
        dir.path()
            .join(format!("rustup{}", env::consts::EXE_SUFFIX)),
    )?;
    let cli = || {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
        cmd.env("VIBESTEM_CLI_TRACE", &trace)
            .env("PATH", dir.path());
        cmd
    };
    for args in [
        &["test-plan", "--force-full"][..],
        &["test-plan", "--ci", "--base"],
        &["test-plan", "--ci", "--base", "--force-full"],
        &["test-plan", "--ci", "--unknown"],
        &["ub-check", "--unknown"],
        &["test-rust"],
        &["test-rust", "--workspace", "xtask"],
        &["test-rust", "xtask", "unknown"],
        &["test-rust", ""],
        &["lint", "clippy", "--package", "xtask"],
        &["lint", "clippy", "--package", "*", "--check"],
    ] {
        let output = cli().args(args).output()?;
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("未知"),
            "{args:?}: {output:?}"
        );
    }
    for args in [
        &["provision", "--bad"][..],
        &["provision", "--quality", "--quality"],
        &["provision", "--cache-info"],
        &["provision", "--cache-info", "--miri", "--quality"],
        &["ub-check", "--isolated", "--isolated"],
    ] {
        assert!(!cli().args(args).output()?.status.success(), "{args:?}");
    }
    for name in ["--miri", "--quality", "--coverage"] {
        let output = cli().args(["provision", name, "--cache-info"]).output()?;
        assert!(output.status.success(), "{output:?}");
        let fields = String::from_utf8(output.stdout)?;
        assert_eq!(fields.lines().count(), 2);
        assert!(fields.starts_with("key=") && fields.contains("\npath=.toolchain"));
    }
    assert_eq!(fs::read_to_string(&trace)?, "");
    for args in [
        "lint clippy --package vibestem-dsl-core --check",
        "lint clippy --package vibestem-grid-layout --check",
        "test-rust vibestem-grid-layout vibestem-dslc",
        "test-rust --workspace",
    ] {
        let output = cli().args(args.split_whitespace()).output()?;
        assert!(output.status.success(), "{args}: {output:?}");
    }
    let failed = cli()
        .env("VIBESTEM_FAIL_CHECK", "1")
        .args(["test-rust", "xtask"])
        .output()?;
    assert_eq!(failed.status.code(), Some(37), "{failed:?}");
    assert_eq!(
        fs::read_to_string(&trace)?,
        concat!(
            "clippy --locked -p vibestem-dsl-core --all-targets -- -D warnings\n",
            "clippy --locked -p vibestem-grid-layout --all-targets -- -D warnings\n",
            "check --locked --benches -p vibestem-grid-layout -p vibestem-dslc\n",
            "test --locked -p vibestem-grid-layout -p vibestem-dslc\n",
            "check --locked --benches --workspace\n",
            "test --locked --workspace\n",
            "check --locked --benches -p xtask\n",
        )
    );
    fs::write(&trace, "")?;
    let output = cli().args(["ub-check", "--quick"]).output()?;
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        fs::read_to_string(trace)?,
        concat!(
            "miri setup\n",
            "miri test -p vibestem-grid-layout --lib --locked\n",
        )
    );
    Ok(())
}
