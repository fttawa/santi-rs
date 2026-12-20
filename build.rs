//! Each public function is also a page. Keep its title, context, reading note and
//! optional branch labels together in the Rustdoc, with no second table of prose.
use std::collections::HashSet;
use std::fmt::Write;
use std::{env, fs, path::Path};

fn main() {
    let out = env::var_os("OUT_DIR").unwrap();
    let out = Path::new(&out);
    let mut index = String::from("pub static SCENES: &[Scene] = &[\n");
    let mut titles = Vec::new();
    for (volume, book) in ["三体", "黑暗森林", "死神永生"].into_iter().enumerate() {
        let path = format!("src/books/{book}.rs");
        println!("cargo:rerun-if-changed={path}");
        let text = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        let mut names = HashSet::new();
        let starts: Vec<_> = text
            .match_indices("/// ")
            .filter(|(n, _)| *n == 0 || text[..*n].ends_with("\n\n"))
            .map(|(n, _)| n)
            .chain([text.len()])
            .collect();
        assert_eq!(starts[0], 0, "{path} 首行应为节号和标题");
        for (offset, range) in starts.windows(2).enumerate() {
            let block = text[range[0]..range[1]].trim_end();
            let (docs, _) = block.split_once("\npub fn ").expect("缺少 pub fn");
            let code = &block[docs.len() + 1..];
            let docs: Vec<_> = docs
                .lines()
                .map(|s| s.strip_prefix("/// ").expect("每节请用连续的文档注释"))
                .collect();
            let (num, title) = docs[0].split_once(' ').expect("节号后加标题");
            titles.push(title.to_owned());
            assert_eq!(num, format!("{:02}", offset + 1), "{book}·{title} 编号有误");
            assert!((3..=4).contains(&docs.len()), "{book}·{title} 注释行数不对");
            let (name, args) = code
                .lines()
                .next()
                .unwrap()
                .strip_prefix("pub fn ")
                .and_then(|s| s.strip_suffix(") -> String {"))
                .and_then(|s| s.split_once('('))
                .expect("函数应为 pub fn 名称(可选参数: bool) -> String");
            assert!(names.insert(name), "{name} 重复");
            assert!(code.ends_with("\n}"), "{name} 结尾有误");
            assert_eq!(code.matches("\npub fn ").count(), 0, "{name} 后缺少空行");
            let (branch, run) = match docs.get(3) {
                None => {
                    assert!(args.is_empty(), "{name} 缺少分支说明");
                    ("None".into(), format!("|_| books::{book}::{name}()"))
                }
                Some(line) => {
                    let parameter = args.strip_suffix(": bool").expect("分支参数应为 bool");
                    let parts: Vec<_> = line.split(" | ").collect();
                    let &[value, normal, other] = parts.as_slice() else {
                        panic!("{name} 的分支说明格式应为 默认布尔值 | 书中选择 | 另一种选择");
                    };
                    let default = value.parse::<bool>().unwrap();
                    let meta = format!(
                        "Some(Branch {{ parameter: {parameter:?}, default: {default}, \
                         normal: {normal:?}, other: {other:?} }})"
                    );
                    (meta, format!("books::{book}::{name}"))
                }
            };
            writeln!(
                index,
                "Scene {{ volume: {}, number: {}, title: {title:?}, name: {name:?}, \
                 intro: {:?}, note: {:?}, branch: {branch}, source: {code:?}, run: {run} }},",
                volume + 1,
                offset + 1,
                docs[1],
                docs[2]
            )
            .unwrap();
        }
        assert_eq!(names.len(), 36, "《{book}》应有 36 节");
    }
    index.push_str("];\n");
    fs::write(out.join("index.rs"), index).unwrap();
    map_edition(out, &titles);
}

fn read_part(part: usize) -> String {
    let name = format!("local/{part:02}.txt");
    fs::read_to_string(&name)
        .unwrap_or_else(|_| panic!("无法读取 {name}，请重新导入 EPUB"))
        .replace("\r\n", "\n")
}

// The edition is optional. Including a text in a private build never copies
// any part of it into the tracked Rust modules or the public release.
fn map_edition(out: &Path, titles: &[String]) {
    println!("cargo:rerun-if-changed=edition/anchors.tsv");
    println!("cargo:rerun-if-env-changed=SANTI_CODE_ONLY");
    println!("cargo:rerun-if-changed=local");
    let local = Path::new("local/04.txt").is_file() && env::var_os("SANTI_CODE_ONLY").is_none();
    let mut table = String::from("pub static ANCHORS: &[Anchor] = &[\n");
    let mut prose = String::from("pub static ORIGINAL: &[&str] = &[\n");
    let anchors: Vec<_> = include_str!("edition/anchors.tsv")
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
        .enumerate()
        .map(|(i, s)| {
            let mut row = s.split_ascii_whitespace();
            assert_eq!(
                row.next().unwrap(),
                format!("{}.{:02}", i / 36 + 1, i % 36 + 1)
            );
            let nums: Vec<usize> = row.map(|n| n.parse().unwrap()).collect();
            let [part, first, focus, length] = nums[..] else {
                panic!("无效的定位行 {s}");
            };
            (part, first, focus, length)
        })
        .collect();
    assert_eq!(anchors.len(), titles.len());
    let mut expected_parts = (4..=39).chain(44..=47).chain(52..=57);
    let mut source = String::new();
    let mut previous = 0;
    let mut total = 0;
    for (i, &(part, first, focus, length)) in anchors.iter().enumerate() {
        if previous != part {
            assert_eq!(Some(part), expected_parts.next());
            assert_eq!(first, 1);
            previous = part;
            if local {
                source = read_part(part);
                if i < 36 {
                    let title = source.lines().next().unwrap().replace([' ', '　'], "");
                    assert!(title.ends_with(&titles[i]), "卷一章名有误 {title}");
                }
            }
        }
        let last = match anchors.get(i + 1) {
            Some(&(next, start, _, _)) if next == part => start - 1,
            _ => length,
        };
        assert!(
            first <= focus && focus <= last && last <= length,
            "原文定位有误 {part}:{focus}"
        );
        total += last + 1 - first;
        writeln!(
            table,
            "Anchor {{ part: {part}, first: {first}, last: {last}, focus: {focus} }},"
        )
        .unwrap();
        if local {
            let lines: Vec<_> = source.lines().collect();
            assert_eq!(lines.len(), length, "EPUB 段落数不符 part{part:04}");
            let text = lines[first - 1..last].join("\n");
            writeln!(
                prose,
                "// {}.{:02}  {}\n{text:?},",
                i / 36 + 1,
                i % 36 + 1,
                titles[i]
            )
            .unwrap();
        }
    }
    assert!(expected_parts.next().is_none());
    assert_eq!(total, 11889);
    table.push_str("];\n");
    prose.push_str("];\n");
    for (label, parts) in [("NOTES", [41, 48, 60]), ("EXTRAS", [2, 40, 51])] {
        writeln!(prose, "pub static {label}: &[&str] = &[").unwrap();
        if local {
            for n in parts {
                writeln!(prose, "{:?},", read_part(n).trim_end()).unwrap();
            }
        }
        prose.push_str("];\n");
    }
    fs::write(out.join("anchors.rs"), table).unwrap();
    fs::write(out.join("local.rs"), prose).unwrap();
}
