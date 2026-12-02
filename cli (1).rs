use std::{io, process::Command};

// 5(d)
#[test]
fn prints_initial_and_final_frames_to_a_pipe() -> io::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_automaty-komorkowe"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args([
            "--rule=life",
            "--pattern=wzorce/life_blinker.txt",
            "--width=5",
            "--height=5",
            "--steps=1",
            "--delay=0",
        ])
        .output()?;
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        output.stdout,
        concat!(
            ".....\n.....\n.###.\n.....\n.....\nPokolenie: 0\n",
            ".....\n..#..\n..#..\n..#..\n.....\nPokolenie: 1\n"
        )
        .as_bytes()
    );
    Ok(())
}

// 5(e)
#[test]
fn reports_a_library_error_and_exits_with_failure() -> io::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_automaty-komorkowe"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--pattern=Cargo.toml/missing.txt", "--steps=0"])
        .output()?;
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(output.stderr.starts_with("Błąd: ".as_bytes()));
    Ok(())
}
