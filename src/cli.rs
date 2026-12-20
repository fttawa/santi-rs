//! The terminal program is also embedded in the standalone Rust edition.
use crate::{SCENES, Scene, locate, text, volume_number};
use std::fmt::Write as _;
use std::io::{self, IsTerminal, Write as _};
use std::process::ExitCode;

const HELP: &str = "\
三体.rs    用 Rust 重读刘慈欣的《三体》三部曲

  santi 1.24                 运行「红岸之六」
  santi 黑暗森林 34          也可用卷名和节号
  santi pair 3.11            对照代码、输出和选段
  santi compare 3.36         对照两种选择的结果
  santi code 1.24 --alt      导出另一个选择的独立 Rust 程序
  santi list [卷]            目录，◇ 表示有另一种选择
  santi all [卷]             通读改写
  santi find 叶文洁          检索书名、节名、改写和原文
  santi find rust:drop       仅检索 Rust 源码
  santi find text:星星       仅检索原文
  santi text 1.24            阅读本节原文
  santi text 2.34 1780       阅读指定的 EPUB 段落
  santi notes 2              阅读第二卷脚注
  santi extras               获奖感言、后记和纪年表
  santi orbit [0|1|50]       三体轨道实验，单位为千分之一，输出 JSON

用 --alt 切换本节的选择。各节独立，推演不会改写下一节。
卷一沿用原章号，卷二、卷三以本读本的节号为准。
";
const NO_TEXT: &str =
    "此版本未内嵌 EPUB 原文。请用本地对照版，或按 README 导入自己的 EPUB 后编译。";

fn help() -> String {
    let mut message = HELP.to_owned();
    if text::ORIGINAL.is_empty() {
        message.push_str(NO_TEXT);
        message.push('\n');
    }
    message
}

fn selection(q: &str) -> Result<&'static Scene, String> {
    locate(q).ok_or_else(|| format!("找不到「{q}」。请用卷号和节号，如 1.24，或用 find 搜索。"))
}

fn volume(q: &str) -> Result<usize, String> {
    volume_number(q).ok_or_else(|| format!("找不到卷「{q}」。可用 1、2、3 或卷名。"))
}

fn render_run(page: &Scene, alt: bool) -> String {
    let mut result = String::new();
    if let Some(b) = page.branch {
        let (label, choice) = if alt {
            ("推演", b.other)
        } else {
            ("原线", b.normal)
        };
        writeln!(result, "〔{label}〕{choice}").unwrap();
    }
    writeln!(result, "{}", page.read(alt)).unwrap();
    result
}

fn search(q: &str) -> Result<String, String> {
    if matches!(q, "" | "text:" | "rust:") {
        return Err("请给出关键词，如 find rust:Option。".into());
    }
    if q.starts_with("text:") && text::ORIGINAL.is_empty() {
        return Err(NO_TEXT.into());
    }
    let mut result = String::new();
    let mut matches = 0;
    for s in SCENES.iter().filter(|s| s.matches(q)) {
        matches += 1;
        writeln!(result, "{}", s.heading()).unwrap();
        if let Some(needle) = q.strip_prefix("rust:") {
            for (i, line) in s
                .source
                .lines()
                .enumerate()
                .filter(|(_, line)| line.contains(needle))
            {
                writeln!(result, "    {:>2}  {}", i + 1, line.trim()).unwrap();
            }
        } else if let Some(t) = s.original() {
            let needle = q.strip_prefix("text:").unwrap_or(q);
            if let Some((i, line)) = t
                .lines()
                .enumerate()
                .find(|(_, line)| text::contains(s.volume, line, needle))
            {
                let pos = line.find(needle).or_else(|| line.find("青铜")).unwrap_or(0);
                let skip = line[..pos].chars().count().saturating_sub(14);
                let snippet: String = line.chars().skip(skip).take(54).collect();
                writeln!(result, "    §{}  {snippet}", s.anchor().first + i).unwrap();
            }
        }
    }
    writeln!(result, "共 {matches} 节。").unwrap();
    Ok(result)
}

fn show_original(q: &str) -> Result<String, String> {
    if text::ORIGINAL.is_empty() {
        return Err(NO_TEXT.into());
    }
    let (page, number) = if let Some(page) = locate(q) {
        (page, None)
    } else if let Some((id, n)) = q.rsplit_once(' ') {
        (
            selection(id)?,
            Some(n.parse().map_err(|_| "段落号应为正整数。")?),
        )
    } else {
        return Err("请选择原文位置，如 text 1.24 或 text 2.34 1780。".into());
    };
    let a = page.anchor();
    let mut output = format!("{}  ·  EPUB part{:04}\n\n", page.heading(), a.part);
    if let Some(n) = number {
        let para = page
            .paragraph(n)
            .ok_or_else(|| format!("本节段落范围为 {} 到 {}。", a.first, a.last))?;
        writeln!(output, "§{n}  {para}").unwrap();
    } else {
        for (i, line) in page.original().unwrap().lines().enumerate() {
            writeln!(output, "§{}  {line}", a.first + i).unwrap();
        }
    }
    Ok(output)
}

/// Process a command without accessing the filesystem or terminal.
pub fn execute(args: &[&str]) -> Result<String, String> {
    let alt = args.contains(&"--alt");
    let args: Vec<_> = args.iter().copied().filter(|&s| s != "--alt").collect();
    let (cmd, rest) = args.split_first().ok_or("缺少节号。")?;
    let q = rest.join(" ");
    if alt
        && matches!(
            *cmd,
            "list" | "all" | "find" | "text" | "notes" | "extras" | "compare" | "orbit"
        )
    {
        return Err("--alt 用于运行或导出单节，如 code 1.24 --alt。".into());
    }
    match *cmd {
        "help" | "-h" | "--help" | "?" => Ok(help()),
        "orbit" => {
            let offset = if q.is_empty() {
                0
            } else {
                q.parse().map_err(|_| "偏移量可取 0、1、50。")?
            };
            let data = crate::orbit::trace(offset).ok_or("偏移量可取 0、1、50。")?;
            Ok(format!("{}\n", data.json()))
        }
        "list" | "all" => {
            let selected = if rest.is_empty() {
                None
            } else {
                Some(volume(&q)?)
            };
            let mut result = String::new();
            for page in SCENES
                .iter()
                .filter(|s| selected.is_none_or(|v| v == s.volume))
            {
                if *cmd == "list" {
                    let symbol = if page.branch.is_some() { "◇" } else { " " };
                    writeln!(result, "{symbol}  {}  ·  {}()", page.heading(), page.name)
                        .unwrap();
                } else {
                    writeln!(result, "{}\n{}\n", page.heading(), page.read(false)).unwrap();
                }
            }
            Ok(result)
        }
        "find" => search(&q),
        "text" => show_original(&q),
        "notes" => text::NOTES
            .get(volume(&q)? - 1)
            .map(|t| format!("{t}\n"))
            .ok_or_else(|| NO_TEXT.into()),
        "extras" if q.is_empty() => {
            if text::EXTRAS.is_empty() {
                return Err(NO_TEXT.into());
            }
            Ok(format!("{}\n", text::EXTRAS.join("\n\n")))
        }
        _ => {
            let page = match *cmd {
                "run" | "code" | "pair" | "compare" => selection(&q)?,
                _ => selection(&args.join(" "))?,
            };
            if (alt || *cmd == "compare") && page.branch.is_none() {
                return Err(format!(
                    "{} 只有一种运行结果。目录中的 ◇ 表示可以推演。",
                    page.id()
                ));
            }
            if *cmd == "code" {
                return Ok(page.program(alt));
            }
            let mut result = format!("{}\n\n", page.heading());
            if *cmd == "pair" {
                writeln!(result, "{}\n\n{}", page.intro, page.program(alt)).unwrap();
            }
            result.push_str(&render_run(page, alt));
            if *cmd == "compare" {
                result.push('\n');
                result.push_str(&render_run(page, true));
            }
            if *cmd == "pair" {
                writeln!(result, "\n{}", page.note).unwrap();
                if let Some(line) = page.passage() {
                    let a = page.anchor();
                    writeln!(
                        result,
                        "\n〔原文 · part{:04} §{}〕\n{line}",
                        a.part, a.focus
                    )
                    .unwrap();
                }
            }
            Ok(result)
        }
    }
}

fn repl() -> io::Result<()> {
    println!("三体.rs   一百零八节可运行的小说\n");
    println!("输入 1.24 读红岸回信，compare 3.36 比较结局，list 查看目录。");
    println!("直接回车翻到下一节，? 查看帮助，q 退出。\n");
    let mut next = 0;
    loop {
        print!("{} › ", SCENES[next].id());
        io::stdout().flush()?;
        let mut line = String::new();
        if io::stdin().read_line(&mut line)? == 0 {
            return Ok(());
        }
        let input = line.trim();
        if matches!(input, "q" | "quit" | "exit" | "退出") {
            break;
        }
        let default = SCENES[next].id();
        let words = if input.is_empty() { &default } else { input };
        let args: Vec<_> = words.split_whitespace().collect();
        match execute(&args) {
            Ok(msg) => {
                println!("\n{msg}");
                let mut rest: Vec<_> = args.into_iter().filter(|&v| v != "--alt").collect();
                if matches!(
                    rest.first(),
                    Some(&("run" | "pair" | "code" | "compare" | "text"))
                ) {
                    rest.remove(0);
                }
                if let Some(page) = locate(&rest.join(" ")) {
                    next = (page.index() + 1) % SCENES.len();
                }
            }
            Err(e) => eprintln!("{e}"),
        }
    }
    Ok(())
}

pub fn start() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = if args.is_empty() && io::stdin().is_terminal() && io::stdout().is_terminal() {
        repl()
    } else {
        let args: Vec<_> = args.iter().map(String::as_str).collect();
        let out = if args.is_empty() {
            Ok(help())
        } else {
            execute(&args)
        };
        match out {
            Ok(msg) => io::stdout().lock().write_all(msg.as_bytes()),
            Err(e) => {
                eprintln!("{e}");
                return ExitCode::from(2);
            }
        }
    };
    if let Err(e) = result
        && e.kind() != io::ErrorKind::BrokenPipe
    {
        eprintln!("{e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
