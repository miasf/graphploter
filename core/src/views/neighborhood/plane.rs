//! 2 変数の ε と δ（文書 30 の DF3）: 使える最大の円板 $\sqrt{(x-a)^2+(y-b)^2}<\delta$。
//!
//! 点のまわりの円を、近い所から順に見て、帯から外れる点のある円を探す。向きは等間隔のほかに、軸と斜め 45° の近くを倍々に細かく見る
//! （$\frac{x^2y}{x^4+y^2}$ のように、軸にはりつく道でだけ外れる式のため）。確かめは、極座標の箱の区間演算で。

use super::delta::{Band, State};
use super::range::{Polar, Range, Span};
use super::{band, chosen, how};
use crate::limit::number_text;
use crate::parser::Expr;
use crate::scene::{Layer, Role, Scene, BREAK, P3};
use crate::views::Row;
use std::f64::consts::{FRAC_PI_4, TAU};

/// 極座標 $(a+r\cos\theta,\,b+r\sin\theta)$ での値
struct Disc {
    a: f64,
    b: f64,
    f: Range,
    /// 有理式なら、r を約した形
    polar: Option<Polar>,
}

impl Disc {
    fn over(&self, r: Span, c: Span, s: Span) -> Span {
        let direct = self.f.over(&[Span::point(self.a).add(r.mul(c)), Span::point(self.b).add(r.mul(s))]);
        match &self.polar {
            Some(p) => direct.and(p.over(r, c, s)),
            None => direct,
        }
    }

    fn point(&self, r: f64, th: f64) -> Span {
        let unit = |v: f64| Span::new(v - 1e-16, v + 1e-16);
        self.over(Span::point(r), unit(th.cos()), unit(th.sin()))
    }

    fn xy(&self, r: f64, th: f64) -> [f64; 2] {
        [self.a + r * th.cos(), self.b + r * th.sin()]
    }
}

/// 使える最大の半径
#[derive(Debug, Clone, PartialEq)]
enum Radius {
    All,
    Upto { r: f64, proven: bool },
    Nothing { seen: f64 },
}

struct Circles<'a> {
    disc: &'a Disc,
    band: &'a Band,
    angles: Vec<f64>,
    size: f64,
    /// 帯の端にちょうど届くように見えて、外れるか決められない点のある、いちばん小さい円
    edge: std::cell::Cell<f64>,
}

impl Circles<'_> {
    /// 円の上の、外れる向き（倍精度の値で見つけて、囲みで確かめる）
    fn bad(&self, r: f64) -> Option<f64> {
        let (xs, ys): (Vec<f64>, Vec<f64>) = self.angles.iter().map(|&t| self.disc.xy(r, t).into()).unzip();
        let mut v = vec![0.0; xs.len()];
        self.disc.f.value.eval_batch_real(&[&xs, &ys], &mut v);
        // 帯からの離れ（正なら外）
        let over = |v: f64| if v.is_nan() { f64::NEG_INFINITY } else { (v - self.band.hi).max(self.band.lo - v) };
        let sure = |t: f64| match self.disc.f.blind {
            true => r > 1e-6 * self.size,
            false => self.band.judge(self.disc.point(r, t)) == State::Out,
        };
        let mut order: Vec<usize> = (0..v.len()).collect();
        order.sort_by(|a, b| over(v[*b]).total_cmp(&over(v[*a])));
        if let Some(&k) = order.iter().take(8).find(|k| over(v[**k]) >= 0.0 && sure(self.angles[**k])) {
            return Some(self.angles[k]);
        }
        // いちばん外れそうな向きの近くを、細かく
        for &k in order.iter().take(3) {
            let n = self.angles.len();
            let (mut lo, mut hi) = (if k == 0 { self.angles[n - 1] - TAU } else { self.angles[k - 1] }, if k + 1 == n { self.angles[0] + TAU } else { self.angles[k + 1] });
            let at = |t: f64| over(self.disc.f.direct(&self.disc.xy(r, t)));
            for _ in 0..40 {
                let (p, q) = (lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo));
                if at(p) >= at(q) { hi = q } else { lo = p }
            }
            let t = 0.5 * (lo + hi);
            if at(t) >= 0.0 && sure(t) {
                return Some(t);
            }
            if at(t).abs() <= 1e-9 * (1.0 + self.band.lo.abs().min(self.band.hi.abs())) {
                self.edge.set(self.edge.get().min(r));
            }
        }
        None
    }

    fn search(&self, coarse: bool) -> (Radius, Vec<(f64, f64)>) {
        let floor = (1e-12 * self.disc.a.abs().max(self.disc.b.abs())).max(1e-9 * self.size);
        let mut rs = Vec::new();
        let mut r = floor;
        while r < 1e3 * self.size {
            rs.push(r);
            r *= if coarse { 2.0 } else { std::f64::consts::SQRT_2 };
        }
        let n = if coarse { 24 } else { 120 };
        rs.extend((0..n).map(|k| self.size * (f64::from(k) + 0.382) / f64::from(n)));
        rs.sort_by(f64::total_cmp);
        let bad: Vec<(f64, f64)> = rs.iter().filter_map(|&r| self.bad(r).map(|t| (r, t))).collect();
        let Some(&(first, _)) = bad.first() else { return (Radius::All, bad) };
        if first < 1e-6 * self.size {
            return (Radius::Nothing { seen: first }, bad);
        }
        let mut good = rs.iter().rev().find(|r| **r < first).copied().unwrap_or(0.0);
        let mut out = first;
        for _ in 0..50 {
            let mid = 0.5 * (good + out);
            if self.bad(mid).is_some() { out = mid } else { good = mid }
        }
        let proven = !coarse && [1e-6, 1e-4, 1e-3].iter().any(|back| self.covered(out * (1.0 - back)));
        (Radius::Upto { r: out, proven }, bad)
    }

    /// 半径 r の円板の全部が帯の中か（極座標の箱で）
    fn covered(&self, r: f64) -> bool {
        if self.disc.f.blind {
            return false;
        }
        let mut stack: Vec<([f64; 2], [f64; 2])> = (0..8).map(|k| ([0.0, r], [FRAC_PI_4 * f64::from(k), FRAC_PI_4 * f64::from(k + 1)])).collect();
        let mut left = 60_000;
        while let Some((rr, th)) = stack.pop() {
            // 45° ごとの組の中では、cos も sin も単調
            let ends = |f: fn(f64) -> f64| {
                let (a, b) = (f(th[0]), f(th[1]));
                Span::new(a.min(b) - 1e-15, a.max(b) + 1e-15)
            };
            match self.band.judge(self.disc.over(Span::new(rr[0], rr[1]), ends(f64::cos), ends(f64::sin))) {
                State::In | State::Undefined => continue,
                State::Out => return false,
                State::Unknown => {}
            }
            left -= 1;
            if left == 0 || th[1] - th[0] < 1e-9 {
                return false;
            }
            // 向きの幅と、半径の幅の割合の、大きいほうを割る
            if th[1] - th[0] >= (rr[1] - rr[0]) / rr[1] {
                let m = 0.5 * (th[0] + th[1]);
                stack.extend([(rr, [th[0], m]), (rr, [m, th[1]])]);
            } else {
                let m = 0.5 * (rr[0] + rr[1]);
                stack.extend([([rr[0], m], th), ([m, rr[1]], th)]);
            }
        }
        true
    }
}

/// 2 変数の絵。`l` は極限の値（無ければ試す値）か f(a, b)
pub(super) fn scene(row: &Row, body: &Expr, vars: [String; 2], at: [f64; 2], l: Option<f64>, exists: bool) -> Result<Scene, String> {
    let names = [vars[0].as_str(), vars[1].as_str()];
    row.compile(body, &names)?;
    let own = row.settings.text("nbval").and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| !v.is_nan());
    let l = own.or(l).unwrap_or(0.0);
    let band = band(row, l);
    let disc = Disc { a: at[0], b: at[1], f: Range::plain(body, &names, row.params)?, polar: Polar::of(body, &vars, at, row.params) };
    let v = row.view;
    let size = (v[1] - v[0]).min(v[3] - v[2]);
    // 等間隔（切りのよい向きも入る）と、軸・斜めの近くの倍々に細かい向き
    let even = if row.coarse { 48 } else { 144 };
    let mut angles: Vec<f64> = (0..even).map(|k| TAU * f64::from(k) / f64::from(even)).collect();
    for k in 0..8 {
        let axis = FRAC_PI_4 * f64::from(k);
        let mut d = 0.04;
        while d > 1e-10 {
            angles.extend([(axis + d).rem_euclid(TAU), (axis - d).rem_euclid(TAU)]);
            d *= if row.coarse { 0.25 } else { 0.5 };
        }
    }
    angles.sort_by(f64::total_cmp);
    let circles = Circles { disc: &disc, band: &band, angles, size, edge: std::cell::Cell::new(f64::INFINITY) };
    let (answer, bad) = circles.search(row.coarse);
    let touching = match answer {
        Radius::All => circles.edge.get().is_finite(),
        Radius::Upto { r, proven } => !proven && circles.edge.get() < 0.999 * r,
        Radius::Nothing { .. } => false,
    };
    let mut s = Scene::default();
    // 3D では、帯の下と上の高さに円を 2 つ
    let base = if row.flat { vec![0.0] } else { [band.lo, band.hi].into_iter().filter(|z| z.is_finite()).collect() };
    let height = |x: f64, y: f64| if row.flat { 0.0 } else { disc.f.direct(&[x, y]) };
    let head = chosen(row, l);
    if row.flat {
        inside(row, &mut s, &disc, &band);
    }
    let mark = |s: &mut Scene, list: &[(f64, f64)], role: Role, name: &str| {
        let all: Vec<P3> = list.iter().map(|(r, t)| disc.xy(*r, *t)).map(|[x, y]| row.place(&[x, y, height(x, y)])).filter(|p| p[2].is_finite()).collect();
        if !all.is_empty() {
            s.point(Layer::new(role, &all).named(name));
        }
    };
    match answer {
        _ if touching => s.note(format!("{head} のとき、帯の端にちょうど届くように見える点があり、使える δ は数値では決められません（ε を少し変えると決まります）")),
        Radius::All => s.note(format!("{head} のとき、どんな δ でも使えます（調べた点では全部、帯の中。{}）", how(false))),
        Radius::Upto { r, proven } => {
            let mut ring = Vec::new();
            let mut fan = Vec::new();
            let arc: Vec<[f64; 2]> = (0..=128).map(|k| disc.xy(r, TAU * f64::from(k) / 128.0)).collect();
            for z in &base {
                ring.extend(arc.iter().map(|[x, y]| row.place(&[*x, *y, *z])));
                ring.push(BREAK);
                for w in arc.windows(2) {
                    fan.extend([row.place(&[at[0], at[1], *z]), row.place(&[w[0][0], w[0][1], *z]), row.place(&[w[1][0], w[1][1], *z])]);
                }
            }
            if let ([lo, hi], false) = (base.as_slice(), row.flat) {
                for [x, y] in arc.iter().step_by(16) {
                    ring.extend([row.place(&[*x, *y, *lo]), row.place(&[*x, *y, *hi]), BREAK]);
                }
            }
            s.fill(Layer::new(Role::Aux, &fan).tone(super::REACH).sheets(base.len()));
            s.line(Layer::new(Role::Result, &ring).tone(super::REACH).named("使える最大の円板"));
            if let Some(t) = circles.bad(r * (1.0 + 1e-9)).or_else(|| circles.bad(r * (1.0 + 1e-6))) {
                mark(&mut s, &[(r, t)], Role::Result, "δ を決める点");
            }
            s.note(format!("{head} のとき、使える最大の δ = {}（{}）", number_text(r), how(proven)));
        }
        Radius::Nothing { seen } => {
            let near: Vec<(f64, f64)> = (0..10)
                .filter_map(|k| {
                    let want = 0.4 * size * 0.5f64.powi(k);
                    bad.iter().copied().min_by(|p, q| (p.0 / want).ln().abs().total_cmp(&(q.0 / want).ln().abs())).filter(|p| (p.0 / want).ln().abs() < 0.4)
                })
                .collect();
            mark(&mut s, &near, Role::Warn, "どんな δ でも残る、外れる点");
            let example = near.last().map_or(String::new(), |(r, t)| {
                let [x, y] = disc.xy(*r, *t);
                format!("。例: ({}, {}) で {}", number_text(x), number_text(y), number_text(disc.f.direct(&[x, y])))
            });
            s.note(format!("{head} のとき、どんな δ でも外れます{example}（点からの距離 {} まで調べました）", crate::sci2(seen)));
        }
    }
    // 自分で選んだ δ の円板（issue 127）: 使えるか、外れるなら外れる点
    if let Some(r) = row.settings.text("nbdel").and_then(|t| t.trim().parse::<f64>().ok()).filter(|r| *r > 0.0 && r.is_finite()) {
        let mut ring: Vec<P3> = Vec::new();
        for z in &base {
            ring.extend((0..=128).map(|k| disc.xy(r, TAU * f64::from(k) / 128.0)).map(|[x, y]| row.place(&[x, y, *z])));
            ring.push(BREAK);
        }
        s.line(Layer::new(Role::Main, &ring).named("選んだ δ の円板"));
        // 円板の中（縁は含まない）で外れる、いちばん近い所
        let out = bad.iter().copied().filter(|(q, _)| *q < r).min_by(|p, q| p.0.total_cmp(&q.0)).or_else(|| circles.bad(r * (1.0 - 1e-6)).map(|t| (r * (1.0 - 1e-6), t)));
        let text = number_text(r);
        let edge = matches!(answer, Radius::Upto { r: most, .. } if r <= most * (1.0 + 1e-9));
        let says = match out.filter(|_| !edge) {
            Some((q, t)) => {
                mark(&mut s, &[(q, t)], Role::Warn, "選んだ δ で外れる点");
                let [x, y] = disc.xy(q, t);
                format!("選んだ δ = {text} は大きすぎます: ({}, {}) は円板の中なのに、値が {}", number_text(x), number_text(y), number_text(disc.f.direct(&[x, y])))
            }
            None if touching => format!("選んだ δ = {text}: 外れる点は見つかりません（帯の端にちょうど届くように見える点があり、決められません）"),
            None => format!("選んだ δ = {text} は使えます（{}）", how(!row.coarse && circles.covered(r * (1.0 - 1e-6)))),
        };
        s.note(says);
    }
    if l.is_finite() {
        s.point(Layer::new(if exists { Role::Closed } else { Role::Open }, &[row.place(&[at[0], at[1], if row.flat { 0.0 } else { l }])]));
    }
    s.note(if exists || own.is_some() { format!("L = {}", number_text(l)) } else { format!("極限が無いので、L = {} で試しています（⚙ で変えられます）", number_text(l)) });
    Ok(s)
}

/// 帯に入る (x, y) の全部を、升で塗る
fn inside(row: &Row, s: &mut Scene, disc: &Disc, band: &Band) {
    let v = row.view;
    let (w, h) = if row.coarse { (80, 80) } else { (240, 240) };
    let (dx, dy) = ((v[1] - v[0]) / w as f64, (v[3] - v[2]) / h as f64);
    let mut quads = Vec::new();
    let xs: Vec<f64> = (0..w).map(|i| v[0] + (i as f64 + 0.5) * dx).collect();
    let mut out = vec![0.0; w];
    for j in 0..h {
        let y = v[2] + (j as f64 + 0.5) * dy;
        disc.f.value.eval_batch_real(&[&xs, &vec![y; w]], &mut out);
        // 帯の境目の横の位置（升の間を 2 分法で。動かしている間は升の境目のまま）
        let edge = |i: usize| {
            if row.coarse || i == 0 || i == w {
                return v[0] + i as f64 * dx;
            }
            let (mut a, mut b) = (xs[i - 1], xs[i]);
            let first = band.has(out[i - 1]);
            for _ in 0..10 {
                let m = 0.5 * (a + b);
                if band.has(disc.f.direct(&[m, y])) == first { a = m } else { b = m }
            }
            0.5 * (a + b)
        };
        // 続く升は 1 つの帯にまとめる
        let mut from = None;
        for i in 0..=w {
            let on = i < w && band.has(out[i]);
            match (on, from) {
                (true, None) => from = Some(i),
                (false, Some(a)) => {
                    super::rectangle(row, &mut quads, [edge(a), edge(i), v[2] + j as f64 * dy, v[2] + (j + 1) as f64 * dy]);
                    from = None;
                }
                _ => {}
            }
        }
    }
    if !quads.is_empty() {
        s.fill(Layer::new(Role::Aux, &quads).tone(super::INSIDE).named("帯に入る (x, y) の全部"));
    }
}
