//! Paragraph concordance. Paragraph numbers start at 1 inside each EPUB part.
use crate::Scene;

#[derive(Debug, Clone, Copy)]
pub struct Anchor {
    pub part: usize,
    pub first: usize,
    pub last: usize,
    pub focus: usize,
}

include!(concat!(env!("OUT_DIR"), "/anchors.rs"));
include!(concat!(env!("OUT_DIR"), "/local.rs"));

impl Scene {
    pub fn index(&self) -> usize {
        (self.volume - 1) * 36 + self.number - 1
    }

    pub fn anchor(&self) -> Anchor {
        ANCHORS[self.index()]
    }

    pub fn original(&self) -> Option<&'static str> {
        ORIGINAL.get(self.index()).copied()
    }

    pub fn paragraph(&self, n: usize) -> Option<&'static str> {
        self.original()?
            .lines()
            .nth(n.checked_sub(self.anchor().first)?)
    }

    pub fn passage(&self) -> Option<&'static str> {
        self.paragraph(self.anchor().focus)
    }

    pub fn section(&self) -> &'static str {
        match self.anchor().part {
            4..=39 => "地球往事",
            44 => "序章",
            45 => "上部 · 面壁者",
            46 => "中部 · 咒语",
            47 => "下部 · 黑暗森林",
            52 => "第一部 · 魔法师与阶梯",
            53 => "第二部 · 威慑纪元",
            54 => "第三部 · 广播纪元",
            55 => "第四部 · 掩体世界",
            56 => "第五部 · 二维太阳系",
            57 => "第六部 · 我们的星星",
            _ => unreachable!(),
        }
    }
}

/// Only the last two volumes use these words as alternate names of a ship.
pub fn contains(volume: usize, text: &str, query: &str) -> bool {
    text.contains(query)
        || (volume == 3
            && query.contains("青铜时代")
            && text.contains(&query.replace("青铜时代", "青铜世纪")))
        || (volume == 2
            && query.contains("青铜世纪")
            && text.contains(&query.replace("青铜世纪", "青铜时代")))
}

pub fn footnote(volume: usize, number: usize) -> Option<&'static str> {
    if number == 0 {
        return None;
    }
    NOTES.get(volume.checked_sub(1)?)?.lines().nth(number)
}
