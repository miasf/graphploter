//! 外積の図の置き方の部品: 線・塗り・回る矢印・段ごとの字・つかめる点

use super::super::{unfold, Row};
use crate::exact::term::Term;
use crate::exact::vanish;
use crate::exterior::picture::{Arm, Num};
use crate::limit::number_text;
use crate::scene::{Arrow, Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};

pub(super) type V = [f64; 3];

pub(super) const ZERO: V = [0.0; 3];

pub(super) fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(super) fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(super) fn by(a: V, k: f64) -> V {
    a.map(|x| k * x)
}

pub(super) fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}

pub(super) fn mix(a: V, b: V, t: f64) -> V {
    add(by(a, 1.0 - t), by(b, t))
}

/// 見せる数の字
pub(super) fn number(x: f64) -> String {
    number_text((x * 1e4).round() / 1e4)
}

/// 正の数に + を付ける（符号を色だけで見せない）
pub(super) fn signed(n: &Num) -> String {
    if (n.value * 1e9).round() > 0.0 { format!("+{}", n.text) } else { n.text.clone() }
}

/// 積の中に書く字（負の数・分数は括弧に入れる）
pub(super) fn factor(n: &Num) -> String {
    if n.text.starts_with('−') || n.text.contains(['/', '+', ' ']) { format!("({})", n.text) } else { n.text.clone() }
}

/// 1・2・5 × 10ᵏ の、`v` 以上でいちばん小さい数
pub(super) fn round_up(v: f64) -> f64 {
    if !(v > 0.0 && v.is_finite()) {
        return 1.0;
    }
    let ten = 10f64.powf(v.log10().floor());
    ten * [1.0, 2.0, 5.0, 10.0].into_iter().find(|m| m * ten >= v * (1.0 - 1e-9)).unwrap_or(10.0)
}

/// 正の側と負の側の塗りの役目
pub(super) fn role_of(value: f64) -> Role {
    if value < 0.0 { Role::Warn } else { Role::Main }
}

pub(super) struct Board<'a, 'b> {
    pub row: &'a Row<'b>,
}

impl Board<'_, '_> {
    pub fn at(&self, p: V) -> P3 {
        self.row.place(&p)
    }

    /// 見えている範囲の横・縦の幅（2D では、計算する範囲は見えている範囲の 1.5 倍で、真ん中は同じ。web の flatView.ts）
    pub fn size(&self) -> [f64; 2] {
        let seen = if self.row.flat { 1.5 } else { 1.0 };
        [(self.row.view[1] - self.row.view[0]) / seen, (self.row.view[3] - self.row.view[2]) / seen]
    }

    /// 設定の数。無ければ `default` を行に覚えさせる（拡大しても、つかんで動かしている間も、置き場所が変わらないように）
    pub fn kept(&self, out: &mut Scene, key: &str, default: f64) -> f64 {
        if self.row.settings.text(key).is_none() {
            out.keep.push((key.into(), format!("{default}")));
        }
        self.row.settings.number(key, default)
    }

    pub fn line(&self, role: Role, runs: &[Vec<V>]) -> Layer {
        let points: Vec<P3> = runs.iter().flat_map(|r| r.iter().map(|p| self.at(*p)).chain([BREAK])).collect();
        Layer::new(role, &points)
    }

    pub fn quads(&self, role: Role, corners: &[[V; 4]]) -> Layer {
        Layer::new(role, &corners.iter().flat_map(|c| [c[0], c[1], c[2], c[0], c[2], c[3]]).map(|p| self.at(p)).collect::<Vec<_>>())
    }

    pub fn arrow(&self, role: Role, from: V, to: V, tag: &str) -> Arrow {
        Arrow { role, tone: 0, from: self.at(from), to: self.at(to), tag: tag.into() }
    }

    pub fn label(&self, role: Role, at: V, text: impl Into<String>) -> Label {
        Label { at: self.at(at), text: text.into(), role }
    }

    /// 向きつきの塗り: 正の層と負の層をいつも両方置く（つぶれても裏返っても、物の数と凡例の行が変わらない）。片の番号は、どちらの層でも `faces` の番号
    pub fn sided(&self, out: &mut Scene, faces: &[([V; 4], f64)], names: [&str; 2], pick: Option<&str>) -> [usize; 2] {
        [(Role::Main, 1.0, names[0]), (Role::Warn, -1.0, names[1])].map(|(role, sign, name)| {
            let own: Vec<[V; 4]> = faces.iter().map(|(c, v)| if v * sign > 0.0 { *c } else { [c[0]; 4] }).collect();
            let mut layer = self.quads(role, &own).named(name);
            if let Some(key) = pick {
                layer.pieces = (0..faces.len()).map(|k| 6 * k as u32).collect();
                layer.tags = vec![String::new(); faces.len()];
                layer.pick = key.into();
            }
            out.fill(layer)
        })
    }

    /// `base` のまわりを `u` から `v` へ、小さいほうの角で回る矢印。つぶれていれば、長さ 0 のまま置く
    pub fn turn(&self, out: &mut Scene, role: Role, base: V, u: V, v: V) {
        const N: usize = 24;
        let (a, b) = (norm(u), norm(v));
        let e = by(u, 1.0 / a.max(1e-300));
        let f = sub(v, by(e, dot(e, v)));
        let flat = a * b == 0.0 || norm(f) < 1e-9 * b;
        let f = by(f, 1.0 / norm(f).max(1e-300));
        let (angle, size) = if flat { (0.0, 0.0) } else { (dot(v, f).atan2(dot(v, e)), 0.4 * a.min(b)) };
        let arc: Vec<V> = (0..=N)
            .map(|k| angle * k as f64 / N as f64)
            .map(|t| if flat { base } else { add(base, by(add(by(e, t.cos()), by(f, t.sin())), size)) })
            .collect();
        let head = unfold::head_of(angle, N);
        out.line(self.line(role, &[arc[..=head].to_vec()]));
        out.arrows.push(self.arrow(role, arc[head], arc[N], ""));
    }
}

/// 動かせるもの 1 つ: 書き込む先・今の値・それが 1 増えたときの、成分ごとの動き
struct Free {
    key: String,
    value: f64,
    moves: Vec<f64>,
    slider: bool,
}

fn freedoms(row: &Row, arm: &Arm) -> Vec<Free> {
    let n = arm.parts.len();
    // スライダーで動く成分は、スライダーだけで動かす（2a の 2 を書き換えない）
    let mut out: Vec<Free> = Vec::new();
    let numbers = arm
        .grips
        .iter()
        .map(|g| {
            let mut moves = vec![0.0; n];
            moves[g.axis] = g.rate;
            // 番号の書き方は、web の App.svelte の moveSceneHandle と同じ
            let key = match (&g.row, g.basis) {
                (row, true) => format!("basis:{}:{}", row.as_deref().unwrap_or(""), g.at),
                (None, _) => format!("number:{}", g.at),
                (Some(r), _) => format!("row:{r}:{}", g.at),
            };
            Free { key, value: g.value, moves, slider: false }
        });
    let mut names: Vec<(String, Vec<f64>)> = Vec::new();
    for (axis, p) in arm.parts.iter().enumerate() {
        let own = crate::views::unwritten(&p.engine);
        // スライダー 1 つだけの成分は、微分しなくてよい
        let rates: Vec<(String, f64)> = if row.params.contains_key(&own) { vec![(own, 1.0)] } else if p.engine.contains(|c: char| c.is_alphabetic()) { slopes(row, &p.engine) } else { Vec::new() };
        for (name, rate) in rates.into_iter().filter(|x| x.1 != 0.0 && x.1.is_finite()) {
            let k = names.iter().position(|x| x.0 == name).unwrap_or_else(|| {
                names.push((name, vec![0.0; n]));
                names.len() - 1
            });
            names[k].1[axis] = rate;
        }
    }
    out.extend(names.into_iter().map(|(name, moves)| Free { value: row.params[&name].re, key: format!("param:{name}"), moves, slider: true }));
    let slid: Vec<bool> = (0..n).map(|k| out.iter().any(|f| f.moves[k] != 0.0)).collect();
    out.extend(numbers.filter(|f| f.moves.iter().zip(&slid).all(|(m, s)| *m == 0.0 || !s)));
    out
}

/// 成分の、スライダーごとの今の傾き
fn slopes(row: &Row, text: &str) -> Vec<(String, f64)> {
    let Ok((t, _)) = vanish::term(text, row.params) else { return Vec::new() };
    let mut names = Vec::new();
    crate::exact::solve::collect_syms(&t, &mut names);
    names.into_iter().filter(|n| row.params.contains_key(n)).filter_map(|n| Some((n.clone(), value_of(&crate::exact::diff::diff(&t, &n).ok()?, row)?))).collect()
}

/// スライダーの今の値での数
pub(super) fn value_of(t: &Term, row: &Row) -> Option<f64> {
    crate::exact::ball::eval(&vanish::at_sliders(t, row.params)?, 80).ok().map(|b| b.to_f64().0)
}

/// 矢先をつかめる所にする。`axes` は、図の横・縦・奥行きが、それぞれベクトルの何番目の成分の何倍か。
///
/// 成分が 1 つだけ動くもの（行の数・スライダー）は、その向きへそのまま。残りの成分は、いくつかのスライダーで一番近い所へ（$J^+$）
pub(super) fn hold(board: &Board, arm: &Arm, at: V, axes: [Option<(usize, f64)>; 3]) -> Option<InputPoint> {
    let all = freedoms(board.row, arm);
    let [w, h] = board.size();
    let slide = |f: &Free, slope: V| {
        let reach = 2.0 * w.max(h).max(f.value.abs());
        Write::Slide { key: f.key.clone(), value: f.value, slope, range: (-reach, reach), around: false }
    };
    let mut write = [Write::None, Write::None, Write::None];
    let mut rest: Vec<(usize, usize, f64)> = Vec::new();
    for (m, a) in axes.iter().enumerate() {
        let Some((axis, scale)) = *a else { continue };
        let alone = all.iter().find(|f| f.moves.iter().enumerate().all(|(k, v)| (k == axis) == (*v != 0.0)));
        match alone {
            Some(f) if f.slider && f.moves[axis] == 1.0 && scale == 1.0 && f.value == arm.parts[axis].value => write[m] = Write::Param(f.key["param:".len()..].into()),
            Some(f) => {
                let mut slope = ZERO;
                slope[m] = 1.0 / (scale * f.moves[axis]);
                write[m] = slide(f, slope);
            }
            None => rest.push((m, axis, scale)),
        }
    }
    // 残りの成分を動かす、独立なスライダー（列は、残りの成分だけの動き）
    let mut chosen: Vec<(&Free, Vec<f64>)> = Vec::new();
    let mut free: Vec<Vec<f64>> = Vec::new();
    for f in all.iter().filter(|f| f.slider && !write.iter().any(|w| matches!(w, Write::Param(n) if f.key[6..] == *n) || matches!(w, Write::Slide { key, .. } if *key == f.key))) {
        let column: Vec<f64> = rest.iter().map(|(_, axis, scale)| f.moves[*axis] * scale).collect();
        let size = column.iter().map(|x| x * x).sum::<f64>();
        let left = free.iter().fold(column.clone(), |c, e| {
            let d: f64 = c.iter().zip(e).map(|(a, b)| a * b).sum();
            c.iter().zip(e).map(|(a, b)| a - d * b).collect()
        });
        let far = left.iter().map(|x| x * x).sum::<f64>();
        if size > 0.0 && far > 1e-9 * size && chosen.len() < rest.len() {
            free.push(left.iter().map(|x| x / far.sqrt()).collect());
            chosen.push((f, column));
        }
    }
    let columns: Vec<Vec<f64>> = chosen.iter().map(|c| c.1.clone()).collect();
    if let Some(back) = inverse(&columns) {
        for (((f, _), line), (m, ..)) in chosen.iter().zip(back).zip(&rest) {
            let mut slope = ZERO;
            line.iter().zip(&rest).for_each(|(x, (m, ..))| slope[*m] = *x);
            write[*m] = slide(f, slope);
        }
    }
    write.iter().any(|w| *w != Write::None).then(|| InputPoint { at: board.at(at), write, within: None })
}

/// 列 `c`（独立）の擬似逆行列 $(J^{\mathsf T}J)^{-1}J^{\mathsf T}$ の行
fn inverse(c: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let k = c.len();
    if k == 0 {
        return None;
    }
    let mut m: Vec<Vec<f64>> = (0..k).map(|i| (0..k).map(|j| c[i].iter().zip(&c[j]).map(|(a, b)| a * b).sum()).chain(c[i].iter().copied()).collect()).collect();
    for i in 0..k {
        let p = (i..k).max_by(|a, b| m[*a][i].abs().total_cmp(&m[*b][i].abs()))?;
        m.swap(i, p);
        let d = m[i][i];
        if d.abs() < 1e-300 {
            return None;
        }
        m[i].iter_mut().for_each(|x| *x /= d);
        for j in (0..k).filter(|j| *j != i) {
            let by = m[j][i];
            let own = m[i].clone();
            m[j].iter_mut().zip(own).for_each(|(x, y)| *x -= by * y);
        }
    }
    Some(m.into_iter().map(|r| r[k..].to_vec()).collect())
}

/// ▶ の段: 段ごとの形（同じ数の点）と文。間をなめらかに動かしたコマにする
pub(super) struct Stages {
    pub name: &'static str,
    pub texts: Vec<String>,
    /// 動く層と、段ごとの点
    pub layers: Vec<(Target, Vec<Vec<P3>>)>,
    /// 段ごとの、図の中の字（場所・字）。数は段で違ってよい
    pub words: Vec<Vec<(P3, String, Role)>>,
}

impl Stages {
    /// 字は、長さ 0 の矢印の札で出す（コマごとに見せるものを選べるのは矢印だけ）
    pub fn put(self, out: &mut Scene) {
        const MOVE: usize = 12;
        const REST: usize = 10;
        let mut order: Vec<(usize, f64)> = Vec::new();
        for j in 0..self.texts.len() {
            if j > 0 {
                order.extend((1..=MOVE).map(|m| m as f64 / MOVE as f64).map(|t| (j, t * t * (3.0 - 2.0 * t))));
            }
            order.extend([(j, 1.0); REST]);
        }
        let mut tracks: Vec<Track> = self
            .layers
            .iter()
            .map(|(target, steps)| {
                let data = order.iter().flat_map(|(j, t)| {
                    let (a, b) = (&steps[j.saturating_sub(1)], &steps[*j]);
                    a.iter().zip(b).flat_map(|(p, q)| if p[0].is_nan() || q[0].is_nan() { BREAK } else { mix(*p, *q, *t) }).collect::<Vec<f64>>()
                });
                Track { target: *target, part: Part::All, data: data.collect() }
            })
            .collect();
        if self.words.iter().any(|w| !w.is_empty()) {
            let steady: Vec<f64> = out.arrows.iter().flat_map(|a| a.from.into_iter().chain(a.to)).collect();
            for (at, text, role) in self.words.iter().flatten() {
                out.arrows.push(Arrow { role: *role, tone: 0, from: *at, to: *at, tag: text.clone() });
            }
            let data = order.iter().flat_map(|(now, _)| {
                let words = self.words.iter().enumerate().flat_map(move |(j, w)| w.iter().flat_map(move |(at, ..)| if j == *now { [*at, *at].concat() } else { vec![f64::NAN; 6] }));
                steady.iter().copied().chain(words).collect::<Vec<f64>>()
            });
            tracks.push(Track { target: Target::Arrows, part: Part::All, data: data.collect() });
        }
        out.frames = Some(Frames {
            name: self.name.into(),
            times: (0..order.len()).map(|k| k as f64).collect(),
            at: 0,
            tracks,
            texts: order.iter().map(|(j, _)| self.texts[*j].clone()).collect(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pseudo_inverse() {
        // J = (1, 1)ᵀ → (1/2, 1/2)、J = [[1, 1], [1, −1]] → その逆行列
        assert_eq!(inverse(&[vec![1.0, 1.0]]), Some(vec![vec![0.5, 0.5]]));
        assert_eq!(inverse(&[vec![1.0, 1.0], vec![1.0, -1.0]]), Some(vec![vec![0.5, 0.5], vec![0.5, -0.5]]));
        assert_eq!(inverse(&[]), None);
    }

    #[test]
    fn numbers_are_rounded_up() {
        for (v, want) in [(0.7, 1.0), (1.0, 1.0), (1.2, 2.0), (3.0, 5.0), (6.0, 10.0), (12.0, 20.0), (0.0, 1.0)] {
            assert!((round_up(v) - want).abs() < 1e-12, "{v}: {}", round_up(v));
        }
    }
}
