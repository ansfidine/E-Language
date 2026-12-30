//! DO025.2 C01/C02 regression tests: publication safety, lock-resource
//! identity, interrupted publication and authoritative manifest validation.
//!
//! Every test drives the real `ec` binary. Deterministic synchronisation uses
//! the `test-support` pause hooks (`EC_TEST_PAUSE_BEFORE_PUBLISH`,
//! `EC_TEST_PAUSE_BEFORE_INSTALL`), never sleeps, so the tests prove the
//! protocol step and not a timing coincidence.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
#[cfg(feature = "test-support")]
use std::time::{Duration, Instant};
use std::time::{SystemTime, UNIX_EPOCH};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let path = env::temp_dir().join(format!(
            "ec-do0252-safety-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("temp dir");
        Self { path }
    }

    fn write(&self, name: &str, contents: &str) -> PathBuf {
        let path = self.path.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("parent");
        }
        fs::write(&path, contents).expect("fixture");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn executable_name(stem: &str) -> String {
    if cfg!(windows) {
        format!("{stem}.exe")
    } else {
        stem.to_string()
    }
}

fn command(directory: &Path, separate: bool) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ec"));
    command
        .current_dir(directory)
        .env_remove("EC_SEPARATE_COMPILATION")
        .env_remove("EC_BUILD_TRACE")
        .env_remove("EC_TEST_PAUSE_BEFORE_PUBLISH")
        .env_remove("EC_TEST_PAUSE_BEFORE_INSTALL")
        .env_remove("EC_TEST_CORRUPT_MANIFEST");
    if separate {
        command.env("EC_SEPARATE_COMPILATION", "1");
    }
    command
}

fn build(directory: &Path, separate: bool, source: &str, output: &Path) -> Output {
    command(directory, separate)
        .arg("build")
        .arg(source)
        .arg("-o")
        .arg(output)
        .output()
        .expect("ec build")
}

fn run_program(path: &Path) -> String {
    let output = Command::new(path).output().expect("run program");
    assert!(output.status.success(), "program failed: {output:?}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn program(display: &str) -> String {
    format!("@lang en;\nfunction main() {{ display {display}; return 0; }}\n")
}

#[cfg(feature = "test-support")]
fn paused_build(
    directory: &Path,
    separate: bool,
    source: &str,
    output: &Path,
    marker: &Path,
) -> Child {
    let mut command = command(directory, separate);
    command
        .arg("build")
        .arg(source)
        .arg("-o")
        .arg(output)
        .env("EC_TEST_PAUSE_BEFORE_PUBLISH", marker)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command.spawn().expect("paused ec build")
}

#[cfg(feature = "test-support")]
fn wait_for_marker(marker: &Path) {
    let deadline = Instant::now() + Duration::from_secs(120);
    while !marker.exists() {
        assert!(
            Instant::now() < deadline,
            "pause marker `{}` was never written",
            marker.display()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(feature = "test-support")]
fn resume(marker: &Path) {
    fs::write(format!("{}.resume", marker.display()), b"resume\n").expect("resume marker");
}

#[cfg(feature = "test-support")]
fn wait(child: Child) -> Output {
    child.wait_with_output().expect("wait for ec build")
}

#[cfg(unix)]
fn hold_lock_with_python(lock: &Path) -> Child {
    use std::io::{BufRead, BufReader};
    let mut holder = Command::new("python3")
        .arg("-c")
        .arg("import fcntl,sys,time; f=open(sys.argv[1],'a'); fcntl.flock(f,fcntl.LOCK_EX); print('locked',flush=True); time.sleep(120)")
        .arg(lock)
        .stdout(Stdio::piped())
        .spawn()
        .expect("lock holder");
    let mut line = String::new();
    BufReader::new(holder.stdout.take().expect("holder stdout"))
        .read_line(&mut line)
        .expect("holder readiness");
    assert_eq!(line.trim(), "locked");
    holder
}

/// C01: a compiler output destination may never be another build's lock
/// resource. This is the exact scenario reproduced in Phase 1, where publishing
/// over `.out.ec-lock` destroyed mutual exclusion for `out`.
#[cfg(unix)]
#[test]
fn compiler_refuses_to_publish_over_a_lock_resource() {
    use std::os::unix::fs::MetadataExt;
    let temp = TempDir::new("reserved-lock");
    temp.write("main.e", &program("42"));
    let output = temp.path.join(executable_name("program"));
    let lock = temp.path.join(".program.ec-lock");

    let initial = build(&temp.path, false, "main.e", &output);
    assert!(initial.status.success(), "{}", stderr(&initial));
    assert!(
        lock.exists(),
        "the lock resource is created next to the build"
    );
    let before = fs::metadata(&lock).expect("lock metadata");
    let before_bytes = fs::read(&lock).expect("lock contents");

    let mut holder = hold_lock_with_python(&lock);

    // The defect: `-o .program.ec-lock` used to replace the resource another
    // process holds, and the next build of `program` then succeeded.
    let collision = build(&temp.path, false, "main.e", &lock);
    assert!(
        !collision.status.success(),
        "publishing over a lock resource must fail"
    );
    assert!(
        stderr(&collision).contains("reserved for compiler lock resources"),
        "{}",
        stderr(&collision)
    );

    // Mutual exclusion still holds for the destination the resource protects.
    let blocked = build(&temp.path, false, "main.e", &output);
    assert!(!blocked.status.success());
    assert!(
        stderr(&blocked).contains("locked by another build"),
        "{}",
        stderr(&blocked)
    );

    // The resource itself was neither replaced nor truncated.
    let after = fs::metadata(&lock).expect("lock metadata");
    assert_eq!(
        (before.dev(), before.ino()),
        (after.dev(), after.ino()),
        "the lock resource must not be replaced"
    );
    assert_eq!(before_bytes, fs::read(&lock).expect("lock contents"));

    holder.kill().expect("kill holder");
    holder.wait().expect("reap holder");

    let recovered = build(&temp.path, false, "main.e", &output);
    assert!(recovered.status.success(), "{}", stderr(&recovered));
    assert_eq!(run_program(&output), "42\n");
}

/// C01: several real compiler processes competing for one destination.
#[cfg(feature = "test-support")]
#[test]
fn competing_compiler_processes_cannot_publish_concurrently() {
    for separate in [false, true] {
        let temp = TempDir::new(if separate {
            "compete-sep"
        } else {
            "compete-single"
        });
        temp.write("main.e", &program("42"));
        temp.write("other.e", &program("7"));
        let output = temp.path.join(executable_name("program"));
        let other = temp.path.join(executable_name("other"));
        let marker = temp.path.join("paused.marker");

        let leader = paused_build(&temp.path, separate, "main.e", &output, &marker);
        wait_for_marker(&marker);

        // The lock is held while the leader is paused: every competing build of
        // the same destination must be refused, in both backends.
        for attempt in 0..3 {
            let blocked = build(&temp.path, separate, "main.e", &output);
            assert!(
                !blocked.status.success(),
                "competing build {attempt} published concurrently"
            );
            assert!(
                stderr(&blocked).contains("locked by another build"),
                "{}",
                stderr(&blocked)
            );
            assert!(!output.exists(), "no artifact may appear while locked");
        }

        // A different destination builds independently.
        let independent = build(&temp.path, separate, "other.e", &other);
        assert!(independent.status.success(), "{}", stderr(&independent));
        assert_eq!(run_program(&other), "7\n");

        resume(&marker);
        let leader_output = wait(leader);
        assert!(leader_output.status.success(), "{}", stderr(&leader_output));
        assert_eq!(run_program(&output), "42\n");
    }
}

/// C01: replacing the lock resource behind a live publisher must be detected.
#[cfg(all(unix, feature = "test-support"))]
#[test]
fn lock_resource_replacement_is_detected_before_publication() {
    let temp = TempDir::new("lock-replacement");
    temp.write("main.e", &program("1"));
    let output = temp.path.join(executable_name("program"));
    let initial = build(&temp.path, false, "main.e", &output);
    assert!(initial.status.success(), "{}", stderr(&initial));
    let before = fs::read(&output).expect("previous executable");

    let marker = temp.path.join("paused.marker");
    let leader = paused_build(&temp.path, false, "main.e", &output, &marker);
    wait_for_marker(&marker);

    // Replace the resource exactly as the Phase 1 defect did.
    let lock = temp.path.join(".program.ec-lock");
    fs::remove_file(&lock).expect("unlink held lock resource");
    fs::write(&lock, b"").expect("replacement lock resource");

    resume(&marker);
    let finished = wait(leader);
    assert!(
        !finished.status.success(),
        "publication must be refused when the lock resource was replaced"
    );
    assert!(
        stderr(&finished).contains("no longer protected by an authoritative lock"),
        "{}",
        stderr(&finished)
    );
    assert_eq!(fs::read(&output).expect("preserved executable"), before);
    assert_eq!(run_program(&output), "1\n");
}

/// C01: a publisher killed between preserving and installing the previous
/// executable must leave that executable installed and runnable.
#[cfg(all(unix, feature = "test-support"))]
#[test]
fn process_killed_during_install_preserves_the_previous_executable() {
    let temp = TempDir::new("killed-install");
    temp.write("main.e", &program("1"));
    let output = temp.path.join(executable_name("program"));
    let initial = build(&temp.path, false, "main.e", &output);
    assert!(initial.status.success(), "{}", stderr(&initial));
    assert_eq!(run_program(&output), "1\n");
    let before = fs::read(&output).expect("previous executable");

    temp.write("main.e", &program("2"));
    let marker = temp.path.join("install.marker");
    let mut child = command(&temp.path, false)
        .arg("build")
        .arg("main.e")
        .arg("-o")
        .arg(&output)
        .env("EC_TEST_PAUSE_BEFORE_INSTALL", &marker)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("paused install");
    wait_for_marker(&marker);
    child.kill().expect("kill publisher mid-install");
    let _ = child.wait();

    // The destination is never absent: either the previous or the new artifact.
    assert!(output.exists(), "the destination must never disappear");
    let observed = fs::read(&output).expect("destination content");
    assert!(
        observed == before,
        "an interrupted publication must not destroy the previous executable"
    );
    assert_eq!(run_program(&output), "1\n");

    // Recovery is deterministic: the next build succeeds normally.
    let recovered = build(&temp.path, false, "main.e", &output);
    assert!(recovered.status.success(), "{}", stderr(&recovered));
    assert_eq!(run_program(&output), "2\n");
}

/// C01: the OS releases a destination lock when its holder is killed.
#[cfg(all(unix, feature = "test-support"))]
#[test]
fn process_killed_while_holding_the_lock_allows_a_restart() {
    let temp = TempDir::new("killed-holder");
    temp.write("main.e", &program("5"));
    let output = temp.path.join(executable_name("program"));
    let marker = temp.path.join("paused.marker");
    let mut leader = paused_build(&temp.path, false, "main.e", &output, &marker);
    wait_for_marker(&marker);
    leader.kill().expect("kill lock holder");
    let _ = leader.wait();

    let restarted = build(&temp.path, false, "main.e", &output);
    assert!(restarted.status.success(), "{}", stderr(&restarted));
    assert_eq!(run_program(&output), "5\n");
}

/// C01: a symlinked destination is published through the link, and the lock
/// taken for the link and for its target is the same lock.
#[cfg(all(unix, feature = "test-support"))]
#[test]
fn symlinked_destination_is_published_through_the_link() {
    let temp = TempDir::new("symlink-destination");
    temp.write("main.e", &program("42"));
    let real = temp.path.join("real.bin");
    fs::write(&real, b"old\n").expect("real target");
    let link = temp.path.join("alias");
    std::os::unix::fs::symlink(&real, &link).expect("symlink");

    let marker = temp.path.join("paused.marker");
    let leader = paused_build(&temp.path, false, "main.e", &link, &marker);
    wait_for_marker(&marker);

    // Both spellings name the same object, so the same lock protects them.
    let blocked = build(&temp.path, false, "main.e", &real);
    assert!(!blocked.status.success());
    assert!(
        stderr(&blocked).contains("locked by another build"),
        "{}",
        stderr(&blocked)
    );

    resume(&marker);
    let finished = wait(leader);
    assert!(finished.status.success(), "{}", stderr(&finished));
    assert!(
        fs::symlink_metadata(&link)
            .expect("link metadata")
            .file_type()
            .is_symlink(),
        "publication must not replace the symbolic link"
    );
    assert_eq!(run_program(&real), "42\n");
}

/// C01/C02: failures before publication never damage the previous executable.
#[test]
fn failed_builds_preserve_the_previous_executable() {
    let temp = TempDir::new("failed-build");
    temp.write("main.e", &program("1"));
    let output = temp.path.join(executable_name("program"));
    let initial = build(&temp.path, false, "main.e", &output);
    assert!(initial.status.success(), "{}", stderr(&initial));
    let before = fs::read(&output).expect("previous executable");

    // Semantic failure.
    temp.write(
        "main.e",
        "@lang en;\nfunction main() { display missing_symbol; return 0; }\n",
    );
    let broken = build(&temp.path, false, "main.e", &output);
    assert!(!broken.status.success());
    assert_eq!(fs::read(&output).expect("preserved executable"), before);
}

/// C01: a separate-backend link failure never damages the previous executable.
#[cfg(feature = "test-support")]
#[test]
fn separate_link_failure_preserves_the_previous_executable() {
    let temp = TempDir::new("link-failure");
    temp.write("main.e", &program("1"));
    let output = temp.path.join(executable_name("program"));
    let initial = build(&temp.path, true, "main.e", &output);
    assert!(initial.status.success(), "{}", stderr(&initial));
    let before = fs::read(&output).expect("previous executable");

    temp.write("main.e", &program("2"));
    let link_failure = command(&temp.path, true)
        .arg("build")
        .arg("main.e")
        .arg("-o")
        .arg(&output)
        .env("EC_TEST_FAIL_SEPARATE_LINK", "1")
        .output()
        .expect("link failure build");
    assert!(!link_failure.status.success());
    assert_eq!(fs::read(&output).expect("preserved executable"), before);
    assert_eq!(run_program(&output), "1\n");
}

/// C02: a valid-looking but incorrect manifest is rejected and no new
/// executable is published.
#[cfg(feature = "test-support")]
#[test]
fn rejected_manifest_never_publishes_an_executable() {
    for corruption in [
        "runtime_abi=1>>runtime_abi=2",
        "compiler=ec->>compiler=ec-9.9.9>>",
        "dependencies_complete=false>>dependencies_complete=true",
    ] {
        let temp = TempDir::new("manifest-rejection");
        temp.write("main.e", &program("1"));
        let output = temp.path.join(executable_name("program"));
        let initial = build(&temp.path, true, "main.e", &output);
        assert!(initial.status.success(), "{}", stderr(&initial));
        let before = fs::read(&output).expect("previous executable");

        temp.write("main.e", &program("2"));
        let rejected = command(&temp.path, true)
            .arg("build")
            .arg("main.e")
            .arg("-o")
            .arg(&output)
            .env("EC_TEST_CORRUPT_MANIFEST", corruption)
            .output()
            .expect("corrupted manifest build");
        assert!(
            !rejected.status.success(),
            "{corruption} was accepted: {}",
            stderr(&rejected)
        );
        assert!(
            stderr(&rejected).contains("does not match the authoritative build input")
                || stderr(&rejected).contains("invalid build manifest"),
            "{corruption}: {}",
            stderr(&rejected)
        );
        assert_eq!(fs::read(&output).expect("preserved executable"), before);
        assert_eq!(run_program(&output), "1\n");
    }
}

/// C02: a source edited after analysis but before publication is refused.
#[cfg(feature = "test-support")]
#[test]
fn source_change_during_the_build_is_refused() {
    for separate in [false, true] {
        let temp = TempDir::new(if separate {
            "source-change-sep"
        } else {
            "source-change"
        });
        temp.write("main.e", &program("2"));
        let output = temp.path.join(executable_name("program"));
        let initial = build(&temp.path, separate, "main.e", &output);
        assert!(initial.status.success(), "{}", stderr(&initial));
        let before = fs::read(&output).expect("previous executable");

        let marker = temp.path.join("paused.marker");
        let leader = paused_build(&temp.path, separate, "main.e", &output, &marker);
        wait_for_marker(&marker);

        // The build is provably paused after analysis: editing the source now
        // must not produce a validated executable.
        temp.write("main.e", &program("3"));
        resume(&marker);
        let finished = wait(leader);
        assert!(
            !finished.status.success(),
            "a stale source must never publish an executable"
        );
        assert!(
            stderr(&finished).contains("changed after semantic analysis")
                || stderr(&finished).contains("changed during the build"),
            "{}",
            stderr(&finished)
        );
        assert_eq!(fs::read(&output).expect("preserved executable"), before);
    }
}

/// C02: a native header or source edited during the build is refused.
#[cfg(feature = "test-support")]
#[test]
fn native_input_change_during_the_build_is_refused() {
    let temp = TempDir::new("native-change");
    temp.write(
        "main.e",
        "@lang en;\nextern \"C\" { function integer answer(); }\nfunction main() { display answer(); return 0; }\n",
    );
    temp.write("helper.h", "#pragma once\nint answer(void);\n");
    temp.write(
        "helper.c",
        "#include \"helper.h\"\nint answer(void) { return 42; }\n",
    );
    let output = temp.path.join(executable_name("program"));
    let native_args = [
        "--c-source",
        "helper.c",
        "--native-header",
        "helper.h",
        "--native-include",
        ".",
    ];
    let initial = command(&temp.path, true)
        .arg("build")
        .arg("main.e")
        .args(native_args)
        .arg("-o")
        .arg(&output)
        .output()
        .expect("initial native build");
    assert!(initial.status.success(), "{}", stderr(&initial));
    assert_eq!(run_program(&output), "42\n");
    let before = fs::read(&output).expect("previous executable");

    let marker = temp.path.join("paused.marker");
    let mut paused = command(&temp.path, true);
    let child = paused
        .arg("build")
        .arg("main.e")
        .args(native_args)
        .arg("-o")
        .arg(&output)
        .env("EC_TEST_PAUSE_BEFORE_PUBLISH", &marker)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("paused native build");
    wait_for_marker(&marker);
    temp.write(
        "helper.h",
        "#pragma once\nint answer(void);\n/* changed */\n",
    );
    resume(&marker);
    let finished = wait(child);
    assert!(
        !finished.status.success(),
        "a changed native input must not publish an executable"
    );
    assert!(
        stderr(&finished).contains("native build input")
            || stderr(&finished).contains("native header"),
        "{}",
        stderr(&finished)
    );
    assert_eq!(fs::read(&output).expect("preserved executable"), before);
}

/// C01: paths with spaces and Unicode publish correctly.
#[test]
fn paths_with_spaces_and_unicode_publish_atomically() {
    let temp = TempDir::new("unicode-path");
    temp.write("main.e", &program("42"));
    let directory = temp.path.join("sortie é✓");
    fs::create_dir_all(&directory).expect("unicode output directory");
    let output = directory.join(executable_name("programme été"));
    let built = build(&temp.path, true, "main.e", &output);
    assert!(built.status.success(), "{}", stderr(&built));
    assert_eq!(run_program(&output), "42\n");

    // Rebuild over the existing artifact to exercise replacement.
    let rebuilt = build(&temp.path, true, "main.e", &output);
    assert!(rebuilt.status.success(), "{}", stderr(&rebuilt));
    assert_eq!(run_program(&output), "42\n");
}
