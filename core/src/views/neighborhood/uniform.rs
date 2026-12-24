//! 点によらない δ・N（文書 30 の DF3）。
//!
//! - 一様連続: 区間の点 $a$ ごとの使える最大の $\delta(a)$ を小さなグラフにし、その下限を探す。下限が正なら $x$ によらない δ があり、
//!   区間の 2 点の組を箱で覆って確かめる（$f(x+d)-f(x)$ の囲みと、平均値の定理 $d\,f'(\xi)$ の囲み）。0 に向かえば、どこで向かうか
//! - 一様収束: 点ごとの使える最小の $N(x)$ を小さなグラフにし、上限を探す。∞ に向かえば、どこで向かうか

use super::delta::{Reach, Search};
use super::range::{Range, Span, Way, Window};
use super::sequence::whole;
use super::{eps, how, trace, Aim};
use crate::expand::Expander;
use crate::limit::number_text;
use crate::parser::{BinOp, Expr};
use crate::scene::{Follow, Frames, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::views::measure::lebesgue::converge::{self, INDEX};
use crate::views::Row;

/// 見る区間（端は ±∞ でもよい）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::views) struct Domain {
    pub lo: f64,
    pub hi: f64,
    pub lo_open: bool,
    pub hi_open: bool,
}

impl Domain {
    /// 数直線の全部
    pub const LINE: Domain = Domain { lo: f64::NEG_INFINITY, hi: f64::INFINITY, lo_open: true, hi_open: true };

    /// 両方に入る所
    pub fn and(self, o: Domain) -> Domain {
        let (lo, lo_open) = if self.lo > o.lo { (self.lo, self.lo_open) } else if self.lo < o.lo { (o.lo, o.lo_open) } else { (o.lo, self.lo_open || o.lo_open) };
        let (hi, hi_open) = if self.hi < o.hi { (self.hi, self.hi_open) } else if self.hi > o.hi { (o.hi, o.hi_open) } else { (o.hi, self.hi_open || o.hi_open) };
        Domain { lo, hi, lo_open, hi_open }
    }

    /// 中の点 1 つ: `x` が入ればそれ、無ければ見える所の真ん中
    pub fn near(&self, x: f64, v: [f64; 6]) -> f64 {
        if self.has(x) && (v[0]..=v[1]).contains(&x) {
            return x;
        }
        let (lo, hi) = (self.lo.max(v[0]), self.hi.min(v[1]));
        if lo < hi { 0.5 * (lo + hi) } else if self.lo.is_finite() && self.hi.is_finite() { 0.5 * (self.lo + self.hi) } else if self.lo.is_finite() { self.lo + 1.0 } else { self.hi - 1.0 }
    }

    pub fn has(&self, x: f64) -> bool {
        (self.lo < x || !self.lo_open && self.lo == x) && (x < self.hi || !self.hi_open && self.hi == x)
    }

    /// 区間演算の箱を切る範囲（数直線の全部なら無し）
    pub(super) fn window(&self) -> Option<Window> {
        (*self != Domain::LINE).then_some(Window { lo: self.lo, hi: self.hi, open: [self.lo_open, self.hi_open] })
    }

    /// 近づく先からの離れ $t$ で見た [`Domain::window`]
    pub(super) fn away(&self, way: Way) -> Option<Window> {
        let w = self.window()?;
        let (a, b, open) = match way {
            Way::At(a, s) if s > 0.0 => (w.lo - a, w.hi - a, w.open),
            Way::At(a, _) => (a - w.hi, a - w.lo, [w.open[1], w.open[0]]),
            Way::Far(s) => {
                // x = ±1/t: 0 をまたぐ側は、どこまでも大きい t
                let (lo, hi, open) = if s > 0.0 { (w.lo, w.hi, w.open) } else { (-w.hi, -w.lo, [w.open[1], w.open[0]]) };
                if hi <= 0.0 {
                    return Some(Window { lo: 1.0, hi: 0.0, open: [true; 2] });
                }
                (1.0 / hi, if lo <= 0.0 { f64::INFINITY } else { 1.0 / lo }, [open[1], open[0]])
            }
        };
        Some(Window { lo: a, hi: b, open })
    }

    /// ⚙ の区間。`nbends` は左右の端の形 2 文字（c 閉・o 開・i 無限）。無ければ `usual`
    pub(super) fn read(row: &Row, usual: (f64, f64)) -> Result<Domain, String> {
        let ends: Vec<char> = row.settings.text("nbends").unwrap_or("cc").chars().collect();
        let [a, b] = ends.as_slice() else { return Err("区間の端の形が読めません".into()) };
        let lo = if *a == 'i' { f64::NEG_INFINITY } else { row.settings.number("nblo", usual.0) };
        let hi = if *b == 'i' { f64::INFINITY } else { row.settings.number("nbhi", usual.1) };
        if lo >= hi {
            return Err("区間の左の端は、右の端より小さくしてください".into());
        }
        Ok(Domain { lo, hi, lo_open: *a != 'c', hi_open: *b != 'c' })
    }

    /// 使った端を、行の設定に覚えさせる（図を動かしても、調べる区間は変わらない）
    pub(super) fn keep(&self, s: &mut Scene, usual: (f64, f64)) {
        for (key, v, d) in [("nblo", self.lo, usual.0), ("nbhi", self.hi, usual.1)] {
            s.keep.push((key.into(), if v.is_finite() { v } else { d }.to_string()));
        }
    }

    pub fn text(&self) -> String {
        let end = |v: f64| if v.is_infinite() { if v > 0.0 { "∞".into() } else { "−∞".into() } } else { number_text(v) };
        format!("{}{}, {}{}", if self.lo_open { "(" } else { "[" }, end(self.lo), end(self.hi), if self.hi_open { ")" } else { "]" })
    }

    /// 図に描く有限の範囲
    fn shown(&self, row: &Row) -> (f64, f64) {
        let wide = row.view[1] - row.view[0];
        let lo = if self.lo.is_finite() { self.lo } else { row.view[0].min(self.hi - wide) };
        let hi = if self.hi.is_finite() { self.hi } else { row.view[1].max(lo + wide) };
        (lo, hi)
    }

    /// 中の点（むらの無い並び。閉じた端も入る）
    fn grid(&self, row: &Row, n: usize) -> Vec<f64> {
        let (lo, hi) = self.shown(row);
        (0..=n).map(|k| lo + (hi - lo) * k as f64 / n as f64).filter(|x| !(self.lo_open && *x <= self.lo || self.hi_open && *x >= self.hi)).collect()
    }

    /// 端へ近づく点の並び（近づく順）と、向かう先の文
    fn approaches(&self, row: &Row) -> Vec<(Vec<f64>, String)> {
        let (lo, hi) = self.shown(row);
        let wide = hi - lo;
        let mut out = Vec::new();
        for (end, from, sign) in [(self.lo, lo, 1.0), (self.hi, hi, -1.0)] {
            if end.is_finite() {
                let xs = (2..STEPS).map(|k| end + sign * wide * 0.5f64.powi(k)).collect();
                out.push((xs, format!("x → {}{}", number_text(end), if sign > 0.0 { "⁺" } else { "⁻" })));
            } else {
                let xs = (0..STEPS).map(|k| from - sign * wide * 2f64.powi(k)).collect();
                out.push((xs, format!("x → {}∞", if sign > 0.0 { "−" } else { "" })));
            }
        }
        out
    }
}

/// 端へ近づく点の数（2 倍ずつ）
const STEPS: i32 = 22;

/// 正の値の並びが、0 に向かって減り続けているか
fn vanishing(v: &[f64]) -> bool {
    let v: Vec<f64> = v.iter().copied().filter(|v| !v.is_nan()).collect();
    let Some(tail) = v.len().checked_sub(9).map(|k| &v[k..]) else { return false };
    // 2 倍近づくごとに、いつも同じ割合より小さくなる（log で遅く減るものは言わない）
    tail.windows(2).all(|w| w[1] < 0.96 * w[0] || w[1] == 0.0) && tail[8] <= 0.72 * tail[0]
}

/// 谷（`better` が真になる向き）の近くを細かく探す
fn refine(at: &mut dyn FnMut(f64) -> f64, xs: &[f64], k: usize, sign: f64) -> (f64, f64) {
    let (mut lo, mut hi) = (xs[k.saturating_sub(1)], xs[(k + 1).min(xs.len() - 1)]);
    let mut best = (xs[k], at(xs[k]));
    for _ in 0..40 {
        let (p, q) = (lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo));
        let (u, v) = (at(p), at(q));
        for (x, y) in [(p, u), (q, v)] {
            if sign * y < sign * best.1 {
                best = (x, y);
            }
        }
        if sign * u <= sign * v { hi = q } else { lo = p }
    }
    best
}

/// 使える δ を決める所: 点 x と、そこでの最大の δ（0 に向かうなら、その途中の 1 つ）
#[derive(Debug, Clone, Copy)]
pub(in crate::views) struct Tightest {
    pub at: f64,
    pub delta: f64,
    /// 0 に向かって、x によらない δ が無いか
    pub none: bool,
}

/// 関数の行・∀・∃ の文の、$x$ によらない δ。`exact` なら、使える最大の δ をそのまま書く（文の行）
pub(in crate::views) fn continuity(row: &Row, s: &mut Scene, var: &str, body: &Expr, dom: &Domain, aim: &Aim, exact: bool) -> Result<Tightest, String> {
    let (eps, delta) = (aim.eps, aim.delta_name.as_str());
    let head = if aim.eps_name.is_empty() { format!("値の差 {}", number_text(eps)) } else { format!("{} = {}", aim.eps_name, number_text(eps)) };
    let plain = Range::plain(body, &[var], row.params)?;
    let (lo, hi) = dom.shown(row);
    let mut largest = |a: f64| -> f64 {
        let l = plain.direct(&[a]);
        if !l.is_finite() {
            return f64::NAN;
        }
        let band = aim.band(l);
        let mut least = f64::INFINITY;
        for (sign, room) in [(-1.0, a - dom.lo), (1.0, dom.hi - a)] {
            if room <= 0.0 {
                continue;
            }
            let Ok(f) = Range::toward(body, var, Way::At(a, sign), row.params) else { return f64::NAN };
            let search = Search { cap: room, fine: if row.coarse { (3, 60) } else { (4, 240) }, prove: false, ..Search::new(a, hi - lo, true) };
            least = least.min(match search.side(&f, &band, false).reach {
                Reach::All { .. } => f64::INFINITY,
                Reach::Upto { t, .. } => t,
                Reach::Nothing { .. } => 0.0,
            });
        }
        least
    };
    let xs = dom.grid(row, if row.coarse { 24 } else { 96 });
    let ys: Vec<f64> = xs.iter().map(|&x| largest(x)).collect();
    if ys.iter().all(|y| y.is_nan()) {
        return Err("選んだ区間に、f の定義される点がありません".into());
    }
    // 端へ近づくと 0 に向かうか
    let mut to_zero = None;
    let mut pair = None;
    for (at, name) in dom.approaches(row) {
        let ds: Vec<f64> = at.iter().map(|&x| largest(x)).collect();
        if vanishing(&ds) {
            to_zero = Some(name);
            // 例の 2 点は、見分けやすい大きさの所から
            let seen = |x: f64| (row.view[2]..=row.view[3]).contains(&plain.direct(&[x]));
            let close = |most: f64, inside: bool| at.iter().zip(&ds).find(|(x, d)| **d < most * (hi - lo) && (!inside || seen(**x))).map(|(x, d)| (*x, *d));
            pair = close(0.02, true).or_else(|| close(0.1, true)).or_else(|| close(0.02, false));
            break;
        }
    }
    // 途中の点で 0 に向かうか（跳びの近く）
    let k = (0..xs.len()).filter(|k| !ys[*k].is_nan()).min_by(|a, b| ys[*a].total_cmp(&ys[*b])).unwrap_or(0);
    let (mut worst, mut least) = (xs[k], ys[k]);
    if to_zero.is_none() && least.is_finite() {
        (worst, least) = refine(&mut largest, &xs, k, 1.0);
        if least <= 1e-6 * (hi - lo) {
            to_zero = Some(format!("x → {}", number_text(worst)));
            pair = Some((worst, least.max(1e-6 * (hi - lo))));
        }
    }
    let shown = |v: f64| if v.is_finite() { v } else { f64::NAN };
    let mut series = vec![Series { name: format!("{delta}(x)"), ys: ys.iter().map(|y| shown(*y)).collect() }];
    let where_ = dom.text();
    match &to_zero {
        Some(name) => {
            s.note(format!("{where_} では、{head} に x によらない {delta} がありません: 点ごとの最大の {delta} が、{name} で 0 に向かいます（数値で調べた範囲）"));
            if let Some((x, d)) = pair {
                let y = [x + d * (1.0 + 1e-6), x - d * (1.0 + 1e-6)].into_iter().find(|y| (plain.direct(&[*y]) - plain.direct(&[x])).abs() >= eps && dom.lo < *y && *y < dom.hi);
                if let Some(y) = y {
                    s.note(format!("例: {} と {} の差は {} しかないのに、値の差は {} 以上", digits(x, y), digits(y, x), number_text((x - y).abs()), if aim.eps_name.is_empty() { number_text(eps) } else { aim.eps_name.clone() }));
                    let marks: Vec<P3> = [x, y].iter().map(|x| row.place(&[*x, plain.direct(&[*x]), 0.0])).collect();
                    s.point(Layer::new(Role::Warn, &marks).named("近いのに、値が ε 以上離れた 2 点"));
                }
            }
        }
        None if least.is_infinite() => {
            s.note(format!("{where_} では、{head} にどんな {delta} でも使えます（どの 2 点の値の差も {} より小さい）", if aim.eps_name.is_empty() { "それ" } else { &aim.eps_name }));
        }
        None => {
            let sure = !row.coarse && pairs_stay(body, var, row, dom, eps, least * 0.999)?;
            series.push(Series { name: format!("x によらない {delta}"), ys: vec![least; xs.len()] });
            if exact {
                let sure = if sure { format!("{} まで、区間演算で確かめました", number_text(least * 0.999)) } else { how(false).into() };
                s.note(format!("{where_} では、{head} のとき、使える最大の {delta} = {}（{sure}）。いちばん狭いのは x = {} のまわり", number_text(least), number_text(worst)));
            } else {
                s.note(format!("{where_} では、x によらない {delta} = {} が使えます（{}）。いちばん狭いのは x = {} のまわり", number_text(least * 0.999), how(sure), number_text(worst)));
            }
        }
    }
    s.graphs.push(MiniSeries { title: format!("点ごとの、使える最大の {delta}（{head}）"), xs, series, log: [false, false], follow: Follow::None });
    let (at, small) = pair.unwrap_or((worst, least));
    Ok(Tightest { at, delta: small, none: to_zero.is_some() })
}

/// 近い 2 つの数を見分けられる桁で書いた文
fn digits(v: f64, other: f64) -> String {
    let gap = (v - other).abs().max(1e-300);
    let places = (1.0 - gap.log10().floor()).clamp(0.0, 15.0) as usize;
    format!("{v:.places$}").replace('-', "−")
}

/// 区間の 2 点 $x,\,x+d$（$0\le d\le\delta$）のどの組でも、値の差が ε より小さいと、区間演算で言えるか
fn pairs_stay(body: &Expr, var: &str, row: &Row, dom: &Domain, eps: f64, delta: f64) -> Result<bool, String> {
    let f = Range::plain(body, &[var], row.params)?;
    let slope = crate::diff::diff(body, var).ok().and_then(|d| Range::plain(&d, &[var], row.params).ok()).filter(|d| !d.blind);
    if f.blind {
        return Ok(false);
    }
    let mut stack = vec![([dom.lo, dom.hi], [0.0, delta])];
    let mut left = 40_000;
    while let Some((x, d)) = stack.pop() {
        let from = Span::new(x[0], x[1]);
        let to = Span::new((x[0] + d[0]).min(dom.hi), (x[1] + d[1]).min(dom.hi));
        let (u, v) = (f.over(&[from]), f.over(&[to]));
        let direct = v.sub(u);
        // 平均値の定理は、間の全部で微分できるときだけ
        let through = slope.as_ref().map(|g| g.over(&[Span::new(x[0], to.hi)])).filter(|g| g.full && f.over(&[Span::new(x[0], to.hi)]).full);
        let mut gap = through.map_or(direct, |g| direct.and(Span::new(d[0], d[1]).mul(g)));
        // 箱の真ん中の値と、2 つの向きの傾き f'(x+d) − f'(x)・f'(x+d) から（箱の幅の 2 乗で細くなる）
        if let (Some(g), true) = (&slope, x[0].is_finite() && x[1].is_finite()) {
            let end = Span::new(x[0] + d[0], x[1] + d[1]);
            let (a, b) = (g.over(&[from]), g.over(&[end]));
            if a.full && b.full && u.full && f.over(&[end]).full {
                let (xc, dc) = (0.5 * (x[0] + x[1]), 0.5 * (d[0] + d[1]));
                let around = |c: f64, w: [f64; 2]| Span::new(w[0], w[1]).sub(Span::point(c));
                let center = f.over(&[Span::point(xc).add(Span::point(dc))]).sub(f.over(&[Span::point(xc)]));
                gap = gap.and(center.add(b.sub(a).mul(around(xc, x))).add(b.mul(around(dc, d))));
            }
        }
        if u.is_empty() || v.is_empty() || (-eps < gap.lo && gap.hi < eps) {
            continue;
        }
        left -= 1;
        if left == 0 {
            return Ok(false);
        }
        // 幅の大きいほうを割る（無限の区間は、有限の所と残りに）
        let mid = match (x[0].is_finite(), x[1].is_finite()) {
            (true, true) => 0.5 * (x[0] + x[1]),
            (true, false) => if x[0] < 1.0 { x[0].abs() + 1.0 } else { 2.0 * x[0] },
            (false, true) => if x[1] > -1.0 { -x[1].abs() - 1.0 } else { 2.0 * x[1] },
            (false, false) => 0.0,
        };
        if mid.abs() > 1e30 {
            return Ok(false);
        }
        if x[1] - x[0] >= d[1] - d[0] {
            stack.extend([([x[0], mid], d), ([mid, x[1]], d)]);
        } else {
            let m = 0.5 * (d[0] + d[1]);
            if m - d[0] < 1e-7 * delta {
                return Ok(false);
            }
            stack.extend([(x, [d[0], m]), (x, [m, d[1]])]);
        }
    }
    Ok(true)
}

// ---------------------------------------------------------------------------
// 関数の列
// ---------------------------------------------------------------------------

/// 関数の列の収束の行か（番号だけの列・ほかの形は違う）
pub(super) fn is_family(row: &Row) -> bool {
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    crate::expand::isolated(|| matches!(converge::read(row, &mut x), Ok(Some(_))))
}

/// 行に書いた x の範囲（無ければ表示範囲）
fn written(row: &Row) -> (f64, f64) {
    let inner = ["@tends(", "@unif("].iter().find_map(|h| row.source.strip_prefix(h)).and_then(|t| t.strip_suffix(')'));
    let args = inner.and_then(|t| crate::views::split_outside(t, ',')).unwrap_or_default();
    if let [_, _, _, a, b] = args.as_slice() {
        if let (Ok(a), Ok(b)) = (row.number(&a.text, "範囲"), row.number(&b.text, "範囲")) {
            return (a, b);
        }
    }
    (row.view[0], row.view[1])
}

/// ▶ の番号
const PLAYED: [u32; 16] = [1, 2, 3, 4, 5, 6, 8, 10, 14, 20, 30, 50, 100, 200, 500, 1000];
/// 1 つずつ見る番号の数と、飛び飛びに見るいちばん遠い番号（これより先でも外れるなら、N は ∞ とみる）
const DENSE: u32 = 1 << 10;
const FAR: f64 = 1e12;

/// 関数の列の、点ごとの N と、x によらない N
pub(super) fn family(row: &Row) -> Result<Scene, String> {
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let run = converge::read(row, &mut x)?.ok_or("関数の列の収束の行で使えます")?;
    let minus = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    let (f, goal) = (x.scalar(&run.f)?, x.scalar(&run.goal)?);
    row.compile(&f, &[INDEX, "x"])?;
    row.compile(&goal, &["x"])?;
    let gap = minus(&f, &goal);
    let diff = Range::plain(&gap, &[INDEX, "x"], row.params)?;
    let (line, limit) = (Range::plain(&f, &[INDEX, "x"], row.params)?, Range::plain(&goal, &["x"], row.params)?);
    let eps = eps(row);
    let dom = Domain::read(row, written(row))?;
    // 見る番号
    let mut ns: Vec<f64> = (1..=DENSE).map(f64::from).collect();
    let mut at = f64::from(DENSE);
    while at < FAR {
        ns.extend((1..=4).map(|k| at.floor() + f64::from(k)));
        at *= if row.coarse { 1.5 } else { 1.189 };
    }
    let mut out = vec![0.0; ns.len()];
    let mut least = |x: f64| -> f64 {
        let col = vec![x; ns.len()];
        diff.value.eval_batch_real(&[&ns, &col], &mut out);
        let bad = |v: f64| !v.is_nan() && v.abs() >= eps;
        if out.iter().all(|v| v.is_nan()) {
            return f64::NAN;
        }
        let Some(k) = out.iter().rposition(|v| bad(*v)) else { return 1.0 };
        if ns[k] > FAR / 16.0 {
            return f64::INFINITY;
        }
        let (mut lo, mut hi) = (ns[k], ns[k + 1]);
        while hi - lo > 1.0 {
            let mid = (0.5 * (lo + hi)).floor();
            if bad(diff.direct(&[mid, x])) { lo = mid } else { hi = mid }
        }
        lo + 1.0
    };
    let xs = dom.grid(row, if row.coarse { 60 } else { 240 });
    let ys: Vec<f64> = xs.iter().map(|&x| least(x)).collect();
    if ys.iter().all(|y| y.is_nan()) {
        return Err("選んだ区間に、f_n の定義される点がありません".into());
    }
    let mut s = Scene::default();
    dom.keep(&mut s, written(row));
    let place = dom.text();
    // 点ごとの収束もしない所
    let stuck = xs.iter().zip(&ys).find(|(_, y)| y.is_infinite()).map(|(x, _)| *x);
    // 上限が ∞ に向かう所: 端へ・いちばん大きい所のまわりへ・0 と 1 へ
    let mut trouble = None;
    if stuck.is_none() {
        let k = (0..xs.len()).filter(|k| !ys[*k].is_nan()).max_by(|a, b| ys[*a].total_cmp(&ys[*b])).unwrap_or(0);
        let mut ways = dom.approaches(row);
        for c in [xs[k], 0.0] {
            let near = |sign: f64| -> Vec<f64> { (3..STEPS).map(|j| c + sign * (xs[xs.len() - 1] - xs[0]) * 0.5f64.powi(j)).filter(|x| dom.lo < *x && *x < dom.hi).collect() };
            if dom.lo < c && c < dom.hi {
                ways.extend([1.0, -1.0].map(|d| (near(d), format!("x → {}", number_text(c)))));
            }
        }
        for (at, name) in ways {
            let small: Vec<f64> = at.iter().map(|&x| 1.0 / least(x)).collect();
            if vanishing(&small) {
                trouble = Some((name, at, small));
                break;
            }
        }
    }
    let k = (0..xs.len()).filter(|k| ys[*k].is_finite()).max_by(|a, b| ys[*a].total_cmp(&ys[*b])).unwrap_or(0);
    let mut series = vec![Series { name: "N(x)".into(), ys: ys.iter().map(|y| if y.is_finite() { *y } else { f64::NAN }).collect() }];
    let mut common = None;
    match (stuck, &trouble) {
        (Some(x), _) => s.note(format!("x = {} では、どんな N でも外れます（各点の収束もしません。n = {} まで調べました）", number_text(x), crate::sci2(FAR))),
        (None, Some((name, _, _))) => {
            s.note(format!("{place} では、ε = {} に x によらない N がありません: 点ごとの N が、{name} で ∞ に向かいます（数値で調べた範囲）", number_text(eps)));
        }
        (None, None) => {
            let (_, mut top) = refine(&mut least, &xs, k, -1.0);
            // 並べた x の間でだけ外れる番号（sin 4x / 4 の山など）: その先の番号ごとに、差のいちばん大きい所を探し直す
            let mut n = top;
            while n <= top + 40.0 {
                let gap = |x: f64| -diff.direct(&[n, x]).abs();
                let v: Vec<f64> = xs.iter().map(|&x| gap(x)).collect();
                let mut order: Vec<usize> = (0..v.len()).filter(|k| !v[*k].is_nan()).collect();
                order.sort_by(|a, b| v[*a].total_cmp(&v[*b]));
                if order.iter().take(4).any(|&k| -refine(&mut |x| gap(x), &xs, k, 1.0).1 >= eps * (1.0 - 1e-12)) {
                    top = n + 1.0;
                }
                n += 1.0;
            }
            let sure = !row.coarse && stays(&gap, row, &dom, eps, top)?;
            common = Some(top);
            series.push(Series { name: "x によらない N".into(), ys: vec![top; xs.len()] });
            s.note(format!("{place} では、ε = {} に x によらない N = {} が使えます（{}）", number_text(eps), whole(top), how(sure)));
        }
    }
    let tall = ys.iter().copied().filter(|y| y.is_finite()).fold(1.0, f64::max) > 50.0;
    s.graphs.push(MiniSeries { title: format!("点ごとの、使える最小の N（ε = {}）", number_text(eps)), xs: xs.clone(), series, log: [false, tall], follow: Follow::None });
    picture(row, &mut s, &dom, &line, &limit, eps, common);
    Ok(s)
}

/// 番号 `n` から先の全部の番号・区間の全部の x で、差が ε より小さいと、区間演算で言えるか
fn stays(gap: &Expr, row: &Row, dom: &Domain, eps: f64, n: f64) -> Result<bool, String> {
    let turned = gap.substitute(&|v| (v == INDEX).then(|| Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(Expr::Var("#s".into())))));
    let f = Range::plain(&turned, &["#s", "x"], row.params)?;
    if f.blind || !dom.lo.is_finite() || !dom.hi.is_finite() {
        return Ok(false);
    }
    let mut stack = vec![([0.0, 1.0 / n], [dom.lo, dom.hi])];
    let mut left = 40_000;
    while let Some((t, x)) = stack.pop() {
        let v = f.over(&[Span::new(t[0], t[1]), Span::new(x[0], x[1])]);
        if v.is_empty() || (-eps < v.lo && v.hi < eps) {
            continue;
        }
        left -= 1;
        if left == 0 {
            return Ok(false);
        }
        if (t[1] - t[0]) * n >= (x[1] - x[0]) / (dom.hi - dom.lo) {
            let m = 0.5 * (t[0] + t[1]);
            stack.extend([([m, t[1]], x), ([t[0], m], x)]);
        } else {
            let m = 0.5 * (x[0] + x[1]);
            stack.extend([(t, [x[0], m]), (t, [m, x[1]])]);
        }
    }
    Ok(true)
}

/// 行き先のまわりの帯と、番号を進める ▶ の f_n
fn picture(row: &Row, s: &mut Scene, dom: &Domain, line: &Range, limit: &Range, eps: f64, common: Option<f64>) {
    let v = row.view;
    let (lo, hi) = dom.shown(row);
    let (lo, hi) = (lo.max(v[0]), hi.min(v[1]));
    if lo >= hi {
        return;
    }
    let n = if row.coarse { 200 } else { 600 };
    let xs: Vec<f64> = (0..=n).map(|k| lo + (hi - lo) * f64::from(k) / f64::from(n)).collect();
    let mut goal = vec![0.0; xs.len()];
    limit.value.eval_batch_real(&[&xs], &mut goal);
    let far = 3.0 * (v[3] - v[2]);
    let clip = |y: f64| y.clamp(v[2] - far, v[3] + far);
    // 帯（行き先の跳びでは切る）
    let mut quads: Vec<P3> = Vec::new();
    for (x, g) in xs.windows(2).zip(goal.windows(2)) {
        if g[0].is_finite() && g[1].is_finite() && (g[0] - g[1]).abs() < 0.05 * (v[3] - v[2]) {
            let p = |k: usize, d: f64| row.place(&[x[k], clip(g[k] + d), 0.0]);
            quads.extend([p(0, -eps), p(1, -eps), p(1, eps), p(0, -eps), p(1, eps), p(0, eps)]);
        }
    }
    s.fill(Layer::new(Role::Aux, &quads).tone(super::BAND).named("|y − f(x)| < ε"));
    s.line(Layer::new(Role::Aux, &trace(row, limit, lo, hi)).tone(super::BAND).named("行き先 f"));
    // ▶: 番号ごとの曲線（点の数は同じ）。帯から外れる所は、別の色の線
    let (mut all, mut wrong) = (Vec::new(), Vec::new());
    let mut texts = Vec::new();
    for m in PLAYED {
        let mut ys = vec![0.0; xs.len()];
        line.value.eval_batch_real(&[&vec![f64::from(m); xs.len()], &xs], &mut ys);
        let bad = |k: usize| ys[k].is_finite() && goal[k].is_finite() && (ys[k] - goal[k]).abs() >= eps;
        for k in 0..xs.len() {
            let p = if ys[k].is_finite() { row.place(&[xs[k], clip(ys[k]), 0.0]) } else { BREAK };
            all.extend(p);
            wrong.extend(if bad(k) { p } else { BREAK });
        }
        let state = match common {
            Some(c) if f64::from(m) >= c => "全部、帯の中（ここから先はずっと）",
            _ if (0..xs.len()).any(bad) => "帯から外れる x がある",
            _ => "見える所では帯の中",
        };
        texts.push(format!("n = {m}: {state}"));
    }
    let size = 3 * xs.len();
    let first = |v: &[f64]| Layer { points: v[..size].to_vec(), ..Default::default() };
    let a = s.line(Layer { role: Role::Main, ..first(&all) }.named("f_n"));
    let b = s.line(Layer { role: Role::Warn, ..first(&wrong) }.named("帯から外れる所"));
    let track = |k: usize, data: Vec<f64>| Track { target: Target::Lines(k), part: Part::All, data };
    s.frames = Some(Frames { name: "n".into(), times: PLAYED.iter().map(|n| f64::from(*n)).collect(), at: 0, tracks: vec![track(a, all), track(b, wrong)], texts });
}
