//! ELib metadata-driven runtime dependency selection tests.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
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
        let path = std::env::temp_dir().join(format!(
            "ec-elib-runtime-{label}-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn translate(label: &str, source: &str) -> String {
    let temp = TempDir::new(label);
    let path = temp.path.join("main.e");
    fs::write(&path, source).expect("write source");
    let output = Command::new(env!("CARGO_BIN_EXE_ec"))
        .arg("translate")
        .arg(&path)
        .arg("--to")
        .arg("c")
        .output()
        .expect("translate");
    assert!(
        output.status.success(),
        "translate failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn runtime_capabilities_follow_imported_modules() {
    let neither = translate(
        "neither",
        "@lang en;\nfunction main() { display 1; return 0; }\n",
    );
    assert!(!neither.contains("ec_dynarray"));
    assert!(!neither.contains("ec_memory_allocate_core"));
    assert!(!neither.contains("ec_file_open"));
    assert!(!neither.contains(
        "typedef struct {
    uint32_t magic;"
    ));

    let memory = translate(
        "memory",
        "@lang en;\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); if (p == null) { return 1; } MemoryFill(p, 0, 1, 5); MemoryFree(p); return 0; }\n",
    );
    assert!(memory.contains("ec_memory_allocate_core"));
    assert!(memory.contains("ec_memory_fill"));
    assert!(!memory.contains("ec_dynarray"));

    let collection = translate(
        "collection",
        "@lang en;\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); if (not ArrayAppend(PointerAddress(a), 1)) { return 1; } ArrayFree(PointerAddress(a)); return 0; }\n",
    );
    assert!(collection.contains("ec_dynarray"));
    assert!(collection.contains("ec_dyn_append"));
    assert!(collection.contains("ec_memory_allocate_core"));
    assert_eq!(collection.matches("ec_dynarray ec_dyn_create").count(), 1);
    assert_eq!(
        collection
            .matches("typedef struct {\n    void *data;")
            .count(),
        1
    );

    let both = translate(
        "both",
        "@lang en;\n#include<collection.eh>\n#include<memory.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); define Pointer<integer> p = MemoryAllocate<integer>(1); if (p == null) { return 1; } MemoryFill(p, 0, 1, 5); ArrayFree(PointerAddress(a)); MemoryFree(p); return 0; }\n",
    );
    assert!(both.contains("ec_dyn_append"));
    assert!(both.contains("ec_memory_fill"));
    assert_eq!(both.matches("void ec_init_runtime").count(), 1);
    assert_eq!(both.matches("typedef struct {\n    void *data;").count(), 1);

    let file = translate(
        "file",
        "@lang en;\n#include<file.eh>\nfunction main() { if (not write(\"a.txt\", \"x\")) { return 1; } return 0; }\n",
    );
    assert!(file.contains("ec_file_write_text"));
    assert!(file.contains("ec_file_open"));
    assert_eq!(file.matches("ec_file_status ec_file_open(").count(), 1);
    assert!(!file.contains("ec_dynarray"));
    assert!(file.contains("ec_string_create"));
    assert!(file.contains("ec_memory_allocate_core"));

    let memory_file = translate(
        "memory-file",
        "@lang en;\n#include<file.eh>\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); if (p == null) { return 1; } MemoryFree(p); if (not write(\"a.txt\", \"x\")) { return 2; } return 0; }\n",
    );
    assert!(memory_file.contains("ec_file_write_text"));
    assert!(memory_file.contains("ec_memory_allocate_core"));
    assert_eq!(
        memory_file.matches("ec_file_write_text(ec_string").count(),
        1
    );

    let all = translate(
        "all",
        "@lang en;\n#include<file.eh>\n#include<collection.eh>\n#include<memory.eh>\n#include<string.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); define Pointer<integer> p = MemoryAllocate<integer>(1); if (p == null) { return 1; } MemoryFree(p); define DynamicString s = StringCreate(); StringFree(PointerAddress(s)); if (not write(\"a.txt\", \"x\")) { return 2; } ArrayFree(PointerAddress(a)); return 0; }\n",
    );
    assert!(all.contains("ec_file_write_text"));
    assert!(all.contains("ec_file_open"));
    assert!(all.contains("ec_dynarray"));
    assert!(all.contains("ec_memory_allocate_core"));
    assert!(all.contains("ec_string_create"));
    assert_eq!(all.matches("ec_file_write_text(ec_string").count(), 1);
    assert_eq!(all.matches("ec_file_status ec_file_open(").count(), 1);

    let string = translate(
        "string",
        "@lang en;\n#include<string.eh>\nfunction main() { define DynamicString s = StringCreate(); if (not StringAppend(PointerAddress(s), \"x\")) { return 1; } if (StringLength(s) != 1) { return 2; } StringFree(PointerAddress(s)); return 0; }\n",
    );
    assert!(string.contains("ec_string_create"));
    assert!(string.contains("ec_dynamic_string"));
    assert!(string.contains("ec_memory_allocate_core"));
    assert_eq!(
        string
            .matches("ec_dynamic_string ec_string_create(")
            .count(),
        1
    );
    assert!(!string.contains("ec_file_open"));

    let file_reading = translate(
        "file-reading",
        "@lang en;\n#include<file.eh>\n#include<string.eh>\nfunction main() { define File f = FileInit(); define DynamicString s = StringCreate(); define long n = 0; define boolean e = false; if (FileOpen(PointerAddress(f), \"a.txt\", ReadMode) != FileSuccess) { return 1; } if (FileRead(PointerAddress(f), PointerAddress(s), 10, PointerAddress(n)) != FileSuccess) { return 2; } if (FileEnd(PointerAddress(f), PointerAddress(e)) != FileSuccess) { return 3; } if (FileClose(PointerAddress(f)) != FileSuccess) { return 4; } StringFree(PointerAddress(s)); return 0; }\n",
    );
    assert!(file_reading.contains("ec_file_read"));
    assert!(file_reading.contains("ec_file_end"));
    assert!(file_reading.contains("ec_string_create"));

    let dynamic_write = translate(
        "dynamic-write",
        "@lang en;\n#include<file.eh>\n#include<string.eh>\nfunction main() { define DynamicString s = StringCreate(); if (not write(\"a.txt\", s)) { return 1; } StringFree(PointerAddress(s)); return 0; }\n",
    );
    assert!(dynamic_write.contains("ec_string_view"));
    assert!(dynamic_write.contains("ec_string_create"));
    assert!(dynamic_write.contains("ec_file_write_text"));

    let input = translate(
        "input",
        "@lang en;\n#include<input.eh>\n#include<string.eh>\nfunction main() { define DynamicString s = StringCreate(); if (not input(PointerAddress(s))) { return 1; } StringFree(PointerAddress(s)); return 0; }\n",
    );
    assert!(input.contains("ec_input_line"));
    assert!(input.contains("ec_string_create"));
    assert!(input.contains("ec_memory_allocate_core"));
    assert!(!input.contains("ec_file_open"));

    let math = translate(
        "math",
        "@lang en;\n#include<math.eh>\nfunction main() { display MathSqrt(81.0); return 0; }\n",
    );
    assert!(math.contains("ec_math_sqrt_beginner"));
    assert!(math.contains("ec_math_try_sqrt"));
    assert!(!math.contains("ec_file_open"));

    let string_memory = translate(
        "string-memory",
        "@lang en;\n#include<string.eh>\n#include<memory.eh>\nfunction main() { define Pointer<integer> p = MemoryAllocate<integer>(1); if (p == null) { return 1; } MemoryFree(p); define DynamicString s = StringCreate(); StringFree(PointerAddress(s)); return 0; }\n",
    );
    assert!(string_memory.contains("ec_string_create"));
    assert!(string_memory.contains("ec_memory_allocate_core"));

    let string_collection = translate(
        "string-collection",
        "@lang en;\n#include<string.eh>\n#include<collection.eh>\nfunction main() { define DynamicArray<integer> a = ArrayCreate<integer>(0); define DynamicString s = StringCreate(); StringFree(PointerAddress(s)); ArrayFree(PointerAddress(a)); return 0; }\n",
    );
    assert!(string_collection.contains("ec_string_create"));
    assert!(string_collection.contains("ec_dynarray"));

    let string_file = translate(
        "string-file",
        "@lang en;\n#include<string.eh>\n#include<file.eh>\nfunction main() { define DynamicString s = StringCreate(); StringFree(PointerAddress(s)); define File f = FileInit(); if (FileClose(PointerAddress(f)) != FileSuccess) { return 1; } return 0; }\n",
    );
    assert!(string_file.contains("ec_string_create"));
    assert!(string_file.contains("ec_file_open"));

    let advanced = translate(
        "advanced",
        "@lang en;\n#include<file.eh>\nfunction main() { define File f = FileInit(); define long n = 0; if (FileOpen(PointerAddress(f), \"a.txt\", WriteMode) != FileSuccess) { return 1; } if (FileWrite(PointerAddress(f), \"x\", PointerAddress(n)) != FileSuccess) { return 2; } if (FileClose(PointerAddress(f)) != FileSuccess) { return 3; } return 0; }\n",
    );
    assert!(advanced.contains("ec_file_open"));
    assert!(advanced.contains("ec_file_write"));
    assert!(advanced.contains("ec_file_close"));
    assert_eq!(advanced.matches("ec_file_status ec_file_open(").count(), 1);
    assert_eq!(advanced.matches("ec_file_write_text(ec_string").count(), 1);
}
