use std::{env, io, process::Command};
use whereiam::where_i_am;

#[test]
fn library_returns_the_current_directory() -> io::Result<()> {
    let cwd = env::current_dir()?;
    assert_eq!(where_i_am()?, format!("{cwd:?}"));
    Ok(())
}

#[test]
fn cli_prints_its_own_working_directory() -> io::Result<()> {
    let parent = env::current_dir()?;
    let cwd = parent.join("src");
    let output = Command::new(env!("CARGO_BIN_EXE_whereiam"))
        .current_dir(&cwd)
        .env("PWD", parent)
        .output()?;

    assert!(output.status.success(), "{:?}", output);
    assert!(output.stderr.is_empty(), "{:?}", output);
    assert_eq!(output.stdout, format!("{cwd:?}\n").as_bytes());
    Ok(())
}
