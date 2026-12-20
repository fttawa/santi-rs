"""Extract plain UTF-8 paragraphs from the supplied three-volume edition.

This optional, one-time import is independent of Cargo. No HTML, CSS, links,
scripts, file names from inside the archive or network resources are executed.
"""
import argparse
from pathlib import Path
import re
from xml.etree import ElementTree
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parents[1]
BOOKS = [range(4, 40), range(44, 48), range(52, 58)]
ENDNOTES = [41, 48, 60]
EXTRAS = [2, 40, 51]


def paragraphs(archive, number):
    member = archive.getinfo(f"OEBPS/Text/part{number:04}.xhtml")
    if member.file_size > 2_000_000:
        raise ValueError("章节大小不符合此版 EPUB")
    raw = archive.read(member).decode("utf-8").replace("&nbsp;", "&#160;")
    body = ElementTree.fromstring(raw).find("{*}body")
    if body is None:
        raise ValueError("章节缺少 body")
    lines = []
    for node in body.iter():
        if node.tag.split("}")[-1] in {"h2", "p"}:
            line = "".join(node.itertext()).strip()
            if line:
                lines.append(re.sub(r"\s*[\r\n]+\s*", " ", line))
    return lines


def read_edition(path):
    with ZipFile(path) as archive:
        numbers = [i for group in BOOKS for i in group] + EXTRAS + ENDNOTES
        data = {i: paragraphs(archive, i) for i in numbers}
    if not (data[4][0].endswith("科学边界") and "面壁者" in data[45][0]
            and "我们的星星" in data[57][0]):
        raise ValueError("目录与《三体全集（共3册）》的分卷方式不符")
    for group, note, count in zip(BOOKS, ENDNOTES, [13, 43, 19]):
        markers = [int(m) for i in group for line in data[i]
                   for m in re.findall(r"\[([0-9]+)\]", line)]
        if markers != list(range(1, count + 1)) or len(data[note]) != count + 1:
            raise ValueError(f"part{note:04} 脚注编号与此版不一致：{markers}")
    return data


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("epub", type=Path)
    args = parser.parse_args()
    texts = read_edition(args.epub)
    folder = ROOT / "local"
    folder.mkdir(exist_ok=True)
    for number, lines in texts.items():
        (folder / f"{number:02}.txt").write_text(
            "\n".join(lines) + "\n", encoding="utf-8", newline="\n"
        )
    for i, parts in enumerate(BOOKS, 1):
        lines = [line for part in parts for line in texts[part]]
        print(f"卷 {i}  {len(lines):,} 段  {sum(map(len, lines)):,} 字符")
