//! 描いた形（折れ線・三角形・点の並び。[`crate::views::Figure`]）を、マスで数える（`views/cells.rs`）。
//! 集合の条件に直せない図形（曲線・フラクタル・像の形の集合・写したもの）のため。描いた細かさまでの見積もり

use std::rc::Rc;

use super::judge::Cell;
use crate::views::Figure;

type P2 = [f64; 2];

/// マスに掛かる部品の番号（三角形があれば三角形、無ければ線分、点の順に続けた番号）
pub type Parts = Rc<Vec<u32>>;

/// マスの上の答え
pub enum Found {
    Outside,
    Inside,
    /// 掛かっている部品
    Some(Parts),
}

#[derive(Clone)]
pub struct Drawn {
    fills: Vec<[P2; 3]>,
    lines: Vec<[P2; 2]>,
    dots: Vec<P2>,
    /// 根のマスの 1 辺
    pub root: f64,
}

/// 標本の点の、マスの 1 辺の数
const SAMPLES: usize = 4;

impl Drawn {
    pub fn new(f: &Figure) -> Drawn {
        let p = |v: &[f64]| [v[0], v[1]];
        let fills: Vec<[P2; 3]> = f.fills.chunks_exact(9).map(|t| [p(t), p(&t[3..]), p(&t[6..])]).filter(|t| t.iter().flatten().all(|v| v.is_finite()) && cross(t) != 0.0).collect();
        // 三角形があれば、線はその縁
        let lines = if fills.is_empty() {
            f.lines.chunks_exact(3).collect::<Vec<_>>().windows(2).map(|w| [p(w[0]), p(w[1])]).filter(|s| s.iter().flatten().all(|v| v.is_finite())).collect()
        } else {
            Vec::new()
        };
        let dots = f.points.iter().map(|q| [q[0], q[1]]).filter(|q| q.iter().all(|v| v.is_finite())).collect();
        Drawn { fills, lines, dots, root: 1.0 }
    }

    /// 図形のある所の、原点からの遠さ
    pub fn reach(&self) -> f64 {
        let all = self.fills.iter().flatten().chain(self.lines.iter().flatten()).chain(&self.dots);
        all.flatten().fold(0.0, |m, v| m.max(v.abs()))
    }

    pub fn is_empty(&self) -> bool {
        self.fills.is_empty() && self.lines.is_empty() && self.dots.is_empty()
    }

    /// 面があるか
    pub fn solid(&self) -> bool {
        !self.fills.is_empty()
    }

    /// 斜めに d ずらした図形
    pub fn moved(&self, d: f64) -> Drawn {
        let mut out = self.clone();
        out.lines.iter_mut().flatten().chain(&mut out.dots).flatten().for_each(|v| *v += d);
        out
    }

    pub fn all(&self) -> Parts {
        Rc::new((0..(self.fills.len() + self.lines.len() + self.dots.len()) as u32).collect())
    }

    /// `fine` でない間（h より大きいマス）は、標本では決めない
    pub fn look(&self, parts: &Parts, cell: &Cell, fine: bool) -> Found {
        let size = self.root * 0.5f64.powi(cell.n as i32);
        let lo = [cell.k as f64 * size, cell.l as f64 * size];
        let hi = [(cell.k + 1) as f64 * size, (cell.l + 1) as f64 * size];
        let (n, m) = (self.fills.len(), self.fills.len() + self.lines.len());
        let mut out = Vec::new();
        for &k in parts.iter() {
            let j = k as usize;
            let hit = if j < n {
                match triangle(&self.fills[j], lo, hi) {
                    None => return Found::Inside,
                    Some(hit) => hit,
                }
            } else if j < m {
                segment(&self.lines[j - n], lo, hi)
            } else {
                within(self.dots[j - m], lo, hi)
            };
            if hit {
                out.push(k);
            }
        }
        if out.is_empty() {
            return Found::Outside;
        }
        if fine && !self.fills.is_empty() {
            let covered = (0..SAMPLES * SAMPLES).all(|s| {
                let q = [s % SAMPLES, s / SAMPLES].map(|i| (i as f64 + 0.5) / SAMPLES as f64);
                let q = [lo[0] + q[0] * size, lo[1] + q[1] * size];
                out.iter().any(|&k| (k as usize) < n && holds(&self.fills[k as usize], q))
            });
            if covered {
                return Found::Inside;
            }
        }
        Found::Some(if out.len() == parts.len() { parts.clone() } else { Rc::new(out) })
    }
}

fn cross(t: &[P2; 3]) -> f64 {
    (t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])
}

/// 三角形が点を含むか（辺の上も。向きはどちらでもよい）
fn holds(t: &[P2; 3], q: P2) -> bool {
    let s = cross(t).signum();
    let slack = 1e-9 * cross(t).abs();
    (0..3).all(|i| s * cross(&[t[i], t[(i + 1) % 3], q]) >= -slack)
}

/// 左と下の縁を含むマスに点が入るか
fn within(q: P2, lo: P2, hi: P2) -> bool {
    (0..2).all(|a| lo[a] <= q[a] && q[a] < hi[a])
}

/// 三角形とマスの内側が重なるか。三角形がマスの全部を含めば None
fn triangle(t: &[P2; 3], lo: P2, hi: P2) -> Option<bool> {
    let corners = [lo, [hi[0], lo[1]], hi, [lo[0], hi[1]]];
    if (0..2).any(|a| t.iter().all(|p| p[a] <= lo[a]) || t.iter().all(|p| p[a] >= hi[a])) {
        return Some(false);
    }
    let s = cross(t).signum();
    let mut all = true;
    for i in 0..3 {
        let v = corners.map(|c| s * cross(&[t[i], t[(i + 1) % 3], c]));
        if v.iter().all(|&v| v <= 0.0) {
            return Some(false);
        }
        all &= v.iter().all(|&v| v >= 0.0);
    }
    if all { None } else { Some(true) }
}

/// 線分が、左と下の縁を含むマスを通るか
fn segment(s: &[P2; 2], lo: P2, hi: P2) -> bool {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for a in 0..2 {
        let d = s[1][a] - s[0][a];
        if d == 0.0 {
            if s[0][a] < lo[a] || s[0][a] > hi[a] {
                return false;
            }
            continue;
        }
        let (p, q) = ((lo[a] - s[0][a]) / d, (hi[a] - s[0][a]) / d);
        t0 = t0.max(p.min(q));
        t1 = t1.min(p.max(q));
    }
    if t0 > t1 {
        return false;
    }
    // 閉じたマスに入る部分の真ん中の点は、縁の線の上だけを通るとき以外、マスの内側
    let t = 0.5 * (t0 + t1);
    let q = [0, 1].map(|a| if t <= 0.0 { s[0][a] } else { s[0][a] + t * (s[1][a] - s[0][a]) });
    within(q, lo, hi)
}
