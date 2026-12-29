//! 区間からの写像 $Y=g(X)$ の図: 下の線が元の側、数直線（高さ 0）が像の側。つかめる点 $y$ へ来る元の全部を矢印で結び、
//! 像の線の上に、来る元の**個数** $N(y)$ の段と、**密度** $\sum\frac{p(x)}{\lvert g'(x)\rvert}$ の曲線を並べる（個数だけでは密度にならない）。
//! $g(x)\le y$ となる元の側の区間を太く描き、その長さ（確率）で $P(Y\le y)$ を確かめる

use super::board::{beside, kept, named_under, raised, ring, stack, Frame};
use super::folded::Folded;
use crate::eval::Program;
use crate::expand::sliders;
use crate::parser::{Expr, SetE};
use crate::scene::{Arrow, InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};
use crate::views::table::number_text;
use crate::views::Row;
use fieldnum::dist::Dist;

/// 元の側の量り方
pub(crate) enum Law {
    /// 区間 $[a,b]$ で一様
    Even(f64, f64),
    /// 名前のある分布と、累積 $P(X\le x)$ の計算
    Named(Dist, Program),
}

impl Law {
    pub fn density(&self, x: f64) -> f64 {
        match self {
            Law::Even(a, b) => if x >= *a && x <= *b { 1.0 / (b - a) } else { 0.0 },
            Law::Named(d, _) => d.pdf(x),
        }
    }

    fn below(&self, x: f64) -> f64 {
        match self {
            Law::Even(l, h) => ((x - l) / (h - l)).clamp(0.0, 1.0),
            Law::Named(_, p) => {
                let mut out = [f64::NAN];
                p.eval_batch_real(&[&[x]], &mut out);
                out[0]
            }
        }
    }

    /// $(a,b)$ に入る確率
    pub fn share(&self, a: f64, b: f64) -> f64 {
        self.below(b) - self.below(a)
    }

    /// 元を探す範囲。裾が続く分布は、外の確率が $10^{-15}$ より小さい所で切る。裾の重い分布は None
    pub fn span(&self) -> Option<(f64, f64)> {
        let d = match self {
            Law::Even(a, b) => return Some((*a, *b)),
            Law::Named(d, _) if !d.discrete() && !d.heavy_tail() => d,
            Law::Named(..) => return None,
        };
        let (a, b) = d.support();
        let (mid, sd) = d.middle();
        let far = |dir: f64| (1..200).map(|k| mid + dir * sd * f64::from(k)).find(|x| if dir > 0.0 { 1.0 - self.below(*x) < 1e-15 } else { self.below(*x) < 1e-15 });
        Some((if a.is_finite() { a } else { far(-1.0)? }, if b.is_finite() { b } else { far(1.0)? }))
    }

    /// $g(X)$ の、値 y での密度
    pub fn at(&self, f: &Folded, y: f64) -> f64 {
        f.density(y, &|x| self.density(x))
    }
}

/// 数の短い文（4 桁で言い切れる値はそのまま、丸めたものは ≈ を付ける）
fn short(v: f64) -> String {
    let near = (v * 1e9).round() / 1e9;
    let text = number_text(near);
    match text.replace('−', "-").parse::<f64>() {
        Ok(t) if (t - near).abs() > 1e-9 * near.abs().max(1.0) => format!("≈ {text}"),
        _ => text,
    }
}

/// 端のある閉じた区間
fn ends(s: &SetE) -> Option<(f64, f64)> {
    let SetE::Interval { lo, hi, .. } = s else { return None };
    let v = |e: &Expr| crate::views::setmath::number(e).map(|n| n.v).filter(|v| v.is_finite());
    Some((v(lo)?, v(hi)?)).filter(|(a, b)| a < b)
}

/// 区間の一様な元から
pub(super) fn from_set(row: &Row, s: &mut Scene, m: &super::read::Map, set: &SetE) -> Result<(), String> {
    let (a, b) = ends(set).ok_or("元の範囲は、端のある区間にしてください")?;
    let value = crate::expand::expand(&m.value, &sliders())?;
    draw(row, s, &value, &m.names[0], &Law::Even(a, b), true)
}

/// 絵。`even` は、元の側を一様と決めただけ（乱数の行でない）か
pub(super) fn draw(row: &Row, s: &mut Scene, g: &Expr, var: &str, law: &Law, even: bool) -> Result<(), String> {
    let params = sliders();
    let (a, b) = law.span().ok_or("元の側の分布の裾が長いので、元をすべては並べられません")?;
    let f = Folded::of(g, var, &params, a, b)?;
    let levels = f.levels();
    let (Some(&low), Some(&high)) = (levels.first(), levels.last()) else { return Err("値が 1 つだけなので、図は描きません".into()) };
    if low == high {
        return Err("値がどこでも同じなので、元は無限個あります".into());
    }
    let frame = Frame::of(row, 2);
    let (px, down) = (frame.px, -frame.step);
    let (x0, x1) = (row.view[0], row.view[1]);
    // 元の側の線
    let (l, r) = (a.max(x0), b.min(x1));
    if l < r {
        s.line(Layer::new(Role::Main, &[raised(row, l, down), raised(row, r, down)]).tone(1));
        s.labels.push(beside(row, raised(row, l, down), "元の側", px));
        s.point(Layer::new(Role::Main, &[raised(row, l, down), raised(row, r, down)]).tone(1));
    }
    // 個数と密度: 式の変わる値の間ごとに、端へ詰めた点で
    let tall = (row.view[if row.flat { 3 } else { 5 }] - row.view[if row.flat { 2 } else { 4 }]).abs();
    let (mut density, mut count): (Vec<P3>, Vec<P3>) = (Vec::new(), Vec::new());
    let mut ends = None;
    for w in levels.windows(2) {
        let (p, q) = (w[0].max(x0), w[1].min(x1));
        if p >= q {
            continue;
        }
        let n = f.sources(0.5 * (p + q), false).map_or(0, |v| v.len()) as f64;
        count.extend([raised(row, p, n), raised(row, q, n), BREAK]);
        ends = Some((q, n));
        const POINTS: usize = 160;
        for k in 0..=POINTS {
            let t = k as f64 / POINTS as f64;
            // 端で限りなく大きくなる所（1/√y）を、細かく
            let t = t * t * t * (10.0 - 15.0 * t + 6.0 * t * t);
            let y = p + (q - p) * t.clamp(1e-9, 1.0 - 1e-9);
            let v = law.at(&f, y);
            density.push(if v.is_finite() && v < 2.0 * tall { raised(row, y, v) } else { BREAK });
        }
        density.push(BREAK);
    }
    s.line(Layer::new(Role::Aux, &count).tone(2));
    s.line(Layer::new(Role::Main, &density));
    // 線の名前は、右の端に（行の凡例にすると、押したときに下の行が動く）
    if let Some((x, n)) = ends {
        let v = Some(law.at(&f, x - 1e-9 * (x1 - x0))).filter(|v| v.is_finite()).unwrap_or(0.0).min(tall);
        let gap = 20.0 * px;
        let v = if (v - n).abs() < gap { n - gap } else { v };
        s.labels.push(Label { at: raised(row, kept(row, x + 4.0 * px, 78.0, px), n - 8.0 * px), text: "来る点の個数".into(), role: Role::Aux });
        s.labels.push(Label { at: raised(row, kept(row, x + 4.0 * px, 26.0, px), v - 8.0 * px), text: "密度".into(), role: Role::Main });
    }
    // 選んだ y
    let first = 0.5 * (levels[0] + levels[1]);
    let y = row.settings.number(super::PLACE, first).clamp(low, high);
    let at = raised(row, y, 0.0);
    s.handles.push(InputPoint { at, write: [Write::Setting(super::PLACE.into()), Write::None, Write::None], within: Some([low, high]) });
    let below = f.below(y);
    let part: Vec<P3> = below.iter().filter(|p| p.1 > x0 && p.0 < x1).flat_map(|p| [raised(row, p.0.max(x0), down), raised(row, p.1.min(x1), down), BREAK]).collect();
    if !part.is_empty() {
        s.line(Layer::new(Role::Result, &part));
    }
    let share: f64 = below.iter().map(|p| law.share(p.0, p.1)).sum();
    let mut words = Vec::new();
    match f.sources(y, true) {
        None => words.push(format!("y = {} へ来る点は、区間 1 つ分（無限個）", short(y))),
        Some(v) => {
            for &x in &v {
                let from = raised(row, x, down);
                s.arrows.push(Arrow { role: Role::Result, tone: 0, from, to: at, tag: String::new() });
            }
            let names: Vec<(P3, String)> = v.iter().map(|x| (raised(row, *x, down), short(*x))).collect();
            named_under(row, s, &names, px);
            let dots: Vec<P3> = v.iter().map(|x| raised(row, *x, down)).collect();
            s.point(Layer::new(Role::Result, &dots));
            let list = v.iter().take(8).map(|x| short(*x)).collect::<Vec<_>>().join(", ");
            words.push(format!("y = {} ← {}（{} 個）", short(y), if v.is_empty() { "なし" } else { &list }, v.len()));
            let total = law.at(&f, y);
            words.push(if total.is_finite() { format!("密度 {}{}", short(total), if even { "（元が一様なとき）" } else { "" }) } else { "密度は限りなく大きい（傾き 0 の元が来る）".into() });
        }
    }
    words.push(format!("P(Y ≤ y) = 太い所の確率 {}", short(share)));
    let lump: f64 = f.flat.iter().filter(|p| (p.2 - y).abs() < 1e-12).map(|p| law.share(p.0, p.1)).sum();
    words.push(format!("P(Y = y) = {}", short(lump)));
    s.line(Layer::new(Role::Result, &ring(row, at, 11.0 * px).collect::<Vec<_>>()));
    stack(row, s, at, &words, px);
    Ok(())
}
