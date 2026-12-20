//! 《三体问题》旁的轨道实验。平面牛顿引力，G 和三颗星的质量都取 1。
//! 等质量八字形轨道采用 Moore、Chenciner 与 Montgomery 研究的八字解的近似初值。
//! 本实验与书中恒星系无关。模型没有气候判据，也不以短时间偏离证明混沌。
use std::fmt::Write;

pub type Frame = [[f64; 2]; 3];
pub const PERIOD: f64 = 6.325_913_98;
pub const SAMPLES: usize = 360;
const SUBSTEPS: usize = 24;
const STEP: f64 = PERIOD / (SAMPLES * SUBSTEPS) as f64;

#[derive(Clone, Debug)]
pub struct Trace {
    pub frames: Vec<Frame>,
    pub max_drift: f64,
}

// One pass over unordered pairs, so that every force also has its reaction.
fn gravity(positions: &Frame) -> (Frame, f64) {
    let mut acc = [[0.0; 2]; 3];
    let mut potential = 0.0;
    for (i, j) in [(0, 1), (1, 2), (2, 0)] {
        let delta = [0, 1].map(|d| positions[j][d] - positions[i][d]);
        let r2 = delta[0] * delta[0] + delta[1] * delta[1];
        let inv = 1.0 / r2.sqrt();
        potential -= inv;
        for (axis, distance) in delta.into_iter().enumerate() {
            let value = distance * inv / r2;
            acc[i][axis] += value;
            acc[j][axis] -= value;
        }
    }
    (acc, potential)
}

fn add_scaled(dst: &mut Frame, src: &Frame, factor: f64) {
    for (x, v) in dst.iter_mut().flatten().zip(src.iter().flatten()) {
        *x += factor * v;
    }
}

fn energy(velocity: &Frame, potential: f64) -> f64 {
    potential + velocity.iter().flatten().map(|v| 0.5 * v * v).sum::<f64>()
}

/// Shift the central body on the x axis, then put the origin at the barycenter.
/// The three supported presets are 0, 0.001, and 0.05.
pub fn trace(offset_milli: u32) -> Option<Trace> {
    if !matches!(offset_milli, 0 | 1 | 50) {
        return None;
    }
    let shift = f64::from(offset_milli) / 1000.0;
    let [x, y] = [0.970_004_36, -0.243_087_53];
    let [vx, vy] = [0.466_203_685, 0.432_365_73];
    let mut pos = [[x, y], [-x, -y], [shift, 0.0]];
    for star in &mut pos {
        star[0] -= shift / 3.0;
    }
    let mut vel = [[vx, vy], [vx, vy], [-2.0 * vx, -2.0 * vy]];
    let (mut acc, mut potential) = gravity(&pos);
    let start = energy(&vel, potential);
    let mut max_drift = 0.0_f64;
    let mut frames = Vec::with_capacity(3 * SAMPLES + 1);
    frames.push(pos);
    for _ in 0..3 * SAMPLES {
        for _ in 0..SUBSTEPS {
            // Velocity Verlet: half kick, full drift, then the second half kick.
            add_scaled(&mut vel, &acc, STEP * 0.5);
            add_scaled(&mut pos, &vel, STEP);
            (acc, potential) = gravity(&pos);
            add_scaled(&mut vel, &acc, STEP * 0.5);
            let drift = (energy(&vel, potential) / start - 1.0).abs();
            if !drift.is_finite() {
                return None;
            }
            max_drift = max_drift.max(drift);
        }
        frames.push(pos);
    }
    Some(Trace { frames, max_drift })
}

impl Trace {
    pub fn json(&self) -> String {
        let mut json = format!("{{\"drift\":{:.5e},\"frames\":[", self.max_drift);
        for (i, frame) in self.frames.iter().enumerate() {
            if i > 0 {
                json.push(',');
            }
            let [[a, b], [c, d], [e, f]] = frame;
            write!(json, "[{a:.7},{b:.7},{c:.7},{d:.7},{e:.7},{f:.7}]").unwrap();
        }
        json.push_str("]}");
        json
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periodic_baseline_and_conservation() {
        for offset in [0, 1, 50] {
            let data = trace(offset).unwrap();
            assert_eq!(data.frames.len(), 3 * SAMPLES + 1);
            let end = data.frames[3 * SAMPLES];
            let delta = end
                .iter()
                .flatten()
                .zip(data.frames[0].iter().flatten())
                .map(|(a, b)| (a - b).abs())
                .fold(0_f64, f64::max);
            eprintln!(
                "offset {offset}   max drift {:.3e}   displacement {delta:.5e}",
                data.max_drift
            );
            assert!(data.max_drift < 1e-4);
            if offset == 0 {
                assert!(delta < 0.0001);
            }
            for pos in data.frames {
                for axis in [0, 1] {
                    assert!(pos.iter().map(|p| p[axis]).sum::<f64>().abs() < 1e-11);
                }
            }
        }
        assert!(trace(20).is_none());
    }
}
