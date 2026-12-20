//! 《三体》三部曲的可执行文学改写。每一节都可以单独拷走并编译。
//!
//! ```
//! use santi_rs::{books::三体, scene};
//! let page = scene(1, 1).unwrap();
//! assert_eq!(page.read(false), 三体::名单的末尾(false));
//! assert_ne!(page.read(false), page.read(true));
//! ```
#![forbid(unsafe_code)]

pub mod cli;
pub mod orbit;
pub mod text;

pub mod books {
    #[path = "三体.rs"]
    pub mod 三体;
    #[path = "死神永生.rs"]
    pub mod 死神永生;
    #[path = "黑暗森林.rs"]
    pub mod 黑暗森林;
}

pub const TITLES: [&str; 3] = ["三体", "黑暗森林", "死神永生"];

/// A branch changes one local premise. No previous run mutates a later chapter.
#[derive(Clone, Copy, Debug)]
pub struct Branch {
    pub parameter: &'static str,
    pub default: bool,
    pub normal: &'static str,
    pub other: &'static str,
}

#[derive(Debug)]
pub struct Scene {
    pub volume: usize,
    pub number: usize,
    pub title: &'static str,
    pub name: &'static str,
    pub intro: &'static str,
    pub note: &'static str,
    pub source: &'static str,
    pub branch: Option<Branch>,
    run: fn(bool) -> String,
}

include!(concat!(env!("OUT_DIR"), "/index.rs"));

impl Scene {
    pub fn id(&self) -> String {
        format!("{}.{:02}", self.volume, self.number)
    }

    pub fn book(&self) -> &'static str {
        TITLES[self.volume - 1]
    }

    pub fn heading(&self) -> String {
        format!("{}  《{}》  {}", self.id(), self.book(), self.title)
    }

    pub fn read(&self, alternate: bool) -> String {
        (self.run)(self.branch.is_some_and(|b| b.default ^ alternate))
    }

    pub fn call(&self, alternate: bool) -> String {
        let arg = self.branch.map(|b| (b.default ^ alternate).to_string());
        format!("{}({})", self.name, arg.as_deref().unwrap_or(""))
    }

    pub fn program(&self, alternate: bool) -> String {
        format!(
            "{}\n\nfn main() {{\n    println!(\"{{}}\", {});\n}}\n",
            self.source,
            self.call(alternate)
        )
    }

    /// `rust:` restricts a search to literal Rust source, including the signature.
    pub fn matches(&self, query: &str) -> bool {
        if let Some(needle) = query.strip_prefix("rust:") {
            return !needle.is_empty() && self.source.contains(needle);
        }
        if let Some(needle) = query.strip_prefix("text:") {
            return !needle.is_empty()
                && self
                    .original()
                    .is_some_and(|s| text::contains(self.volume, s, needle));
        }
        if query.is_empty() {
            return false;
        }
        [self.book(), self.title, self.name, self.intro, self.note]
            .iter()
            .any(|s| text::contains(self.volume, s, query))
            || self.id() == query
            || text::contains(self.volume, &self.read(false), query)
            || self.branch.is_some_and(|b| {
                b.normal.contains(query)
                    || b.other.contains(query)
                    || text::contains(self.volume, &self.read(true), query)
            })
            || self
                .original()
                .is_some_and(|s| text::contains(self.volume, s, query))
    }
}

pub fn scene(volume: usize, number: usize) -> Option<&'static Scene> {
    SCENES
        .iter()
        .find(|s| s.volume == volume && s.number == number)
}

pub fn volume_number(input: &str) -> Option<usize> {
    match input.trim().trim_matches(['《', '》']) {
        "1" | "一" | "三体" | "三體" | "地球往事" => Some(1),
        "2" | "二" | "黑暗森林" => Some(2),
        "3" | "三" | "死神永生" => Some(3),
        _ => None,
    }
}

/// Accept a volume and number, an exact title or a function name.
pub fn locate(query: &str) -> Option<&'static Scene> {
    let query = query.trim();
    if let Some((volume, number)) = query.split_once(['.', ' ', ':', '：', '/', '·']) {
        let number = number
            .trim()
            .trim_start_matches('第')
            .trim_end_matches(['章', '节']);
        if let (Some(v), Ok(n)) = (volume_number(volume), number.parse()) {
            return scene(v, n);
        }
    }
    for (i, title) in TITLES.iter().enumerate() {
        if let Some(num) = query.strip_prefix(title) {
            let num = num
                .trim()
                .trim_start_matches('第')
                .trim_end_matches(['节', '章']);
            if let Ok(n) = num.parse() {
                return scene(i + 1, n);
            }
        }
    }
    SCENES.iter().find(|s| query == s.title || query == s.name)
}
