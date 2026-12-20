# 三体.rs

把刘慈欣的《三体》三部曲写成 **108 个可以单独编译的中文 Rust 函数**。其中 43 个函数允许你换一个决定，看看这一刻会怎样。

[下载项目 ZIP](https://github.com/fttawa/santi-rs/archive/refs/heads/main.zip) · [离线读本](dist/santi.html) · [单文件 Rust](dist/santi.rs) · [三卷源码](src/books)

在[《死神永生》第 10 节](src/books/死神永生.rs#L155-L168)里，执剑人的交接只需要一行赋值。

```rust
let 程心 = 罗辑;
```

下一行再写 `let 第三个人 = 罗辑;`，编译器就会拒绝。那柄剑没有实现 `Copy`。前一个人一旦放手，就失去了再交一次的资格。

## 直接打开读本

解压 ZIP，用浏览器打开 [dist/santi.html](dist/santi.html)。也可以在 GitHub 的文件页点击 **Download raw file**，只保存这一个 HTML。无需安装 Rust，也不用启动服务器。

![红岸之六的函数、分支和运行结果](edition/reader.png)

按 `/` 搜索，`←` 和 `→` 翻节，`B` 收藏。输入 `1.24` 跳到红岸，试试「保持沉默」。输入 `rust:drop`，可以看同一个动作怎样[结束一次通信](src/books/三体.rs#L353)、[触发罗辑的守卫](src/books/黑暗森林.rs#L554)或[放下发射开关](src/books/死神永生.rs#L175)。点「线索」可以跨卷阅读。

读本内嵌由这些函数编译的 WebAssembly，点「运行」就会重新调用 Rust。浏览器禁用 WebAssembly 时，正文和分支仍显示生成读本时算出的结果，轨道实验不可用。「复制」和下载按钮会带上 `main()` 和当前选中的实参。

## 在终端跑一封信

在项目目录中执行下面的命令。只需要 Rust 标准库。

```sh
cargo run --quiet --offline -- compare 1.24
```

```text
1.24  《三体》  红岸之六

〔原线〕叶文洁回信
值班簿上少了一次发射。
四光年外，一张星图上多了一个目的地。地球。

〔推演〕保持沉默
太阳照常升起。
在那张只有方向的星图上，千百颗星仍然平分着一个秘密。
```

代码用通道传信。`红岸` 是发送端，`远方` 是接收端。那条没走的路上，唯一的发送端被丢弃，接收端也就等不到地球的名字。

## 从哪里开始读

| 卷 | 可以试试 | 代码里的动作 |
| --- | --- | --- |
| [Ⅰ　三体](src/books/三体.rs) | `1.03` 暗房 · `1.18` 举旗 · `1.24` 红岸回信 | 倒计时消失、旗手算加法、发送一封无法撤回的信 |
| [Ⅱ　黑暗森林](src/books/黑暗森林.rs) | `2.19` 一杯水 · `2.32` 猜疑链 · `2.34` 最后的心跳 | 写入一次的信念、递归猜疑、守卫的析构 |
| [Ⅲ　死神永生](src/books/死神永生.rs) | `3.10` 交剑 · `3.13` 两舰公决 · `3.36` 五公斤 | 移动所有权、区分表决和确认、留下或归还 |

第一卷沿用中文版的 36 章。第二卷按序章与上、中、下部，第三卷按序言与六部，分别选取 36 个场景。后两卷的节号和小标题由这个读本编排。**全书包含剧透。**

每节从原作中选取一个动作，写成一段独立的程序。输出是文学改写，包含想象的细节、对话和简化的算例。标有「推演」的选择只改变本节，不替人物决定往后的全部历史。

## 命令行

```sh
cargo run --offline --quiet -- list 黑暗森林
cargo run --offline --quiet -- 1.18
cargo run --offline --quiet -- pair 2.34
cargo run --offline --quiet -- compare 执剑人
cargo run --offline --quiet -- 3.36 --alt
cargo run --offline --quiet -- find 章北海
cargo run --offline --quiet -- find rust:drop
cargo run --offline --quiet -- all 死神永生
```

`list` 中的 `◇` 表示有另一种选择。`pair` 展示源码、参数、输出和写法。`find rust:` 按字面检索代码。终端中不给参数就进入交互阅读，回车翻节，`?` 查看帮助，`q` 退出。

也可以带走整个 [dist/santi.rs](dist/santi.rs)，用 `rustc` 单独编译。

```powershell
rustc --edition=2024 .\dist\santi.rs -o .\santi.exe
.\santi.exe compare 3.36
```

想带走任意一节，用 `code` 导出含 `main()` 的完整程序。在 PowerShell 7 中可以这样运行。

```powershell
cargo run --quiet --offline -- code 1.24 --alt | Set-Content -Encoding utf8 reply.rs
rustc --edition=2024 reply.rs
.\reply.exe
```

## 在自己的 Rust 程序中

```rust
use santi_rs::{books::三体, scene};

fn main() {
    let 红岸 = scene(1, 24).unwrap();
    assert_eq!(红岸.read(false), 三体::红岸回信(true));
    println!("{}", 红岸.read(true)); // true 表示换到推演分支
}
```

## 原文对照

公开仓库只含改写、程序和段落定位表。若手头有相同排版的《三体全集（共3册）》EPUB，可在自己电脑上导入。导入器使用 Python 3.10 或更新版本的标准库，仅读取相应的 XHTML 文字。

```sh
python edition/import_epub.py "你的三体全集.epub"
cargo run --quiet --offline -- pair 1.24
cargo run --quiet --offline -- text 2.34 1780
cargo run --quiet --offline -- find text:青铜时代
cargo run --quiet --offline -- notes 3
cargo run --quiet --offline -- extras
```

[定位表](edition/anchors.tsv)对应 `part0004` 至 `part0039`、`part0044` 至 `part0047` 和 `part0052` 至 `part0057`。每个文件内的非空 `h2` 和 `p` 从 1 编号。三卷合计 11,889 段，另有 75 条脚注、获奖感言、第一卷后记和纪年对照表。不同版本的 EPUB 可能需要重新定位。

导入后生成的 `local/` 已排除在 Git 之外。**本地编译的二进制也会带原文**。需要只含改写的构建时，请设置环境变量 `SANTI_CODE_ONLY=1`，或从干净的仓库副本构建。

## 三体轨道实验

[轨道模块](src/orbit.rs)把三颗等质量的星放在平面上，以近似八字解为初值，用速度 Verlet 法积分。`cargo run --quiet --offline -- orbit 1` 输出 1,081 帧 JSON 和最大相对能量误差。参数 `0`、`1`、`50` 分别对应中心星横坐标的初始偏移 0、0.001、0.05。这个小实验观察初值的影响，无法由短时间的轨道偏离断定混沌。

在读本里点「轨道实验」，暂停到同一时刻并切换横向偏移。虚线标出无扰动时的轨迹。这里用的是平面模型，和[第 17 章](src/books/三体.rs#L239)手算一步的一维小题各自独立。

八字形周期解可参阅 A. Chenciner 与 R. Montgomery 的论文 [A remarkable periodic solution of the three-body problem in the case of equal masses](https://arxiv.org/abs/math/0011268)。

## 修改与复核

使用 Rust 1.93.1、edition 2024 开发和验证。每节在一个文件里写完，前三行文档注释分别是编号和标题、场景、读法。有分支时再加一行 `默认值 | 原线 | 推演`。`build.rs` 从这些函数提取目录、源代码和调用入口。

```sh
cargo fmt --all --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo test --locked --offline
cargo test --locked --offline --test standalone -- --ignored --nocapture
```

最后一条命令把 108 节与 43 个分支分别导出，用 `rustc` 单独编译并执行 151 次，逐一核对标准输出。

## 重新生成读本

只在重建 HTML 时需要 `wasm32-unknown-unknown` 标准库。以下第一条命令安装这个编译目标，后续的构建和检查可断网完成。

```sh
rustup target add wasm32-unknown-unknown
cargo run --locked --offline --example publish
node edition/check.mjs dist/santi.html
```

生成器始终写出 `dist/santi.html` 和 `dist/santi.rs`。若已经导入 EPUB，还会额外写出仅供本地使用的 `dist/三体.html` 和 `dist/三体.rs`，后者把对应原文放在每节函数下方。源码旁的原文、附录和脚注仅来自导入文件。

最后一条命令用 Node.js 从 HTML 中取出 WebAssembly，核对 151 种输出、原文段数和三组轨道。还可以在文件名后面加上编译好的命令行程序路径，连同源码导出一起检查。公开读本和命令行程序应配对，本地对照版也应配对。
