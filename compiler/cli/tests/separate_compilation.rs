//! DO025 experimental separate-compilation differential tests.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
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
            "ec-do025-separate-{label}-{}-{stamp}",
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

fn run_with(separate: bool, source: &Path, cwd: &Path, extra: &[&str]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ec"));
    command
        .arg("run")
        .arg(source)
        .args(extra)
        .current_dir(cwd)
        .env_remove("EC_SEPARATE_COMPILATION")
        .env_remove("EC_BUILD_TRACE");
    if separate {
        command.env("EC_SEPARATE_COMPILATION", "1");
    }
    command.output().expect("ec run")
}

#[cfg(feature = "test-support")]
fn run_with_trace(
    separate: bool,
    source: &Path,
    cwd: &Path,
    extra: &[&str],
    trace: &Path,
) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ec"));
    command
        .arg("run")
        .arg(source)
        .args(extra)
        .current_dir(cwd)
        .env_remove("EC_SEPARATE_COMPILATION")
        .env("EC_BUILD_TRACE", trace);
    if separate {
        command.env("EC_SEPARATE_COMPILATION", "1");
    }
    command.output().expect("ec run")
}

#[cfg(feature = "test-support")]
fn assert_separate_trace(trace: &str) {
    assert!(trace.contains("backend=separate"), "{trace}");
    assert!(trace.contains("unit=ec_entry.c"), "{trace}");
    assert!(trace.contains("unit=ec_runtime.c"), "{trace}");
    assert!(trace.contains("unit=ec_module_"), "{trace}");
    assert!(trace.contains("link="), "{trace}");
}

#[cfg(feature = "test-support")]
fn assert_single_trace(trace: &str) {
    assert!(trace.contains("backend=single"), "{trace}");
    assert!(!trace.contains("unit=ec_module_"), "{trace}");
}

fn assert_matches_single_unit(temp: &TempDir, source: &str, extra: &[&str]) {
    let single = run_with(false, Path::new(source), &temp.path, extra);
    let separate = run_with(true, Path::new(source), &temp.path, extra);
    assert!(
        single.status.success(),
        "single-unit failed: {}",
        String::from_utf8_lossy(&single.stderr)
    );
    assert!(
        separate.status.success(),
        "separate failed: {}",
        String::from_utf8_lossy(&separate.stderr)
    );
    assert_eq!(single.stdout, separate.stdout, "{source}");
    assert_eq!(single.status.code(), separate.status.code(), "{source}");
}

#[test]
fn separate_backend_matches_single_unit_for_multiple_modules() {
    let temp = TempDir::new("differential");
    temp.write(
        "calc.eh",
        "@lang en;\nfunction integer add(integer left, integer right);\n",
    );
    temp.write(
        "calc.e",
        "@lang en;\n#include \"calc.eh\"\nfunction integer add(integer left, integer right) { return left + right; }\n",
    );
    temp.write(
        "main.e",
        "@lang en;\n#include \"calc.eh\"\nfunction main() { display add(20, 22); return 0; }\n",
    );
    assert_matches_single_unit(&temp, "main.e", &[]);
}

#[test]
fn separate_backend_preserves_mixed_language_examples() {
    if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_none() {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let cases = [
        ("examples/modular/mixed/french_library/main.e", "25\n"),
        ("examples/modular/mixed/mathematics/main.e", "9\n"),
        (
            "examples/modular/mixed/dynamic_strings/main.e",
            "Bonjour Easy C\n14\n",
        ),
        (
            "examples/modular/mixed/stabilized_collection/main.e",
            "100\n",
        ),
    ];
    for (source, expected) in cases {
        let output = run_with(true, Path::new(source), &root, &[]);
        assert!(
            output.status.success(),
            "{source}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            expected,
            "{source}"
        );
    }
}

#[test]
fn separate_backend_links_native_scalar_calls() {
    if env::var_os("EC_REQUIRE_NATIVE_TESTS").is_none() {
        return;
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = run_with(
        true,
        Path::new("examples/modular/mixed/native_interop/main.e"),
        &root,
        &[
            "--c-source",
            "examples/native/scalar.c",
            "--native-header",
            "examples/native/scalar.h",
            "--native-include",
            "examples/native",
        ],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
}

#[cfg(feature = "test-support")]
#[test]
fn run_and_build_honor_the_separate_selector_in_both_profiles() {
    let temp = TempDir::new("selector");
    temp.write("helper.eh", "@lang en;\nfunction integer answer();\n");
    temp.write(
        "helper.e",
        "@lang en;\n#include \"helper.eh\"\nfunction integer answer() { return 42; }\n",
    );
    temp.write(
        "main.e",
        "@lang en;\n#include \"helper.eh\"\nfunction main() { display answer(); return 0; }\n",
    );
    for profile in [Vec::new(), vec!["--release"]] {
        let label = if profile.is_empty() {
            "debug"
        } else {
            "release"
        };
        let single_trace = temp.path.join(format!("single-{label}.trace"));
        let single = run_with_trace(
            false,
            Path::new("main.e"),
            &temp.path,
            &profile,
            &single_trace,
        );
        assert!(single.status.success());
        assert_eq!(String::from_utf8_lossy(&single.stdout), "42\n");
        let text = fs::read_to_string(&single_trace).expect("single trace");
        assert_single_trace(&text);

        let separate_trace = temp.path.join(format!("separate-{label}.trace"));
        let separate = run_with_trace(
            true,
            Path::new("main.e"),
            &temp.path,
            &profile,
            &separate_trace,
        );
        assert!(
            separate.status.success(),
            "{}",
            String::from_utf8_lossy(&separate.stderr)
        );
        assert_eq!(String::from_utf8_lossy(&separate.stdout), "42\n");
        let text = fs::read_to_string(&separate_trace).expect("separate trace");
        assert_separate_trace(&text);

        let executable = temp.path.join(format!(
            "program-{label}{}",
            if cfg!(windows) { ".exe" } else { "" }
        ));
        let build_trace = temp.path.join(format!("build-{label}.trace"));
        let mut build = Command::new(env!("CARGO_BIN_EXE_ec"));
        build
            .arg("build")
            .arg("main.e")
            .args(&profile)
            .arg("-o")
            .arg(&executable)
            .current_dir(&temp.path)
            .env("EC_SEPARATE_COMPILATION", "1")
            .env("EC_BUILD_TRACE", &build_trace);
        let build = build.output().expect("separate build");
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
        assert!(executable.is_file());
        let text = fs::read_to_string(&build_trace).expect("build trace");
        assert_separate_trace(&text);
    }
}

#[cfg(feature = "test-support")]
#[test]
fn backend_trace_detects_a_bypassed_selector() {
    // Mutation test: the trace verifier must reject the single-unit trace.
    let single = "backend=single\n";
    assert_single_trace(single);
    let result = std::panic::catch_unwind(|| assert_separate_trace(single));
    assert!(
        result.is_err(),
        "single-unit trace was accepted as separate"
    );
}

#[test]
fn competing_builds_are_locked_out_without_replacing_the_previous_output() {
    let temp = TempDir::new("destination-lock");
    temp.write(
        "main.e",
        "@lang en;\nfunction main() { display 42; return 0; }\n",
    );
    let executable = temp.path.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    let build = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("build")
        .arg("main.e")
        .arg("-o")
        .arg(&executable)
        .current_dir(&temp.path)
        .output()
        .expect("initial build");
    assert!(build.status.success());
    let before = fs::read(&executable).expect("initial executable");

    let lock = temp.path.join(if cfg!(windows) {
        ".program.exe.ec-lock"
    } else {
        ".program.ec-lock"
    });
    let held = ec_fslock::FileLock::acquire(&lock).expect("test-held OS lock");
    let blocked = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("build")
        .arg("main.e")
        .arg("-o")
        .arg(&executable)
        .current_dir(&temp.path)
        .env("EC_SEPARATE_COMPILATION", "1")
        .output()
        .expect("blocked build");
    assert!(!blocked.status.success());
    assert!(String::from_utf8_lossy(&blocked.stderr).contains("locked by another build"));
    assert_eq!(fs::read(&executable).expect("preserved executable"), before);

    drop(held);
    let rebuilt = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("build")
        .arg("main.e")
        .arg("-o")
        .arg(&executable)
        .current_dir(&temp.path)
        .env("EC_SEPARATE_COMPILATION", "1")
        .output()
        .expect("rebuilt");
    assert!(
        rebuilt.status.success(),
        "{}",
        String::from_utf8_lossy(&rebuilt.stderr)
    );
    let output = Command::new(&executable).output().expect("run");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "42\n");
}

#[cfg(feature = "test-support")]
fn module_symbols(source: &str) -> Vec<String> {
    let bytes = source.as_bytes();
    let mut symbols = Vec::new();
    let mut index = 0;
    while index + 5 <= bytes.len() {
        if &bytes[index..index + 5] == b"ec_m_" {
            let start = index;
            index += 5;
            while index < bytes.len()
                && (bytes[index].is_ascii_alphanumeric() || bytes[index] == b'_')
            {
                index += 1;
            }
            symbols.push(source[start..index].to_string());
        } else {
            index += 1;
        }
    }
    symbols
}

#[cfg(feature = "test-support")]
fn preserved_staging(temp: &TempDir, source: &str, trace: &Path) -> PathBuf {
    let output = temp.path.join("program-preserved");
    let result = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("build")
        .arg(source)
        .arg("-o")
        .arg(&output)
        .current_dir(&temp.path)
        .env("EC_SEPARATE_COMPILATION", "1")
        .env("EC_KEEP_SEPARATE_ARTIFACTS", "1")
        .env("EC_BUILD_TRACE", trace)
        .output()
        .expect("preserved build");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let text = fs::read_to_string(trace).expect("trace");
    let staging = text
        .lines()
        .find_map(|line| line.strip_prefix("staging="))
        .expect("staging trace");
    PathBuf::from(staging)
}

#[cfg(feature = "test-support")]
#[test]
fn module_symbols_are_stable_across_relocation_order_and_unrelated_insertion() {
    let temp = TempDir::new("identity");
    let write_project = |root: &str| {
        temp.write(
            &format!("{root}/calc.eh"),
            "@lang en;\nfunction integer add(integer left, integer right);\n",
        );
        temp.write(
            &format!("{root}/calc.e"),
            "@lang en;\n#include \"calc.eh\"\nfunction integer add(integer left, integer right) { return left + right; }\n",
        );
        temp.write(
            &format!("{root}/main.e"),
            "@lang en;\n#include \"calc.eh\"\nfunction main() { display add(20, 22); return 0; }\n",
        );
    };
    write_project("first");
    write_project("second");
    let first_trace = temp.path.join("first.trace");
    let second_trace = temp.path.join("second.trace");
    let first_staging = preserved_staging(&temp, "first/main.e", &first_trace);
    let second_staging = preserved_staging(&temp, "second/main.e", &second_trace);
    let read_module = |staging: &Path| {
        let mut text = String::new();
        for entry in fs::read_dir(staging)
            .expect("staging")
            .filter_map(|entry| entry.ok())
        {
            if entry
                .file_name()
                .to_string_lossy()
                .starts_with("ec_module_")
            {
                text.push_str(&fs::read_to_string(entry.path()).expect("module source"));
                text.push('\n');
            }
        }
        assert!(!text.is_empty(), "module unit");
        text
    };
    let first_symbols = module_symbols(&read_module(&first_staging));
    let second_symbols = module_symbols(&read_module(&second_staging));
    assert!(!first_symbols.is_empty());
    assert_eq!(first_symbols, second_symbols);
    assert!(first_symbols.iter().any(|name| name.ends_with("_add_f")));

    // Reordering declarations and inserting an unrelated private function must
    // not change the public `add` symbol.
    temp.write(
        "third/calc.eh",
        "@lang en;\nfunction integer add(integer left, integer right);\n",
    );
    temp.write(
        "third/calc.e",
        "@lang en;\n#include \"calc.eh\"\nfunction integer unrelated(integer value) { return value; }\nfunction integer add(integer left, integer right) { return left + right; }\n",
    );
    temp.write(
        "third/main.e",
        "@lang en;\n#include \"calc.eh\"\nfunction main() { display add(20, 22); return 0; }\n",
    );
    let third_trace = temp.path.join("third.trace");
    let third_staging = preserved_staging(&temp, "third/main.e", &third_trace);
    let third_symbols = module_symbols(&read_module(&third_staging));
    assert!(third_symbols.iter().any(|name| name.ends_with("_add_f")));
    assert!(third_symbols
        .iter()
        .any(|name| name.ends_with("_unrelated_p")));
    let public_add = |symbols: &[String]| {
        symbols
            .iter()
            .find(|name| name.ends_with("_add_f"))
            .cloned()
            .expect("public add")
    };
    assert_eq!(public_add(&first_symbols), public_add(&third_symbols));
}

#[test]
fn separate_runtime_registry_is_authoritative_across_modules() {
    let temp = TempDir::new("runtime-identity");
    temp.write(
        "memory_helper.eh",
        "@lang en;\nfunction Pointer<integer> allocate_value(integer value);\nfunction integer release_value(Pointer<integer> value);\n",
    );
    temp.write(
        "memory_helper.e",
        "@lang en;\n#include<memory.eh>\n#include \"memory_helper.eh\"\nfunction Pointer<integer> allocate_value(integer value) { define Pointer<integer> result = MemoryAllocate<integer>(1); PointerValue(result) = value; return result; }\nfunction integer release_value(Pointer<integer> value) { MemoryFree(value); return 0; }\n",
    );
    temp.write(
        "main.e",
        "@lang en;\n#include<memory.eh>\n#include \"memory_helper.eh\"\nfunction main() { define Pointer<integer> value = allocate_value(42); if (value == null) { return 1; } display PointerValue(value); if (release_value(value) != 0) { return 2; } value = null; display 1; return 0; }\n",
    );
    let single = run_with(false, Path::new("main.e"), &temp.path, &[]);
    let separate = run_with(true, Path::new("main.e"), &temp.path, &[]);
    assert!(
        single.status.success(),
        "single: {}",
        String::from_utf8_lossy(&single.stderr)
    );
    assert!(
        separate.status.success(),
        "separate: {}",
        String::from_utf8_lossy(&separate.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&single.stdout), "42\n1\n");
    assert_eq!(single.stdout, separate.stdout);
}

#[cfg(feature = "test-support")]
#[test]
fn failed_separate_manifest_or_link_preserves_the_previous_executable() {
    let temp = TempDir::new("publication-fault");
    temp.write(
        "main.e",
        "@lang en;\nfunction main() { display 42; return 0; }\n",
    );
    let executable = temp.path.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    let build = |failure: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ec"));
        command
            .arg("build")
            .arg("main.e")
            .arg("-o")
            .arg(&executable)
            .current_dir(&temp.path)
            .env("EC_SEPARATE_COMPILATION", "1");
        if let Some(failure) = failure {
            command.env(failure, "1");
        }
        command.output().expect("build")
    };
    let initial = build(None);
    assert!(initial.status.success());
    let before = fs::read(&executable).expect("initial executable");
    for failure in [
        "EC_TEST_FAIL_SEPARATE_MANIFEST",
        "EC_TEST_FAIL_SEPARATE_LINK",
    ] {
        let output = build(Some(failure));
        assert!(!output.status.success(), "{failure}");
        assert_eq!(
            fs::read(&executable).expect("preserved executable"),
            before,
            "{failure}"
        );
    }
    let rebuilt = build(None);
    assert!(
        rebuilt.status.success(),
        "{}",
        String::from_utf8_lossy(&rebuilt.stderr)
    );
}

#[cfg(feature = "test-support")]
fn manifest_module_line(staging: &Path) -> String {
    fs::read_to_string(staging.join("ec_manifest"))
        .expect("manifest")
        .lines()
        .find(|line| line.starts_with("module=local:calc"))
        .expect("calc module row")
        .to_string()
}

#[cfg(feature = "test-support")]
#[test]
fn manifest_content_and_interface_fingerprints_distinguish_change_classes() {
    let temp = TempDir::new("manifest-fingerprints");
    temp.write(
        "calc.eh",
        "@lang en;\nfunction integer add(integer left, integer right);\n",
    );
    temp.write(
        "calc.e",
        "@lang en;\n#include \"calc.eh\"\nfunction integer add(integer left, integer right) { return left + right; }\n",
    );
    temp.write(
        "main.e",
        "@lang en;\n#include \"calc.eh\"\nfunction main() { display add(20, 22); return 0; }\n",
    );
    let first_trace = temp.path.join("first.trace");
    let first = preserved_staging(&temp, "main.e", &first_trace);
    let first_line = manifest_module_line(&first);
    let first_sources = fs::read_to_string(first.join("ec_manifest"))
        .expect("manifest")
        .lines()
        .find(|line| line.starts_with("sources_sha256="))
        .expect("source digest")
        .to_string();

    // Implementation-only change: source hash changes, interface hash remains.
    temp.write(
        "calc.e",
        "@lang en;\n#include \"calc.eh\"\nfunction integer add(integer left, integer right) { /* changed */ return left + right; }\n",
    );
    let second_trace = temp.path.join("second.trace");
    let second = preserved_staging(&temp, "main.e", &second_trace);
    let second_line = manifest_module_line(&second);
    let second_sources = fs::read_to_string(second.join("ec_manifest"))
        .expect("manifest")
        .lines()
        .find(|line| line.starts_with("sources_sha256="))
        .expect("source digest")
        .to_string();
    assert_ne!(first_sources, second_sources);
    assert_ne!(first_line, second_line);
    assert_eq!(
        first_line.rsplit('\t').next(),
        second_line.rsplit('\t').next(),
        "implementation change must not alter the public interface digest"
    );

    // Public interface change: the interface digest changes while source identity
    // remains the same path.
    temp.write(
        "calc.eh",
        "@lang en;\nfunction integer add(integer left, integer right);\nfunction integer extra();\n",
    );
    temp.write(
        "calc.e",
        "@lang en;\n#include \"calc.eh\"\nfunction integer add(integer left, integer right) { return left + right; }\nfunction integer extra() { return 7; }\n",
    );
    let third_trace = temp.path.join("third.trace");
    let third = preserved_staging(&temp, "main.e", &third_trace);
    let third_line = manifest_module_line(&third);
    assert_ne!(
        first_line.rsplit('\t').next(),
        third_line.rsplit('\t').next(),
        "public interface change must alter the interface digest"
    );
}

#[cfg(feature = "test-support")]
#[test]
fn separate_runtime_interface_keeps_private_registries_in_one_runtime_unit() {
    let temp = TempDir::new("runtime-interface");
    temp.write(
        "main.e",
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> value = MemoryAllocate<integer>(1); PointerValue(value) = 7; display PointerValue(value); MemoryFree(value); value = null; return 0; }\n",
    );
    let trace = temp.path.join("trace");
    let staging = preserved_staging(&temp, "main.e", &trace);
    let trace_text = fs::read_to_string(&trace).expect("trace");
    assert_eq!(trace_text.matches("unit=ec_runtime.c").count(), 1);
    let header = fs::read_to_string(staging.join("ec_runtime.h")).expect("runtime header");
    let types = fs::read_to_string(staging.join("ec_types.h")).expect("types header");
    let runtime = fs::read_to_string(staging.join("ec_runtime.c")).expect("runtime");
    assert!(!header.contains("static ec_memory_slot"));
    assert!(!types.contains("static ec_memory_slot"));
    assert!(!header.contains("static ec_file_slots"));
    assert!(runtime.contains("static ec_memory_slot"));
    assert!(runtime.contains("ec_memory_slots"));
    assert!(header.contains("ec_memory_record"));
    let modules: Vec<PathBuf> = fs::read_dir(&staging)
        .expect("staging")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with("ec_module_") && name.ends_with(".h"))
                .unwrap_or(false)
        })
        .collect();
    for module in &modules {
        let text = fs::read_to_string(module).expect("module header");
        assert!(!text.contains("static ec_memory_slot"));
    }
    assert!(staging.join("ec_entry.c").is_file());
}

#[cfg(not(feature = "test-support"))]
#[test]
fn ordinary_binary_ignores_legacy_test_environment() {
    let temp = TempDir::new("ordinary-isolation");
    temp.write(
        "main.e",
        "@lang en;\nfunction main() { display 42; return 0; }\n",
    );
    let protected = temp.path.join("protected.txt");
    fs::write(&protected, b"UNCHANGED\n").expect("protected");
    let publish_marker = temp.path.join("publish.marker");
    let install_marker = temp.path.join("install.marker");
    let executable = temp.path.join(if cfg!(windows) {
        "program.exe"
    } else {
        "program"
    });
    let output = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("build")
        .arg("main.e")
        .arg("-o")
        .arg(&executable)
        .current_dir(&temp.path)
        .env("EC_SEPARATE_COMPILATION", "1")
        .env("EC_BUILD_TRACE", &protected)
        .env("EC_TEST_FAIL_SEPARATE_UNIT", "ec_runtime.c")
        .env("EC_TEST_FAIL_SEPARATE_MANIFEST", "1")
        .env("EC_TEST_FAIL_SEPARATE_LINK", "1")
        .env("EC_KEEP_SEPARATE_ARTIFACTS", "1")
        .env("EC_TEST_PAUSE_BEFORE_PUBLISH", &publish_marker)
        .env("EC_TEST_PAUSE_BEFORE_INSTALL", &install_marker)
        .env("EC_TEST_CORRUPT_MANIFEST", "runtime_abi=1>>runtime_abi=2")
        .output()
        .expect("ordinary build");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read(&protected).expect("protected after"),
        b"UNCHANGED\n"
    );
    assert!(
        !publish_marker.exists() && !install_marker.exists(),
        "publication pause instrumentation must not exist in an ordinary build"
    );
    let run = Command::new(&executable).output().expect("run");
    assert_eq!(String::from_utf8_lossy(&run.stdout), "42\n");
}

#[cfg(feature = "test-support")]
#[test]
fn separate_module_headers_are_public_only_and_entry_is_dedicated() {
    let temp = TempDir::new("module-interface");
    temp.write(
        "calc.eh",
        "@lang en;\nfunction integer add(integer left, integer right);\n",
    );
    temp.write(
        "calc.e",
        "@lang en;\n#include \"calc.eh\"\nfunction integer helper(integer value) { return value + 1; }\nfunction integer add(integer left, integer right) { return helper(left) + right; }\n",
    );
    temp.write(
        "main.e",
        "@lang en;\n#include \"calc.eh\"\nfunction main() { display add(20, 21); return 0; }\n",
    );
    let trace = temp.path.join("trace");
    let staging = preserved_staging(&temp, "main.e", &trace);
    let trace_text = fs::read_to_string(&trace).expect("trace");
    let link = trace_text
        .lines()
        .find_map(|line| line.strip_prefix("link="))
        .expect("link trace");
    assert!(link.starts_with("ec_entry."), "{link}");
    assert!(
        link.ends_with("ec_runtime.o") || link.ends_with("ec_runtime.obj"),
        "{link}"
    );
    let module_headers: Vec<PathBuf> = fs::read_dir(&staging)
        .expect("staging")
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .map(|name| name.starts_with("ec_module_") && name.ends_with(".h"))
                .unwrap_or(false)
        })
        .collect();
    let calc_header = module_headers
        .iter()
        .find_map(|path| {
            let text = fs::read_to_string(path).ok()?;
            text.contains("_add_f").then_some(text)
        })
        .expect("public calc header");
    assert!(calc_header.contains("_add_f"));
    assert!(!calc_header.contains("_helper_p"));
    let calc_module = module_headers
        .iter()
        .filter_map(|path| {
            let source = path.with_extension("c");
            fs::read_to_string(source).ok()
        })
        .find(|text| text.contains("_helper_p"))
        .expect("private helper definition");
    assert!(calc_module.contains("_add_f"));
    let entry = fs::read_to_string(staging.join("ec_entry.c")).expect("entry unit");
    assert!(entry.contains("int main(void)"));
    assert_eq!(trace_text.matches("unit=ec_runtime.c").count(), 1);
}

#[cfg(unix)]
#[test]
fn killed_lock_holder_releases_the_destination_for_restart() {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;
    let temp = TempDir::new("killed-holder");
    temp.write(
        "main.e",
        "@lang en;\nfunction main() { display 42; return 0; }\n",
    );
    let executable = temp.path.join("program");
    let lock = temp.path.join(".program.ec-lock");
    let mut holder = Command::new("python3")
        .arg("-c")
        .arg("import fcntl,sys,time; f=open(sys.argv[1],'w'); fcntl.flock(f,fcntl.LOCK_EX); print('locked',flush=True); time.sleep(60)")
        .arg(&lock)
        .stdout(Stdio::piped())
        .spawn()
        .expect("lock holder");
    let mut line = String::new();
    BufReader::new(holder.stdout.take().expect("holder stdout"))
        .read_line(&mut line)
        .expect("holder readiness");
    assert_eq!(line.trim(), "locked");
    let blocked = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("build")
        .arg("main.e")
        .arg("-o")
        .arg(&executable)
        .current_dir(&temp.path)
        .env("EC_SEPARATE_COMPILATION", "1")
        .output()
        .expect("blocked build");
    assert!(!blocked.status.success());
    holder.kill().expect("kill holder");
    holder.wait().expect("reap holder");
    let rebuilt = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("build")
        .arg("main.e")
        .arg("-o")
        .arg(&executable)
        .current_dir(&temp.path)
        .env("EC_SEPARATE_COMPILATION", "1")
        .output()
        .expect("restart build");
    assert!(
        rebuilt.status.success(),
        "{}",
        String::from_utf8_lossy(&rebuilt.stderr)
    );
    let run = Command::new(&executable).output().expect("run");
    assert_eq!(String::from_utf8_lossy(&run.stdout), "42\n");
}

#[test]
fn separate_backend_preserves_negative_runtime_contracts() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (source, code) in [
        ("tests/native/sanitizer_index_oob.e", "E-R0010"),
        ("tests/native/sanitizer_overflow.e", "E-R0001"),
        ("tests/native/sanitizer_null_deref.e", "E-R0012"),
    ] {
        let single = run_with(false, Path::new(source), &root, &[]);
        let separate = run_with(true, Path::new(source), &root, &[]);
        assert!(
            !single.status.success(),
            "{source} single unexpectedly succeeded"
        );
        assert!(
            !separate.status.success(),
            "{source} separate unexpectedly succeeded"
        );
        assert_eq!(single.status.code(), separate.status.code(), "{source}");
        let single_err = String::from_utf8_lossy(&single.stderr);
        let separate_err = String::from_utf8_lossy(&separate.stderr);
        assert!(single_err.contains(code), "{source} single: {single_err}");
        assert!(
            separate_err.contains(code),
            "{source} separate: {separate_err}"
        );
    }
}

#[cfg(feature = "test-support")]
#[test]
fn manifest_interface_fingerprint_covers_return_types_and_structure_layouts() {
    let temp = TempDir::new("abi-shapes");
    temp.write(
        "shapes.eh",
        "@lang en;\nstruct Pair { integer left; integer right; }\nfunction integer measure(Pair value);\n",
    );
    temp.write(
        "shapes.e",
        "@lang en;\n#include \"shapes.eh\"\nfunction integer measure(Pair value) { return value.left + value.right; }\n",
    );
    temp.write(
        "main.e",
        "@lang en;\n#include \"shapes.eh\"\nfunction main() { display 42; return 0; }\n",
    );
    let interface_of = |staging: &Path| {
        fs::read_to_string(staging.join("ec_manifest"))
            .expect("manifest")
            .lines()
            .find(|line| line.starts_with("module=local:shapes"))
            .expect("shapes module row")
            .rsplit('\t')
            .next()
            .expect("interface digest")
            .to_string()
    };
    let first_trace = temp.path.join("first.trace");
    let first_interface = interface_of(&preserved_staging(&temp, "main.e", &first_trace));

    // Return type change: same parameter list, different ABI.
    temp.write(
        "shapes.eh",
        "@lang en;\nstruct Pair { integer left; integer right; }\nfunction long measure(Pair value);\n",
    );
    temp.write(
        "shapes.e",
        "@lang en;\n#include \"shapes.eh\"\nfunction long measure(Pair value) { return value.left + value.right; }\n",
    );
    let second_trace = temp.path.join("second.trace");
    let second_interface = interface_of(&preserved_staging(&temp, "main.e", &second_trace));
    assert_ne!(
        first_interface, second_interface,
        "a return type change must alter the canonical interface fingerprint"
    );

    // Structure layout change with an unchanged function signature.
    temp.write(
        "shapes.eh",
        "@lang en;\nstruct Pair { long left; integer right; }\nfunction long measure(Pair value);\n",
    );
    temp.write(
        "shapes.e",
        "@lang en;\n#include \"shapes.eh\"\nfunction long measure(Pair value) { return value.left + value.right; }\n",
    );
    let third_trace = temp.path.join("third.trace");
    let third_interface = interface_of(&preserved_staging(&temp, "main.e", &third_trace));
    assert_ne!(
        second_interface, third_interface,
        "a structure layout change must alter the canonical interface fingerprint"
    );
}

#[cfg(feature = "test-support")]
#[test]
fn manifest_binds_native_inputs_capabilities_and_relocated_identities() {
    let temp = TempDir::new("native-binding");
    let write_project = |root: &str, header_comment: &str| {
        temp.write(
            &format!("{root}/local.eh"),
            "@lang en;\nfunction integer local_value();\n",
        );
        temp.write(
            &format!("{root}/local.e"),
            "@lang en;\n#include \"local.eh\"\nfunction integer local_value() { return 1; }\n",
        );
        temp.write(
            &format!("{root}/main.e"),
            "@lang en;\n#include<memory.eh>\n#include \"local.eh\"\nextern \"C\" { function integer answer(); }\nfunction main() { define Pointer<integer> value = MemoryAllocate<integer>(1); PointerValue(value) = answer() + local_value() - 1; display PointerValue(value); MemoryFree(value); value = null; return 0; }\n",
        );
        temp.write(
            &format!("{root}/helper.h"),
            &format!("#pragma once\n{header_comment}int answer(void);\n"),
        );
        temp.write(
            &format!("{root}/helper.c"),
            "#include \"helper.h\"\nint answer(void) { return 42; }\n",
        );
    };
    write_project("first", "");
    write_project("second", "");
    let staging_of = |root: &str, label: &str| {
        let trace = temp.path.join(format!("{label}.trace"));
        // Native include directories must resolve for a native build, so the
        // project directory is passed explicitly.
        let output = temp.path.join(format!("{label}-program"));
        let result = Command::new(env!("CARGO_BIN_EXE_ec"))
            .arg("build")
            .arg(format!("{root}/main.e"))
            .args([
                "--c-source",
                &format!("{root}/helper.c"),
                "--native-header",
                &format!("{root}/helper.h"),
                "--native-include",
                &temp.path.join(root).display().to_string(),
            ])
            .arg("-o")
            .arg(&output)
            .current_dir(&temp.path)
            .env("EC_SEPARATE_COMPILATION", "1")
            .env("EC_KEEP_SEPARATE_ARTIFACTS", "1")
            .env("EC_BUILD_TRACE", &trace)
            .output()
            .expect("native separate build");
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let text = fs::read_to_string(&trace).expect("trace");
        let staging = text
            .lines()
            .find_map(|line| line.strip_prefix("staging="))
            .expect("staging trace");
        PathBuf::from(staging)
    };
    let first = staging_of("first", "first");
    let first_manifest = fs::read_to_string(first.join("ec_manifest")).expect("manifest");
    let record = |text: &str, prefix: &str| {
        text.lines()
            .find(|line| line.starts_with(prefix))
            .unwrap_or_else(|| panic!("missing {prefix}"))
            .to_string()
    };
    assert!(record(&first_manifest, "native_sources=").contains("helper.c\t"));
    assert!(record(&first_manifest, "native_headers=").contains("helper.h\t"));
    assert!(
        record(&first_manifest, "capabilities=").contains("memory=true"),
        "{}",
        record(&first_manifest, "capabilities=")
    );
    let first_interfaces: Vec<String> = first_manifest
        .lines()
        .filter(|line| line.starts_with("module="))
        .map(|line| line.rsplit('\t').next().expect("interface").to_string())
        .collect();
    assert!(!first_interfaces.is_empty());

    // Relocated project: module identities and interface fingerprints are stable
    // even though every path differs.
    let second = staging_of("second", "second");
    let second_manifest = fs::read_to_string(second.join("ec_manifest")).expect("manifest");
    let second_interfaces: Vec<String> = second_manifest
        .lines()
        .filter(|line| line.starts_with("module="))
        .map(|line| line.rsplit('\t').next().expect("interface").to_string())
        .collect();
    assert_eq!(first_interfaces, second_interfaces);
    assert_eq!(
        record(&first_manifest, "native_headers=")
            .rsplit('\t')
            .next(),
        record(&second_manifest, "native_headers=")
            .rsplit('\t')
            .next(),
        "identical native headers must produce identical digests across relocation"
    );

    // Native header content change is reflected in the recorded digest.
    write_project("first", "/* changed */\n");
    let third = staging_of("first", "third");
    let third_manifest = fs::read_to_string(third.join("ec_manifest")).expect("manifest");
    assert_ne!(
        record(&first_manifest, "native_headers="),
        record(&third_manifest, "native_headers="),
        "a native header change must alter the recorded native input digest"
    );
}

#[cfg(feature = "test-support")]
#[test]
fn manifest_binds_exact_module_sources_for_shared_basenames() {
    let temp = TempDir::new("source-identity");
    for (directory, name) in [("a", "left"), ("b", "right")] {
        temp.write(
            &format!("{directory}/report.eh"),
            &format!("@lang en;\nfunction integer {name}();\n"),
        );
        temp.write(
            &format!("{directory}/report.e"),
            &format!(
                "@lang en;\n#include \"report.eh\"\nfunction integer {name}() {{ return 1; }}\n"
            ),
        );
    }
    temp.write(
        "main.e",
        "@lang en;\n#include \"a/report.eh\"\n#include \"b/report.eh\"\nfunction main() { display left() + right(); return 0; }\n",
    );
    let trace = temp.path.join("trace");
    let staging = preserved_staging(&temp, "main.e", &trace);
    let manifest = fs::read_to_string(staging.join("ec_manifest")).expect("manifest");
    let left = manifest
        .lines()
        .find(|line| line.starts_with("module=local:a/report"))
        .expect("left module");
    let right = manifest
        .lines()
        .find(|line| line.starts_with("module=local:b/report"))
        .expect("right module");
    assert!(left.contains("a/report.e#"), "{left}");
    assert!(right.contains("b/report.e#"), "{right}");
    assert!(!left.contains("b/report.e#"), "{left}");
    assert!(!right.contains("a/report.e#"), "{right}");
}

#[cfg(feature = "test-support")]
#[test]
fn manifest_interface_fingerprint_covers_ordered_parameter_types() {
    let temp = TempDir::new("abi-parameters");
    temp.write(
        "probe.eh",
        "@lang en;\nfunction integer probe(integer value);\n",
    );
    temp.write(
        "probe.e",
        "@lang en;\n#include \"probe.eh\"\nfunction integer probe(integer value) { return value; }\n",
    );
    temp.write(
        "main.e",
        "@lang en;\n#include \"probe.eh\"\nfunction main() { display 42; return 0; }\n",
    );
    let first_trace = temp.path.join("first.trace");
    let first = preserved_staging(&temp, "main.e", &first_trace);
    let first_line = fs::read_to_string(first.join("ec_manifest"))
        .expect("manifest")
        .lines()
        .find(|line| line.starts_with("module=local:probe"))
        .expect("probe module row")
        .to_string();
    temp.write(
        "probe.eh",
        "@lang en;\nfunction integer probe(long value);\n",
    );
    temp.write(
        "probe.e",
        "@lang en;\n#include \"probe.eh\"\nfunction integer probe(long value) { return 1; }\n",
    );
    let second_trace = temp.path.join("second.trace");
    let second = preserved_staging(&temp, "main.e", &second_trace);
    let second_line = fs::read_to_string(second.join("ec_manifest"))
        .expect("manifest")
        .lines()
        .find(|line| line.starts_with("module=local:probe"))
        .expect("probe module row")
        .to_string();
    assert_ne!(
        first_line.rsplit('\t').next(),
        second_line.rsplit('\t').next(),
        "same-arity parameter type change must alter the ABI fingerprint"
    );
}
