//! cargo run --locked --offline --example publish
//! Rebuilds a portable source file and an offline reader from the very same Rust.
use santi_rs::{SCENES, TITLES, text};
use std::env;
use std::fmt::Write;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "../edition/plates.rs"]
mod plates;

fn read(path: impl AsRef<Path>) -> String {
    let path = path.as_ref();
    fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{} {e}", path.display()))
        .replace("\r\n", "\n")
}

fn module(name: &str, source: &str) -> String {
    let mut body = format!("pub mod {name} {{\n");
    for line in source.lines() {
        if !line.is_empty() {
            body.push_str("    ");
        }
        body.push_str(line);
        body.push('\n');
    }
    body.push_str("}\n\n");
    body
}

fn books() -> String {
    let inner = TITLES
        .map(|title| module(title, &read(format!("src/books/{title}.rs"))))
        .concat();
    module("books", &inner)
}

// Keep the prose next to the code, one physical line per EPUB paragraph.
// Generate raw string delimiters that cannot be closed by the imported text.
fn private_books() -> (String, String) {
    let mut source = String::from("pub mod books {\n");
    let mut index = String::from("pub static ORIGINAL: &[&str] = &[\n");
    for title in TITLES {
        writeln!(source, "pub mod {title} {{\n").unwrap();
        let file = read(format!("src/books/{title}.rs"));
        let entries = file.trim_end().split("\n\n/// ");
        let mut count = 0;
        for (page, entry) in SCENES.iter().filter(|s| s.book() == title).zip(entries) {
            let a = page.anchor();
            let text = page.original().expect("本地版需导入 EPUB");
            let mut hash = "#".to_owned();
            while text.contains(&format!("\"{hash}")) {
                hash.push('#');
            }
            if count != 0 {
                source.push_str("/// ");
            }
            assert!(entry.ends_with(page.source));
            writeln!(source, "{entry}\n").unwrap();
            writeln!(
                source,
                "// {} 原文 · part{:04}  §{}–{}   对照段 §{}",
                page.id(),
                a.part,
                a.first,
                a.last,
                a.focus
            )
            .unwrap();
            writeln!(
                source,
                "pub const 原文_{:02}: &str = r{hash}\"{text}\"{hash};\n",
                page.number
            )
            .unwrap();
            writeln!(index, "    crate::books::{title}::原文_{:02},", page.number).unwrap();
            count += 1;
        }
        assert_eq!(count, 36);
        source.push_str("}\n\n");
    }
    source.push_str("}\n\n");
    index.push_str("];\n");
    for (name, items) in [("NOTES", text::NOTES), ("EXTRAS", text::EXTRAS)] {
        writeln!(index, "pub static {name}: &[&str] = &[").unwrap();
        for text in items {
            writeln!(index, "    {text:?},").unwrap();
        }
        index.push_str("];\n");
    }
    (source, index)
}

fn standalone(private: bool) -> String {
    let out = Path::new(env!("OUT_DIR"));
    let mut doc = String::from(
        "// 三体.rs   据刘慈欣《三体》三部曲改写\n\
        // 编译后运行 list 查看目录，pair 1.24 对照阅读，compare 3.36 比较两种结局。\n",
    );
    let (book_modules, local) = if private {
        doc.push_str("// 本地对照版，每个函数后是对应原文。脚注和附录在文件末尾。\n");
        private_books()
    } else {
        (books(), "pub static ORIGINAL: &[&str] = &[];\npub static NOTES: &[&str] = &[];\npub static EXTRAS: &[&str] = &[];".into())
    };
    doc.push_str("#![forbid(unsafe_code)]\n\n");
    doc.push_str(&book_modules);
    let lib = read("src/lib.rs");
    let body = &lib[lib.find("pub const TITLES:").unwrap()..];
    doc.push_str(&body.replace(r#"include!(concat!(env!("OUT_DIR"), "/index.rs"));"#, ""));
    doc.push_str("\nfn main() -> std::process::ExitCode { cli::start() }\n\n");
    doc.push_str(&module("cli", &read("src/cli.rs")));
    doc.push_str(&module("orbit", &read("src/orbit.rs")));
    doc.push_str("// 以下是自动生成的章节索引及 EPUB 定位表。\n");
    doc.push_str(&read(out.join("index.rs")));
    let body = read("src/text.rs")
        .replace(
            r#"include!(concat!(env!("OUT_DIR"), "/anchors.rs"));"#,
            &read(out.join("anchors.rs")),
        )
        .replace(r#"include!(concat!(env!("OUT_DIR"), "/local.rs"));"#, "");
    doc.push_str(&module("text", &format!("{body}\n{local}")));
    assert!(!doc.contains("include!(concat!"));
    doc.pop();
    doc
}

fn build_wasm(tmp: &Path) -> Vec<u8> {
    let mut wasm = books() + &module("orbit", &read("src/orbit.rs"));
    wasm.push_str("fn dispatch(page: u32, _other: bool) -> String {\n    match page {\n");
    for s in SCENES {
        let arg = s
            .branch
            .map(|b| format!("{} ^ _other", b.default))
            .unwrap_or_default();
        writeln!(
            wasm,
            "        {} => books::{}::{}({arg}),",
            s.index(),
            s.book(),
            s.name
        )
        .unwrap();
    }
    wasm.push_str("        _ => String::new(),\n    }\n}\n");
    wasm.push_str(&read("edition/wasm.rs"));
    let rust = tmp.join("reader.rs");
    let bin = tmp.join("reader.wasm");
    fs::write(&rust, wasm).unwrap();
    let mut cmd = Command::new("rustc");
    if let Some(root) = env::var_os("SANTI_WASM_SYSROOT") {
        cmd.arg("--sysroot").arg(root);
    }
    if let Some(linker) = env::var_os("SANTI_WASM_LINKER") {
        cmd.arg(format!("-Clinker={}", linker.to_string_lossy()));
    }
    let status = cmd
        .env("TMP", tmp)
        .env("TEMP", tmp)
        .env("TMPDIR", tmp)
        .args([
            "--target=wasm32-unknown-unknown",
            "--edition=2024",
            "--crate-type=cdylib",
            "-Copt-level=s",
            "-Clto=fat",
            "-Ccodegen-units=1",
            "-Cstrip=symbols",
            "-Cpanic=abort",
            "-Dwarnings",
        ])
        // Rust embeds the source name in a few diagnostics, even after
        // stripping symbols. Never put the builder's absolute path in a book.
        .arg(rust.strip_prefix(env::current_dir().unwrap()).unwrap())
        .arg("-o")
        .arg(&bin)
        .status()
        .unwrap();
    assert!(
        status.success(),
        "编译读本须先安装 wasm32-unknown-unknown 标准库，见 README。"
    );
    fs::read(bin).unwrap()
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut word = 0_u32;
        for (n, b) in chunk.iter().enumerate() {
            word |= u32::from(*b) << (16 - n * 8);
        }
        for i in 0..4 {
            let index = (word >> (18 - i * 6)) as usize & 63;
            output.push(if i <= chunk.len() {
                ALPHABET[index] as char
            } else {
                '='
            });
        }
    }
    output
}

// Embed text as inert JSON. Escaping '<' also prevents an imported </script>
// from becoming a closing tag, and no document markup is inserted into the DOM.
fn quote(input: &str) -> String {
    let mut q = String::with_capacity(input.len() + 2);
    q.push('"');
    for c in input.chars() {
        match c {
            '"' => q.push_str("\\\""),
            '\\' => q.push_str("\\\\"),
            '\n' => q.push_str("\\n"),
            '\r' => q.push_str("\\r"),
            '\t' => q.push_str("\\t"),
            '<' | '\u{2028}' | '\u{2029}' | '\0'..='\x1f' => {
                write!(q, "\\u{:04x}", c as u32).unwrap()
            }
            c => q.push(c),
        }
    }
    q.push('"');
    q
}

fn data(private: bool) -> String {
    let mut json = String::from("{\"pages\":[");
    for s in SCENES {
        let a = s.anchor();
        if s.index() > 0 {
            json.push(',');
        }
        write!(
            json,
            "{{\"id\":\"{}\",\"vol\":{},\"num\":{},\"part\":{},\"first\":{},\"focus\":{}",
            s.id(),
            s.volume,
            s.number,
            a.part,
            a.first,
            a.focus
        )
        .unwrap();
        for (field, value) in [
            ("book", s.book()),
            ("title", s.title),
            ("name", s.name),
            ("group", s.section()),
            ("intro", s.intro),
            ("note", s.note),
            ("code", s.source),
            ("out", &s.read(false)),
        ] {
            write!(json, ",\"{field}\":{}", quote(value)).unwrap();
        }
        if let Some(b) = s.branch {
            write!(
                json,
                ",\"base\":{},\"arg\":{},\"choices\":[{},{}],\"alt\":{}",
                b.default,
                quote(b.parameter),
                quote(b.normal),
                quote(b.other),
                quote(&s.read(true))
            )
            .unwrap();
        }
        if private {
            write!(json, ",\"text\":{}", quote(s.original().unwrap())).unwrap();
        }
        json.push('}');
    }
    json.push(']');
    for (key, items) in [("notes", text::NOTES), ("extras", text::EXTRAS)] {
        write!(json, ",\"{key}\":[").unwrap();
        if private {
            json.push_str(&items.iter().map(|v| quote(v)).collect::<Vec<_>>().join(","));
        }
        json.push(']');
    }
    json.push('}');
    json
}

fn publish(private: bool, wasm64: &str, tmp: &Path) {
    let stem = if private { "三体" } else { "santi" };
    let dest = PathBuf::from("dist");
    let json = data(private);
    let html = read("edition/reader.html")
        .replace("/* STYLE */", &read("edition/reader.css"))
        .replace("/* READER */", &read("edition/reader.js"))
        .replace("<!-- PLATES -->", &plates::illustrations())
        .replace("@@WASM@@", wasm64)
        .replace("@@BOOK@@", &json);
    let file = dest.join(format!("{stem}.rs"));
    fs::write(&file, standalone(private)).unwrap();
    fs::write(dest.join(format!("{stem}.html")), &html).unwrap();
    if !private {
        fs::write(tmp.join("checks.json"), json).unwrap();
    }
    println!(
        "{}  ·  {} 字节 HTML  ·  {} 字节 Rust",
        stem,
        html.len(),
        fs::metadata(file).unwrap().len()
    );
}

fn main() {
    env::set_current_dir(env!("CARGO_MANIFEST_DIR")).unwrap();
    let tmp = env::current_dir().unwrap().join("target/publication");
    fs::create_dir_all(&tmp).unwrap();
    fs::create_dir_all("dist").unwrap();
    let bytes = build_wasm(&tmp);
    println!("WebAssembly  ·  {} 字节", bytes.len());
    let wasm64 = base64(&bytes);
    publish(false, &wasm64, &tmp);
    if !text::ORIGINAL.is_empty() {
        publish(true, &wasm64, &tmp);
    }
}
