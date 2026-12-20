use santi_rs::{SCENES, books, cli::execute, locate, scene, text};
use std::collections::BTreeSet;

#[test]
fn all_scenes_are_pure_and_uniquely_addressable() {
    assert_eq!(SCENES.len(), 108);
    assert_eq!(SCENES.iter().filter(|s| s.branch.is_some()).count(), 43);
    let mut names = BTreeSet::new();
    for (i, page) in SCENES.iter().enumerate() {
        assert_eq!(page.index(), i);
        assert_eq!(locate(&page.id()).unwrap().index(), i);
        assert_eq!(locate(page.name).unwrap().index(), i);
        assert_eq!(locate(page.title).unwrap().index(), i);
        assert!(names.insert(page.name));
        let first = page.read(false);
        assert!(!first.is_empty());
        let other = page.read(true);
        assert_eq!(page.read(false), first, "{}", page.id());
        assert_eq!(first != other, page.branch.is_some(), "{}", page.id());
        for alternate in [false, true] {
            let program = page.program(alternate);
            assert!(program.starts_with(&format!("pub fn {}(", page.name)));
            assert!(program.contains(&page.call(alternate)));
            assert_eq!(program.matches("fn main()").count(), 1);
        }
    }
}

#[test]
fn story_uses_specific_mechanisms() {
    use books::{三体, 死神永生, 黑暗森林};
    assert!(三体::夜空显影().contains("1108:21:35"));
    assert!(三体::举旗().contains("■■□□　7 加 5 得 12"));
    assert!(三体::红岸回信(true).contains("地球"));
    assert!(!三体::红岸回信(false).contains("地球"));
    assert!(黑暗森林::最后的心跳(false).contains("坐标已发出"));
    assert!(黑暗森林::最后的心跳(true).contains("沉默"));
    assert!(死神永生::两舰公决(false).contains("所需 944"));
    assert!(死神永生::两舰公决(true).contains("波纹"));
    assert!(死神永生::地层的邮戳().contains("18906416"));
    let 冥王星 = 死神永生::入画();
    assert!(冥王星.find("影像消失").unwrap() < 冥王星.find("声音多留").unwrap());
    assert!(死神永生::归还(true).contains("尚余 5 公斤"));
    assert!(死神永生::归还(false).contains("归还 5 公斤"));
}

#[test]
fn addresses_and_cli() {
    for input in [
        "1.24",
        "1:24",
        "三体 24",
        "《三体》 第24章",
        "三体24",
        "红岸之六",
        "红岸回信",
    ] {
        assert_eq!(locate(input).unwrap().id(), "1.24");
    }
    for input in [
        "0.01",
        "2.37",
        "3.0",
        "4.03",
        "1.2.7",
        "1.24垃圾",
        "",
        "1.-5",
    ] {
        assert!(locate(input).is_none());
    }
    assert!(scene(usize::MAX, usize::MAX).is_none());
    assert_eq!(execute(&["list"]).unwrap().lines().count(), 108);
    assert_eq!(execute(&["list", "黑暗森林"]).unwrap().lines().count(), 36);
    assert!(execute(&["compare", "3.36"]).unwrap().contains("漂流瓶"));
    assert!(
        execute(&["--alt", "code", "三体", "24"])
            .unwrap()
            .contains("红岸回信(false)")
    );
    assert!(execute(&["find", "rust:drop("]).unwrap().contains("2.34"));
    assert!(execute(&["find", "rust:drop("]).unwrap().contains("3.11"));
    assert!(execute(&["3.36", "--alt"]).unwrap().contains("归还 5"));
    for bad in [
        &["--alt", "1.08"],
        &["compare", "1.08"],
        &["find", "rust:"],
        &["run", "1.99"],
    ] {
        assert!(execute(bad).is_err());
    }
}

#[test]
fn mapping_is_contiguous_and_contains_every_epub_paragraph() {
    let mut total = 0;
    for (i, page) in SCENES.iter().enumerate() {
        let a = page.anchor();
        let prev = i.checked_sub(1).map(|j| SCENES[j].anchor());
        let next = prev.filter(|p| p.part == a.part).map_or(1, |p| p.last + 1);
        assert_eq!(a.first, next);
        assert!((a.first..=a.last).contains(&a.focus));
        total += a.last + 1 - a.first;
        if let Some(t) = page.original() {
            assert_eq!(t.lines().count(), a.last - a.first + 1);
            assert!(page.paragraph(a.first - 1).is_none());
            assert!(page.paragraph(a.last + 1).is_none());
            assert!(!page.passage().unwrap().is_empty());
        }
    }
    assert_eq!(total, 11889);
}

#[test]
fn local_edition_or_source_only_is_consistent() {
    if text::ORIGINAL.is_empty() {
        assert!(text::EXTRAS.is_empty() && text::NOTES.is_empty());
        assert!(execute(&["text", "1.24"]).is_err());
        assert!(execute(&["find", "text:示例"]).is_err());
        return;
    }
    assert_eq!(text::ORIGINAL.len(), 108);
    assert_eq!(text::EXTRAS.len(), 3);
    for (v, (paragraphs, count)) in [(2590, 13), (4739, 43), (4560, 19)].into_iter().enumerate()
    {
        let lines: Vec<_> = text::ORIGINAL[v * 36..(v + 1) * 36]
            .iter()
            .flat_map(|s| s.lines())
            .collect();
        assert_eq!(lines.len(), paragraphs);
        let original = lines.join("\n");
        for n in 1..=count {
            assert_eq!(original.matches(&format!("[{n}]")).count(), 1);
            assert!(
                text::footnote(v + 1, n)
                    .unwrap()
                    .starts_with(&format!("{n}."))
            );
        }
        assert!(text::footnote(v + 1, count + 1).is_none());
    }
    assert!(execute(&["text", "1.24", "33"]).unwrap().contains("发射键"));
    assert!(execute(&["text", "2.34", "16"]).is_err());
    for q in ["text:青铜世纪", "text:青铜时代"] {
        let found = execute(&["find", q]).unwrap();
        assert!(found.contains("2.28") && found.contains("3.07"));
        assert_eq!(found.contains("1.04"), q == "text:青铜时代");
    }
}
