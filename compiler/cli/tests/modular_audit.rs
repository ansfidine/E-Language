//! DO017 Phase A regression tests: project containment, cycles, localized
//! module diagnostics, import depth and dependency separation.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct TestProject {
    root: PathBuf,
}

impl TestProject {
    fn new(label: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "ec-do017-audit-{label}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create test project");
        Self { root }
    }

    fn write(&self, relative: &str, contents: &str) -> PathBuf {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent");
        }
        fs::write(&path, contents).expect("write source");
        path
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    fn check(&self, relative: &str) -> Output {
        ec().arg("check")
            .arg(self.path(relative))
            .output()
            .expect("run ec check")
    }
}

impl Drop for TestProject {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn ec() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ec"))
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).to_string()
}

#[cfg(unix)]
fn symlink_file(source: &Path, destination: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(source, destination)
}

#[cfg(windows)]
fn symlink_file(source: &Path, destination: &Path) -> std::io::Result<()> {
    std::os::windows::fs::symlink_file(source, destination)
}

#[test]
fn self_two_and_three_module_cycles_are_rejected() {
    let self_cycle = TestProject::new("self-cycle");
    self_cycle.write("a.eh", "@lang en;\n#include \"a.eh\"\n");
    self_cycle.write(
        "main.e",
        "@lang en;\n#include \"a.eh\"\nfunction main() { return 0; }\n",
    );
    let output = self_cycle.check("main.e");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("E-M0010"));
    assert!(stderr(&output).contains("a -> a"));

    let two = TestProject::new("two-cycle");
    two.write("a.eh", "@lang en;\n#include \"b.eh\"\n");
    two.write("b.eh", "@lang en;\n#include \"a.eh\"\n");
    two.write(
        "main.e",
        "@lang en;\n#include \"a.eh\"\nfunction main() { return 0; }\n",
    );
    let output = two.check("main.e");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("a -> b -> a"));

    let three = TestProject::new("three-cycle");
    three.write("a.eh", "@lang en;\n#include \"b.eh\"\n");
    three.write("b.eh", "@lang en;\n#include \"c.eh\"\n");
    three.write("c.eh", "@lang en;\n#include \"a.eh\"\n");
    three.write(
        "main.e",
        "@lang en;\n#include \"a.eh\"\nfunction main() { return 0; }\n",
    );
    let output = three.check("main.e");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("a -> b -> c -> a"));
}

#[test]
fn dependency_importing_the_root_header_is_a_cycle() {
    let project = TestProject::new("root-cycle");
    project.write(
        "main.e",
        "@lang en;\n#include \"a.eh\"\nfunction main() { return 0; }\n",
    );
    project.write("main.eh", "@lang en;\n#include \"a.eh\"\n");
    project.write("a.eh", "@lang en;\n#include \"main.eh\"\n");
    let output = project.check("main.e");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("E-M0010"));
    assert!(stderr(&output).contains("main -> a -> main"));
}

#[test]
fn implementation_importing_its_own_header_remains_valid() {
    let project = TestProject::new("own-header");
    project.write("lib.eh", "@lang en;\nfunction integer value();\n");
    project.write(
        "lib.e",
        "@lang en;\n#include \"lib.eh\"\nfunction integer value() { return 7; }\n",
    );
    project.write(
        "main.e",
        "@lang en;\n#include \"lib.eh\"\nfunction main() { display value(); return 0; }\n",
    );
    let output = project.check("main.e");
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn diamond_dependencies_are_accepted_deterministically() {
    let project = TestProject::new("diamond");
    project.write("base.eh", "@lang en;\nfunction integer base();\n");
    project.write(
        "base.e",
        "@lang en;\n#include \"base.eh\"\nfunction integer base() { return 1; }\n",
    );
    project.write(
        "a.eh",
        "@lang en;\n#include \"base.eh\"\nfunction integer a();\n",
    );
    project.write(
        "a.e",
        "@lang en;\n#include \"a.eh\"\nfunction integer a() { return base(); }\n",
    );
    project.write(
        "b.eh",
        "@lang en;\n#include \"base.eh\"\nfunction integer b();\n",
    );
    project.write(
        "b.e",
        "@lang en;\n#include \"b.eh\"\nfunction integer b() { return base(); }\n",
    );
    project.write(
        "main.e",
        "@lang en;\n#include \"a.eh\"\n#include \"b.eh\"\nfunction main() { display a() + b(); return 0; }\n",
    );
    let output = project.check("main.e");
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn module_diagnostics_follow_the_root_language_and_fallback() {
    let french = TestProject::new("french-diagnostics");
    french.write("a.eh", "@lang fr;\n#inclure \"b.eh\"\n");
    french.write("b.eh", "@lang fr;\n#inclure \"a.eh\"\n");
    french.write(
        "main.e",
        "@lang fr;\n#inclure \"a.eh\"\nfonction principal() { returner 0; }\n",
    );
    let output = french.check("main.e");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("cycle de dépendances entre modules"));
    assert!(stderr(&output).contains("E-M0010"));

    let invalid_extension = TestProject::new("french-extension");
    invalid_extension.write("a.eh", "@lang fr;\n#inclure \"b.e\"\n");
    invalid_extension.write("b.e", "@lang fr;\n");
    invalid_extension.write(
        "main.e",
        "@lang fr;\n#inclure \"a.eh\"\nfonction principal() { returner 0; }\n",
    );
    let output = invalid_extension.check("main.e");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("E-M0011"));
    assert!(stderr(&output).contains("doit désigner un en-tête `.eh`"));

    let fallback = TestProject::new("fallback-diagnostics");
    fallback.write("a.eh", "@lang en;\n#include \"b.eh\"\n");
    fallback.write("b.eh", "@lang en;\n#include \"a.eh\"\n");
    fallback.write(
        "main.e",
        "@lang en;\n#include \"a.eh\"\nfunction main() { return 0; }\n",
    );
    let output = ec()
        .arg("check")
        .arg(fallback.path("main.e"))
        .arg("--diag-lang")
        .arg("fr")
        .output()
        .expect("run ec");
    assert_eq!(output.status.code(), Some(1));
    // A valid root `@lang` wins over the CLI fallback.
    assert!(stderr(&output).contains("module dependency cycle"));
}

#[test]
fn import_depth_accepts_exactly_sixty_four_edges_and_rejects_sixty_five() {
    for (label, edges, expected_code) in [
        ("depth-64", 64usize, None),
        ("depth-65", 65usize, Some("E-M0017")),
    ] {
        let project = TestProject::new(label);
        project.write(
            "main.e",
            "@lang en;\n#include \"m0.eh\"\nfunction main() { return 0; }\n",
        );
        for index in 0..edges {
            let contents = if index + 1 < edges {
                format!("@lang en;\n#include \"m{}.eh\"\n", index + 1)
            } else {
                "@lang en;\n".to_string()
            };
            project.write(&format!("m{index}.eh"), &contents);
        }
        let output = project.check("main.e");
        match expected_code {
            None => assert_eq!(output.status.code(), Some(0), "{}", stderr(&output)),
            Some(code) => {
                assert_eq!(output.status.code(), Some(1));
                assert!(stderr(&output).contains(code));
            }
        }
    }
}

#[test]
fn symlinked_headers_and_implementations_cannot_escape_the_project_root() {
    let project = TestProject::new("symlink-escape");
    let outside = project.path("outside.eh");
    project.write("outside.eh", "@lang en;\nfunction integer outside();\n");
    project.write(
        "project/main.e",
        "@lang en;\n#include \"lib.eh\"\nfunction main() { return 0; }\n",
    );
    let link = project.path("project/lib.eh");
    if symlink_file(&outside, &link).is_err() {
        // Explicitly exercise the portable containment validation when the
        // host denies symbolic-link creation.
        project.write(
            "project/main.e",
            "@lang en;\n#include \"../outside.eh\"\nfunction main() { return 0; }\n",
        );
        let output = project.check("project/main.e");
        assert_eq!(output.status.code(), Some(1));
        assert!(stderr(&output).contains("E-M0012"));
        eprintln!(
            "symlink creation unavailable on this host; exercised portable path containment instead"
        );
        return;
    }
    let output = project.check("project/main.e");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("E-M0012"));

    let implementation = TestProject::new("implementation-escape");
    implementation.write("project/lib.eh", "@lang en;\nfunction integer value();\n");
    let outside_impl = implementation.path("outside.e");
    implementation.write(
        "outside.e",
        "@lang en;\nfunction integer value() { return 1; }\n",
    );
    let impl_link = implementation.path("project/lib.e");
    if symlink_file(&outside_impl, &impl_link).is_ok() {
        implementation.write(
            "project/main.e",
            "@lang en;\n#include \"lib.eh\"\nfunction main() { display value(); return 0; }\n",
        );
        let output = implementation.check("project/main.e");
        assert_eq!(output.status.code(), Some(1));
        let stderr = stderr(&output);
        assert!(stderr.contains("E-M0012"), "{stderr}");
    }
}

#[test]
fn symlinked_cycle_aliases_are_detected() {
    let project = TestProject::new("symlink-cycle");
    project.write("a.eh", "@lang en;\n#include \"b.eh\"\n");
    project.write("b.eh", "@lang en;\n#include \"alias.eh\"\n");
    let alias = project.path("alias.eh");
    if symlink_file(&project.path("a.eh"), &alias).is_err() {
        eprintln!("symlink creation unavailable on this host; skipping alias cycle");
        return;
    }
    project.write(
        "main.e",
        "@lang en;\n#include \"a.eh\"\nfunction main() { return 0; }\n",
    );
    let output = project.check("main.e");
    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("E-M0010"));
    assert!(stderr(&output).contains("a -> b -> a"));
}
