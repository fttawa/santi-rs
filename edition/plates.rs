//! Three small, deterministic two-ink landscapes, printed into the reader as
//! inline SVG. All ridgelines, trees and stars are drawn here.
use std::fmt::Write;

struct Pen(u32);

impl Pen {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        f64::from(self.0) / f64::from(u32::MAX)
    }

    fn jitter(&mut self, amount: f64) -> f64 {
        (self.unit() * 2.0 - 1.0) * amount
    }

    fn sky(&mut self, g: &mut String) {
        g.push_str("<g fill='currentColor' opacity='.65'>");
        for i in 0..118 {
            let x = 34.0 + self.unit() * 590.0;
            let y = self.unit() * 200.0;
            if i % 17 == 0 {
                write!(
                    g,
                    "<path d='M{x:.0} {y:.0}h3.8l.5-6 .6 6h3.8l-3.8.6-.6 6-.5-6z'/>"
                )
                .unwrap();
            } else {
                let r = 0.25 + self.unit() * 0.65;
                write!(g, "<circle cx='{x:.0}' cy='{y:.0}' r='{r:.1}'/>").unwrap();
            }
        }
        g.push_str("</g>");
    }

    fn ridge(&mut self, g: &mut String, points: &[i32], rough: f64, opacity: f64) {
        let width = (points.len() - 1) as f64;
        let mut d = String::from("M0 245");
        let mut bump = 0.0;
        for i in 0..=310 {
            let t = i as f64 / 310.0 * width;
            let k = (t.floor() as usize).min(points.len() - 2);
            let y =
                f64::from(points[k]) + (t - k as f64) * f64::from(points[k + 1] - points[k]);
            bump = 0.8 * bump + self.jitter(rough);
            let height = y + bump;
            write!(d, " {} {:.0}", i * 2, height).unwrap();
        }
        write!(
            g,
            "<path fill='currentColor' opacity='{opacity}' d='{d} V245Z'/>"
        )
        .unwrap();
    }

    fn trees(&mut self, g: &mut String, count: usize, tall: f64, back: bool) {
        let opacity = if back { "0.34" } else { "1" };
        write!(g, "<g fill='currentColor' opacity='{opacity}'>").unwrap();
        for _ in 0..count {
            let t = self.unit();
            let x = 130.0 + 504.0 * t;
            let base = if back { 219.0 } else { 242.0 };
            let y = base - (t * 11.0).cos() * 11.0 - t * 15.0;
            let h = 11.0 + tall * (0.35 + 0.7 * t) * (0.1 + self.unit().powi(2));
            let w = h * (0.13 + self.unit() * 0.11);
            write!(
                g,
                "<use href='#fir' transform='translate({x:.0} {y:.0}) scale({w:.1} {h:.1})'/>"
            )
            .unwrap();
        }
        g.push_str("</g>");
    }
}

// A parabolic reflector with ribbing, an equatorial mount and a receiver.
const DISH: &str = "
<g fill='currentColor'>
 <path d='M388 213h93l-7-6h-12l-12-39h-30l-13 39h-13z'/>
 <path d='M412 174h47v-9l-8-6h-30l-9 6zM409 159h44v-5h-44z'/>
 <g fill='none' stroke='currentColor' stroke-width='1.8'>
 <path d='m404 210 16-48 39 48-32-38m37 37-17-48-35 49'/>
 <path d='M416 184h40m-45 10h49m-50 8h51M494 210v-55m-4 5h8m-9 5h10M363 209v-44m-3 5h6m-7 5h8'/>
 </g>
 <g transform='translate(415 114) rotate(-31)'>
 <path d='M-83-4 Q0 90 83-4 Q0 16-83-4Z'/>
 <g stroke='var(--paper)' stroke-width='.8' fill='none' opacity='.64'>
 <path d='M-74 2Q-20 63 74 2M-57 4Q-6 71 57 4M-31 5Q-7 77 31 5M-12 5Q0 80 12 5M-65 10Q0 42 65 10'/>
 </g>
 <ellipse cx='0' cy='-4' rx='83.5' ry='10' fill='var(--paper)' stroke='currentColor' stroke-width='2'/>
 <path d='M-82-4 Q0-21 82-4 Q0-15-82-4Z'/>
 <g fill='none' stroke='currentColor' stroke-width='1.9'>
 <path d='M-65 0 0-57 65 0M-28 5 0-57 22 5M0-57V1'/>
 <path stroke-width='.9' d='M-50-12 51-12M-38-23 38-23M-23-36 23-36M-62 1 0-53 62 1'/>
 </g>
 <path d='M-7-55H7v-7l-4-3v-5h-6v5l-4 3z'/>
 </g>
 <path d='M462 212h51v-17h-51zM520 212h32v-8h-32z'/>
 <path d='M468 198h8v3h-8zm13 0h8v3h-8zm13 0h8v3h-8z' fill='var(--paper)'/>
</g>";

fn red_coast(g: &mut String, pen: &mut Pen) {
    g.push_str("
    <g fill='none' stroke='currentColor' stroke-width='.65' opacity='.47'>
     <circle cx='345' cy='83' r='122'/><circle cx='345' cy='83' r='145' stroke-dasharray='2 4'/>
     <path d='M53 216Q355-33 654 68M191 0Q405 0 605 211'/>
     <path d='M304 198 585 6M310 144l74-70M195 54h67m-36-33v66' stroke-dasharray='1 3'/>
    </g>
    <circle fill='var(--sun)' cx='457' cy='122' r='84'/>
    <circle fill='url(#hatch)' cx='457' cy='122' r='84'/>
    <circle fill='var(--sun)' cx='226' cy='54' r='16.5'/>
    <circle fill='var(--sun)' cx='304' cy='35' r='6'/>
    <path d='M303 26v18m-10-9h20' fill='none' stroke='var(--sun)' stroke-width='.7'/>
    <path d='M145 147Q423 55 624 107' stroke='currentColor' stroke-width='.7' fill='none' stroke-dasharray='3 3'/>
    ");
    pen.ridge(
        g,
        &[
            212, 207, 174, 195, 184, 145, 161, 143, 117, 147, 112, 146, 135, 151, 119, 105, 139,
        ],
        2.1,
        0.15,
    );
    pen.ridge(
        g,
        &[
            235, 226, 206, 218, 180, 195, 172, 151, 183, 164, 169, 152, 180, 158, 135, 141,
        ],
        1.9,
        0.31,
    );
    pen.ridge(
        g,
        &[
            242, 229, 208, 226, 201, 183, 185, 198, 204, 178, 168, 173, 146,
        ],
        2.2,
        0.5,
    );
    pen.trees(g, 140, 23.0, true);
    g.push_str(DISH);
    pen.ridge(
        g,
        &[
            250, 246, 240, 242, 230, 213, 224, 208, 206, 203, 213, 204, 192,
        ],
        1.7,
        1.0,
    );
    pen.trees(g, 115, 26.0, false);
}

fn forest(g: &mut String, pen: &mut Pen) {
    g.push_str("
    <g fill='currentColor'>
     <circle cx='398' cy='109' r='80'/>
     <circle cx='398' cy='109' r='77' fill='var(--paper)'/>
     <circle cx='394' cy='102' r='77'/>
    </g>
    <circle cx='394' cy='102' r='77' fill='url(#hatch)'/>
    <path d='M74 197 577 0M200 210 553-8M96 193Q377-6 651 69' fill='none' stroke='currentColor' stroke-width='.7' opacity='.48'/>
    <path d='M272 155 528 7' fill='none' stroke='var(--sun)' stroke-width='1.6'/>
    <circle cx='477' cy='36.5' r='5.2' fill='var(--sun)'/>
    <g transform='translate(392 86) rotate(37)'>
     <path d='M0-51C-1-28-20 3-20 17a20 20 0 0 0 40 0C20 3 1-28 0-51Z' fill='var(--paper)'/>
     <path d='M2-18C7 6-11 22 9 27Q17 26 17 15Z' fill='var(--sun)'/>
     <path d='M-13 23Q-15 10-3 3Q-10 19-13 23Z' fill='currentColor'/>
    </g>");
    pen.ridge(
        g,
        &[
            237, 221, 181, 195, 172, 198, 187, 193, 199, 180, 168, 155, 130,
        ],
        2.0,
        0.25,
    );
    pen.trees(g, 118, 83.0, true);
    pen.ridge(
        g,
        &[
            250, 246, 230, 201, 212, 219, 224, 228, 235, 217, 199, 201, 183,
        ],
        1.8,
        0.68,
    );
    pen.trees(g, 150, 76.0, false);
    g.push_str("<g fill='currentColor'><use href='#fir' transform='translate(548 265) scale(37 196)'/><use href='#fir' transform='translate(583 248) scale(43 240)'/><use href='#fir' transform='translate(236 243) scale(24 116)'/></g>");
    pen.ridge(
        g,
        &[248, 239, 234, 217, 228, 234, 221, 220, 204, 205, 192],
        1.2,
        1.0,
    );
}

fn pluto(g: &mut String, pen: &mut Pen) {
    g.push_str("
    <circle cx='404' cy='110' r='86' fill='var(--sun)'/>
    <circle cx='404' cy='110' r='86' fill='url(#hatch)'/>
    <g stroke='currentColor' fill='none' stroke-width='.8'>
      <circle cx='404' cy='110' r='96' stroke-dasharray='2 4'/>
      <circle cx='404' cy='110' r='128' stroke-width='.5' opacity='.6'/>
      <path d='M177 154 580 21M251 144 620 28M229 154 630 39' />
      <path d='M458 218 211-11M607 177 369-15' stroke-dasharray='1 4'/>
    </g>
    <g transform='rotate(-17 404 110)' fill='none' stroke='var(--paper)'>
     <ellipse cx='404' cy='110' rx='244' ry='16' stroke='currentColor' stroke-width='1.3'/>
     <ellipse cx='404' cy='110' rx='231' ry='12' stroke='currentColor' stroke-width='4'/>
     <ellipse cx='404' cy='110' rx='235' ry='14' stroke-width='1.1'/>
     <ellipse cx='404' cy='110' rx='216' ry='9' stroke='currentColor' stroke-width='2.2'/>
    </g>
    <path fill='currentColor' d='M316 143a86 86 0 0 0 163-54Q410 114 316 143Z'/>
    <circle cx='236' cy='64' r='19' fill='currentColor'/><circle cx='230' cy='60' r='16' fill='url(#hatch)'/>
    <path d='M197 70 545 14 316 86' fill='none' stroke='currentColor' stroke-width='.6'/>
    <path d='M278 56 308 56 324 51 305 52 297 46 298 52Z' fill='currentColor'/>");
    pen.ridge(
        g,
        &[
            225, 221, 202, 190, 208, 198, 196, 212, 186, 176, 197, 179, 157,
        ],
        1.6,
        0.25,
    );
    pen.ridge(
        g,
        &[
            245, 242, 235, 219, 206, 215, 222, 210, 205, 200, 211, 213, 183,
        ],
        1.9,
        0.62,
    );
    g.push_str("<path fill='currentColor' d='M484 227V171l17-4 6 3v56Z'/><path d='M501 167v49' stroke='var(--paper)' stroke-width='1'/>");
    pen.ridge(
        g,
        &[
            245, 245, 237, 239, 234, 226, 232, 230, 217, 212, 207, 203, 201,
        ],
        0.7,
        1.0,
    );
}

pub fn illustrations() -> String {
    let mut g = String::from("
    <pattern id='hatch' width='3' height='3' patternUnits='userSpaceOnUse' patternTransform='rotate(-13)'>
      <path d='M0 .4H3' stroke='var(--paper)' opacity='.44' stroke-width='.7'/>
    </pattern>
    <path id='fir' d='M0-1 .15-.68 .08-.72 .27-.48 .15-.54 .43-.26 .23-.35 .53-.08 .04-.16 .04 0H-.04V-.16L-.5-.07-.25-.31-.45-.23-.16-.54-.28-.5-.07-.75-.12-.73Z'/>
    ");
    let mut pen = Pen(1379);
    for i in 1..=3 {
        write!(g, "<symbol id='plate{i}' viewBox='0 0 620 238'>").unwrap();
        pen.sky(&mut g);
        match i {
            1 => red_coast(&mut g, &mut pen),
            2 => forest(&mut g, &mut pen),
            _ => pluto(&mut g, &mut pen),
        }
        g.push_str("</symbol>");
    }
    g
}
