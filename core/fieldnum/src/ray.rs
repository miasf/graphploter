//! 1 本の視線の上の値のまとめ（体積の図の奥行きの読み方。`core/src/views/ray_depth.rs` が式を渡す）: 合計・一番大きい値とその場所の全部・重心・値のある間。
//!
//! # 求め方
//!
//! 区間を等分し、15 点のガウス・クロンロッドで足す。誤差の大きい区間・値のある所とない所が混ざる区間・符号の変わる区間は分ける
//! （境目と零点は二分法で詰めて、ちょうどそこで分ける）。さらに、区間演算で「点の値より大きい所が隠れているかもしれない」区間も分けるので、
//! 点と点の間に落ちる薄い殻も見つかる。

// 15 点のガウス・クロンロッドの点と重み（`core/src/quad.rs` と同じ）
const XGK: [f64; 8] = [
    0.991_455_371_120_812_6,
    0.949_107_912_342_758_5,
    0.864_864_423_359_769_1,
    0.741_531_185_599_394_4,
    0.586_087_235_467_691_1,
    0.405_845_151_377_397_2,
    0.207_784_955_007_898_5,
    0.0,
];
const WGK: [f64; 8] = [
    0.022_935_322_010_529_22,
    0.063_092_092_629_978_55,
    0.104_790_010_322_250_18,
    0.140_653_259_715_525_92,
    0.169_004_726_639_267_9,
    0.190_350_578_064_785_4,
    0.204_432_940_075_298_9,
    0.209_482_141_084_727_83,
];
const WG: [f64; 4] = [0.129_484_966_168_869_7, 0.279_705_391_489_276_7, 0.381_830_050_505_118_9, 0.417_959_183_673_469_4];

/// 視線の上の値を計算する口
pub struct Line<'a> {
    /// 位置の列での値。範囲の外・定義されない所は NaN
    pub values: &'a dyn Fn(&[f64]) -> Vec<f64>,
    /// 区間の上の値の限り。使えない式なら None
    pub hull: Option<&'a dyn Fn(f64, f64) -> Hull>,
}

/// 区間の上の値の限り
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Hull {
    /// 値のある所が無い
    Empty,
    /// 値のある所での下と上。whole なら、どこでも値がある
    Known { lo: f64, hi: f64, whole: bool },
}

/// 一番大きい値の区間分けをやめる幅（視線の長さに対する割合）
const TINY: f64 = 1e-14;
/// 等分する数（区間演算が使えるとき・使えないとき）
const CELLS: [usize; 2] = [256, 2048];
/// 区間を分ける回数の限り（誤差のため・隠れた山のため）
const SPLITS: [usize; 2] = [200_000, 60_000];
/// 隠れているかもしれない山を、見つかった値の大きさのこの割合までは許す
const HIDDEN: f64 = 0.25;

/// 正の部分か負の部分
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Part {
    pub mass: f64,
    pub moment: f64,
}

impl Part {
    pub fn center(&self) -> Option<f64> {
        (self.mass > 0.0).then(|| self.moment / self.mass)
    }
}

/// 視線の上の値のまとめ（位置は $s$）
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub total: Option<f64>,
    pub error: f64,
    pub trouble: &'static str,
    pub max: Option<(f64, Vec<(f64, f64)>)>,
    pub unbounded: bool,
    pub plus: Part,
    pub minus: Part,
    pub pieces: Vec<(f64, f64)>,
    pub sure: bool,
    pub samples: Vec<(f64, f64)>,
}

/// 区間 1 つと、その中の 15 点の値
struct Panel {
    a: f64,
    b: f64,
    at: [f64; 15],
    v: [f64; 15],
}

/// 15 点の並び（小さい順）の、標準の位置 −1〜1
fn node(j: usize) -> f64 {
    if j < 7 { -XGK[j] } else { XGK[14 - j] }
}

impl Panel {
    /// 積分・誤差の見積もり・∫|f|・∫ s f
    fn sums(&self) -> (f64, f64, f64, f64) {
        let h = 0.5 * (self.b - self.a);
        let (mut k, mut g, mut abs, mut first) = (0.0, 0.0, 0.0, 0.0);
        for j in 0..15 {
            let m = j.min(14 - j);
            let (w, v) = (WGK[m], self.v[j]);
            k += w * v;
            abs += w * v.abs();
            first += w * v * self.at[j];
            if m % 2 == 1 {
                g += WG[m / 2] * v;
            }
        }
        let asc: f64 = (0..15).map(|j| WGK[j.min(14 - j)] * (self.v[j] - 0.5 * k).abs()).sum();
        // QUADPACK と同じ見積もり: 滑らかな所では |K − G| は大きすぎるので 1.5 乗で縮める
        let mut e = (k - g).abs();
        if asc > 0.0 && e > 0.0 {
            e = asc * (200.0 * e / asc).powf(1.5).min(1.0);
        }
        (h * k, h * e, h * abs, h * first)
    }
}

/// 位置 a（そろい方 `like`）と b（そうでない側）の間の変わり目を、隣り合う数まで詰める。戻り値は (a の側, b の側)
fn squeeze(mut a: f64, mut b: f64, like: impl Fn(f64) -> bool) -> (f64, f64) {
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if m <= a.min(b) || m >= a.max(b) {
            break;
        }
        if like(m) { a = m } else { b = m }
    }
    (a, b)
}

pub fn profile(line: &Line, s0: f64, s1: f64) -> Profile {
    let long = s1 - s0;
    let one = |s: f64| (line.values)(&[s])[0];
    let tiny = (TINY * long).max(8.0 * f64::EPSILON * s0.abs().max(s1.abs()));
    let measure = |cells: &[(f64, f64)]| -> Vec<Panel> {
        let at: Vec<[f64; 15]> = cells.iter().map(|&(a, b)| std::array::from_fn(|j| 0.5 * (a + b) + 0.5 * (b - a) * node(j))).collect();
        let flat: Vec<f64> = at.iter().flatten().copied().collect();
        let v = (line.values)(&flat);
        cells.iter().zip(at).enumerate().map(|(k, (&(a, b), at))| Panel { a, b, at, v: std::array::from_fn(|j| Some(v[15 * k + j]).filter(|v| v.is_finite()).unwrap_or(f64::NAN)) }).collect()
    };
    let n = CELLS[line.hull.is_none() as usize];
    let edge = |k: usize| if k == n { s1 } else { s0 + long * k as f64 / n as f64 };
    let mut open = measure(&(0..n).map(|k| (edge(k), edge(k + 1))).collect::<Vec<_>>());

    let mut done: Vec<Panel> = Vec::new();
    let mut breaks: Vec<f64> = Vec::new();
    // 端の点の値も候補（単調な値の最大は端にある）
    let mut extra: Vec<(f64, f64)> = [s0, s1].iter().map(|&s| (s, one(s))).collect();
    let (mut amp, mut scale) = (0.0f64, 0.0f64);
    let (mut left, mut hunts) = (SPLITS[0], SPLITS[1]);
    let (mut rough, mut sure) = (false, line.hull.is_some());
    let mut stray = 0.0;
    while !open.is_empty() {
        for p in &open {
            amp = p.v.iter().filter(|v| v.is_finite()).fold(amp, |m, v| m.max(v.abs()));
        }
        // 全体の ∫|f|（済んだ分と、まだの分）
        let abs_of = |p: &Panel| if p.v.iter().all(|v| v.is_finite()) { p.sums().2 } else { 0.0 };
        scale = f64::max(scale, done.iter().chain(&open).map(abs_of).filter(|v| v.is_finite()).sum());
        let mut next: Vec<(f64, f64)> = Vec::new();
        for p in std::mem::take(&mut open) {
            let h = p.b - p.a;
            let there = p.v.iter().filter(|v| v.is_finite()).count();
            if h <= tiny {
                // ここまで詰めても決まらない所（跳び・とがった所・極）
                breaks.push(0.5 * (p.a + p.b));
                stray += h * p.v.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
                if there == 15 {
                    done.push(p);
                }
                continue;
            }
            if left == 0 {
                rough = true;
                if there == 15 {
                    done.push(p);
                } else {
                    stray += h * amp;
                }
                continue;
            }
            // 値のある所とない所の境目
            if there > 0 && there < 15 {
                let i = (0..14).find(|&i| p.v[i].is_finite() != p.v[i + 1].is_finite()).unwrap_or(0);
                let (i, j) = if p.v[i].is_finite() { (i, i + 1) } else { (i + 1, i) };
                let (inner, outer) = squeeze(p.at[i], p.at[j], |s| one(s).is_finite());
                extra.push((inner, one(inner)));
                breaks.push(inner);
                left -= 1;
                // 境目の数は外の側へ入れる（中の区間の端はちょうど境目）
                let cut = if outer > inner { outer } else { inner };
                next.extend([(p.a, cut), (cut, p.b)].into_iter().filter(|(a, b)| b > a));
                continue;
            }
            let hull = line.hull.map(|f| f(p.a, p.b));
            if there == 0 {
                match hull {
                    None | Some(Hull::Empty) => {}
                    Some(_) if hunts > 0 => {
                        hunts -= 1;
                        let m = 0.5 * (p.a + p.b);
                        next.extend([(p.a, m), (m, p.b)]);
                    }
                    Some(_) => sure = false,
                }
                continue;
            }
            // 符号の変わり目
            let faint = 1e-13 * amp;
            let (lo, hi) = p.v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &v| (l.min(v), h.max(v)));
            if hi > faint && lo < -faint {
                let mut last = 0;
                let mut cut = None;
                for i in 0..15 {
                    if p.v[i].abs() <= faint {
                        continue;
                    }
                    if p.v[last].abs() > faint && (p.v[last] > 0.0) != (p.v[i] > 0.0) {
                        let up = p.v[last] > 0.0;
                        cut = Some(squeeze(p.at[last], p.at[i], |s| (one(s) > 0.0) == up).1);
                        break;
                    }
                    last = i;
                }
                if let Some(c) = cut.filter(|c| *c > p.a && *c < p.b) {
                    left -= 1;
                    next.extend([(p.a, c), (c, p.b)]);
                    continue;
                }
            }
            let (_, e, abs, _) = p.sums();
            let halves = [(p.a, 0.5 * (p.a + p.b)), (0.5 * (p.a + p.b), p.b)];
            if e > (1e-12 * scale * (h / long).max(1e-3)).max(50.0 * f64::EPSILON * abs) {
                left -= 1;
                next.extend(halves);
                continue;
            }
            // 点の間に、もっと大きい値・値の無い所が隠れているかもしれない
            let may_hide = match hull {
                None => false,
                Some(Hull::Empty) => false,
                Some(Hull::Known { lo: l, hi: u, whole }) => !whole || !(u <= hi + HIDDEN * amp && l >= lo - HIDDEN * amp),
            };
            if may_hide {
                if hunts > 0 {
                    hunts -= 1;
                    next.extend(halves);
                    continue;
                }
                sure = false;
            }
            done.push(p);
        }
        open = measure(&next);
    }
    done.sort_by(|p, q| p.a.total_cmp(&q.a));
    breaks.sort_by(f64::total_cmp);
    breaks.dedup_by(|b, a| *b - *a <= 4.0 * tiny);

    // 値のある間
    let gap = 1e-12 * long;
    let mut pieces: Vec<(f64, f64)> = Vec::new();
    for p in &done {
        match pieces.last_mut() {
            Some(q) if p.a - q.1 <= gap => q.1 = p.b,
            _ => pieces.push((p.a, p.b)),
        }
    }

    let (mut plus, mut minus, mut error) = (Part::default(), Part::default(), stray);
    let mut lost = [0.0f64; 2]; // 足すときに落ちた分（区間が何百あっても、丸めが積もらない）
    for p in &done {
        let (k, e, abs, m) = p.sums();
        // 丸め: 重み・値・15 個の和（16 ε∫|f|）と、点の位置の丸め（ε|s| だけずれた所の値を読む分 = ε|s|・値の動いた量）
        let moved: f64 = p.v.windows(2).map(|w| (w[1] - w[0]).abs()).sum();
        error += e + 16.0 * f64::EPSILON * abs + f64::EPSILON * p.a.abs().max(p.b.abs()) * moved;
        let (part, lost) = if k >= 0.0 { (&mut plus, &mut lost[0]) } else { (&mut minus, &mut lost[1]) };
        let sum = part.mass + k.abs();
        *lost += if part.mass >= k.abs() { (part.mass - sum) + k.abs() } else { (k.abs() - sum) + part.mass };
        part.mass = sum;
        part.moment += if k >= 0.0 { m } else { -m };
    }
    plus.mass += lost[0];
    minus.mass += lost[1];

    // 分けきれなかった点の両側で、値がどう大きくなるか
    let (mut trouble, mut unbounded) = ("", false);
    let ends = pieces.iter().flat_map(|p| [p.0, p.1]);
    for c in breaks.iter().copied().chain(ends) {
        for dir in [-1.0, 1.0] {
            let v: Vec<f64> = (line.values)(&[1e-4, 1e-5, 1e-6, 1e-7, 1e-8, 1e-9].map(|h| c + dir * h * long));
            if c + dir * 1e-4 * long < s0 || c + dir * 1e-4 * long > s1 || v.iter().any(|v| !v.is_finite()) {
                continue;
            }
            let grown = [v[1].abs() - v[0].abs(), v[3].abs() - v[2].abs(), v[5].abs() - v[4].abs()];
            // 近づくほど増え、増え方が小さくならない（とがった角や √ の端では、増え方が 0 に近づく）
            if !(grown[0] > 0.0 && grown[1] > 0.5 * grown[0] && grown[2] > 0.5 * grown[1]) || v[5].abs() < 1.05 * v[2].abs() {
                continue;
            }
            unbounded |= v[5] > 0.0;
            let power = (v[2].abs() / v[5].abs()).log10() / 3.0;
            if power <= -0.98 {
                trouble = "diverges";
            } else if power < -0.85 && trouble.is_empty() {
                trouble = "unsure";
            }
        }
    }
    if rough && trouble.is_empty() && error > 1e-3 * scale {
        trouble = "unsure";
    }

    let mut samples: Vec<(f64, f64)> = done.iter().flat_map(|p| p.at.iter().copied().zip(p.v)).chain(extra.into_iter().filter(|e| e.1.is_finite())).collect();
    samples.sort_by(|p, q| p.0.total_cmp(&q.0));
    samples.dedup_by(|b, a| a.0 == b.0);
    let max = if unbounded || samples.is_empty() { None } else { Some(highest(line, &mut samples, &pieces, long)) };
    let total = trouble.is_empty().then(|| plus.mass - minus.mass);
    Profile { total, error, trouble, max, unbounded, plus, minus, pieces, sure, samples }
}

/// 一番大きい値と、それをとる所の全部（1 点か、同じ値の続く間）。詰めた頂上の点は `samples` に足す
fn highest(line: &Line, samples: &mut Vec<(f64, f64)>, pieces: &[(f64, f64)], long: f64) -> (f64, Vec<(f64, f64)>) {
    let top = |list: &[(f64, f64)]| list.iter().fold(f64::NEG_INFINITY, |m, p| m.max(p.1));
    let low = samples.iter().fold(f64::INFINITY, |m, p| m.min(p.1));
    let first = top(samples);
    let near = first - 0.02 * (first - low);
    let same_piece = |a: f64, b: f64| pieces.iter().any(|p| p.0 <= a && b <= p.1 + 1e-12 * long);
    // 頂上の候補を、両隣の点の間で黄金分割で詰める（全部をまとめて計算する）
    let mut tents: Vec<[(f64, f64); 4]> = Vec::new();
    const G: f64 = 0.618_033_988_749_894_9;
    for w in samples.windows(3) {
        if w[1].1 >= near && w[1].1 >= w[0].1 && w[1].1 >= w[2].1 && (w[1].1 > w[0].1 || w[1].1 > w[2].1) && same_piece(w[0].0, w[2].0) {
            let (a, b) = (w[0].0, w[2].0);
            let at = [b - G * (b - a), a + G * (b - a)];
            let v = (line.values)(&at);
            tents.push([w[0], (at[0], v[0]), (at[1], v[1]), w[2]]);
        }
    }
    let mut found = Vec::new();
    for _ in 0..70 {
        let mut ask = Vec::with_capacity(tents.len());
        for t in &mut tents {
            if t[1].1 >= t[2].1 {
                (t[3], t[2]) = (t[2], t[1]);
                t[1].0 = t[3].0 - G * (t[3].0 - t[0].0);
                ask.push(t[1].0);
            } else {
                (t[0], t[1]) = (t[1], t[2]);
                t[2].0 = t[0].0 + G * (t[3].0 - t[0].0);
                ask.push(t[2].0);
            }
        }
        for ((t, v), s) in tents.iter_mut().zip((line.values)(&ask)).zip(&ask) {
            let k = if t[1].0 == *s { 1 } else { 2 };
            t[k].1 = if v.is_finite() { v } else { f64::NEG_INFINITY };
        }
        found.extend(tents.iter().map(|t| if t[1].1 >= t[2].1 { t[1] } else { t[2] }));
    }
    let best = top(&found).max(first);
    // 詰めた頂上のうち、山ごとに一番高い点（丸めで平らな頂上は、その真ん中）
    for k in 0..tents.len() {
        let own: Vec<(f64, f64)> = found.iter().skip(k).step_by(tents.len()).copied().collect();
        let high = top(&own);
        let level: Vec<f64> = own.iter().filter(|p| p.1 >= high - 4.0 * f64::EPSILON * high.abs()).map(|p| p.0).collect();
        let (a, b) = level.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), s| (a.min(*s), b.max(*s)));
        samples.push((0.5 * (a + b), high));
    }
    samples.sort_by(|p, q| p.0.total_cmp(&q.0));
    samples.dedup_by(|b, a| if a.0 == b.0 { a.1 = a.1.max(b.1); true } else { false });
    let size = best.abs().max(best - low);
    let tie = best - 1e-11 * size;
    let flat = best - 8.0 * f64::EPSILON * size;
    let mut at: Vec<(f64, f64)> = Vec::new();
    let mut i = 0;
    while i < samples.len() {
        if samples[i].1 < tie {
            i += 1;
            continue;
        }
        let mut j = i;
        while j + 1 < samples.len() && samples[j + 1].1 >= tie && same_piece(samples[j].0, samples[j + 1].0) {
            j += 1;
        }
        let run = &samples[i..=j];
        let level: Vec<f64> = run.iter().filter(|p| p.1 >= flat).map(|p| p.0).collect();
        match (level.first(), level.last()) {
            (Some(&a), Some(&b)) if level.len() >= 3 && b - a > 1e-3 * long => {
                // 平らな所の端を、すぐ外の点との間で詰める
                let same = |s: f64| (line.values)(&[s])[0] >= flat;
                let before = samples[..=j].iter().rev().find(|p| p.0 < a).map(|p| squeeze(a, p.0, same).0);
                let after = samples[i..].iter().find(|p| p.0 > b).map(|p| squeeze(b, p.0, same).0);
                at.push((before.unwrap_or(a), after.unwrap_or(b)));
            }
            _ => {
                let s = run.iter().fold(run[0], |m, p| if p.1 > m.1 { *p } else { m }).0;
                at.push((s, s));
            }
        }
        i = j + 1;
    }
    // 境目をはさんで隣り合う同じ点は 1 つに
    at.dedup_by(|b, a| if b.0 - a.1 <= 1e-7 * long { a.1 = if a.1 > a.0 || b.1 > b.0 { b.1 } else { a.1 }; true } else { false });
    (best, at)
}

/// グラフの点の値を割る数: ふつうは 1。値が f32 に収まりにくい大きさ（10³⁰ より大きい・10⁻³⁰ より小さい）なら、極の近くの少しの点を除いた大きさ
pub fn unit(p: &Profile) -> f64 {
    let mut sizes: Vec<f64> = p.samples.iter().map(|q| q.1.abs()).filter(|v| *v > 0.0).collect();
    sizes.sort_by(f64::total_cmp);
    let usual = if sizes.is_empty() { 1.0 } else { sizes[(sizes.len() - 1) * 19 / 20] };
    if (1e-30..=1e30).contains(&usual) { 1.0 } else { usual }
}

/// グラフの点（値は [`unit`] で割ったもの）: 横を等分した枡ごとに、始め・最小・最大・終わりだけを残す（細い山も落とさない）。切れ目は NaN
pub fn thinned(p: &Profile, s0: f64, long: f64) -> Vec<f32> {
    const BINS: f64 = 600.0;
    let unit = unit(p);
    let mut out = Vec::new();
    for piece in &p.pieces {
        let inside: Vec<&(f64, f64)> = p.samples.iter().filter(|q| q.0 >= piece.0 - 1e-12 * long && q.0 <= piece.1 + 1e-12 * long).collect();
        let bin = |s: f64| ((s - s0) / long * BINS).floor();
        let mut i = 0;
        while i < inside.len() {
            let mut j = i;
            while j + 1 < inside.len() && bin(inside[j + 1].0) == bin(inside[i].0) {
                j += 1;
            }
            let pick = |better: fn(f64, f64) -> bool| (i..=j).fold(i, |m, k| if better(inside[k].1, inside[m].1) { k } else { m });
            let mut keep = vec![i, pick(|a, b| a < b), pick(|a, b| a > b), j];
            keep.sort();
            keep.dedup();
            out.extend(keep.into_iter().flat_map(|k| [(inside[k].0 - s0) as f32, (inside[k].1 / unit).clamp(-1e38, 1e38) as f32]));
            i = j + 1;
        }
        out.extend([f32::NAN, f32::NAN]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(f: impl Fn(f64) -> f64, s0: f64, s1: f64) -> Profile {
        let values = |s: &[f64]| s.iter().map(|s| f(*s)).collect::<Vec<_>>();
        profile(&Line { values: &values, hull: None }, s0, s1)
    }

    #[test]
    fn jumps_and_signs_are_split_exactly() {
        // 0〜1 で 2、1〜3 で −1: 合計 2 − 2 = 0、正の重心 0.5・負の重心 2
        let p = run(|s| if s < 1.0 { 2.0 } else { -1.0 }, 0.0, 3.0);
        assert!(p.total.unwrap().abs() < 1e-12, "{:?}", p.total);
        assert!((p.plus.center().unwrap() - 0.5).abs() < 1e-12 && (p.minus.center().unwrap() - 2.0).abs() < 1e-12);
        let (v, at) = p.max.unwrap();
        assert!(v == 2.0 && at.len() == 1 && at[0].0.abs() < 1e-12 && (at[0].1 - 1.0).abs() < 1e-9, "{at:?}");
    }

    #[test]
    fn a_pole_is_not_a_number() {
        // 1/|s − 1| は発散、1/(s − 1) は打ち消しに見えても発散、1/√|s − 1| は 4
        for f in [(|s: f64| 1.0 / (s - 1.0).abs()) as fn(f64) -> f64, |s| 1.0 / (s - 1.0), |s| (s - 1.0).powi(-2)] {
            let p = run(f, 0.0, 2.0);
            assert_eq!((p.total, p.trouble, p.unbounded), (None, "diverges", true));
        }
        let p = run(|s| (s - 1.0).abs().powf(-0.5), 0.0, 2.0);
        assert!(p.unbounded && p.max.is_none());
        assert!((p.total.unwrap() - 4.0).abs() <= p.error && p.error < 1e-5, "{:?} ± {}", p.total, p.error);
    }

    #[test]
    fn corners_do_not_look_like_poles() {
        let p = run(|s| 1.0 - (s - 1.0).abs().sqrt(), 0.0, 2.0);
        assert!(!p.unbounded && p.trouble.is_empty());
        let (v, at) = p.max.unwrap();
        assert!((v - 1.0).abs() < 1e-6 && at.len() == 1 && (at[0].0 - 1.0).abs() < 1e-9, "{v} {at:?}");
    }

    /// |s| の単調な関数 g(|s|) の値と限り
    fn even(g: impl Fn(f64) -> f64, s0: f64, s1: f64) -> Profile {
        let values = |s: &[f64]| s.iter().map(|s| g(s.abs())).collect::<Vec<_>>();
        let hull = |a: f64, b: f64| {
            let near = if a <= 0.0 && b >= 0.0 { 0.0 } else { a.abs().min(b.abs()) };
            let (u, v) = (g(near), g(a.abs().max(b.abs())));
            match (u.is_finite(), v.is_finite()) {
                (false, false) => Hull::Empty,
                (true, true) => Hull::Known { lo: u.min(v), hi: u.max(v), whole: true },
                _ => Hull::Known { lo: f64::NEG_INFINITY, hi: f64::INFINITY, whole: false },
            }
        };
        profile(&Line { values: &values, hull: Some(&hull) }, s0, s1)
    }

    fn close(p: &Profile, want: f64) {
        let got = p.total.unwrap();
        assert!((got - want).abs() <= p.error + 1e-15 && p.error < 1e-9 * want.abs().max(1.0), "{got} ± {}（{want} のはず）", p.error);
    }

    #[test]
    fn a_round_hill_and_a_needle() {
        let root = std::f64::consts::PI.sqrt();
        let p = even(|s| (-s * s).exp(), -6.5, 6.5);
        close(&p, root);
        assert!(p.sure && p.pieces == [(-6.5, 6.5)]);
        let (v, at) = p.max.clone().unwrap();
        assert!(v == 1.0 && at.len() == 1 && at[0].0.abs() < 1e-7, "{at:?}");
        assert!(p.plus.center().unwrap().abs() < 1e-12 && p.minus.center().is_none());
        // 幅 10⁻⁶ の針: 点の間に落ちても、区間の限りから見つかる
        let p = even(|s| (-(s * 1e6).powi(2)).exp(), -5.0, 5.003);
        close(&p, 1e-6 * root);
        assert!(p.sure && p.max.unwrap().0 == 1.0);
    }

    #[test]
    fn a_half_disc_ends_at_the_edge() {
        let p = even(|s| (1.0 - s * s).sqrt(), -3.0, 3.0);
        close(&p, std::f64::consts::PI / 2.0);
        assert!(p.pieces.len() == 1 && (p.pieces[0].0 + 1.0).abs() < 1e-9 && (p.pieces[0].1 - 1.0).abs() < 1e-9, "{:?}", p.pieces);
        assert!(even(|_| f64::NAN, 0.0, 1.0).pieces.is_empty());
    }

    #[test]
    fn ties_and_flat_tops() {
        let two = |s: f64| (-(s - 3.0).powi(2)).exp() + (-(s + 3.0).powi(2)).exp();
        let at = run(two, -9.5, 9.5).max.unwrap().1;
        assert!(at.len() == 2 && (at[0].0 + 3.0).abs() < 1e-6 && (at[1].0 - 3.0).abs() < 1e-6, "{at:?}");
        let at = run(|s| 1f64.min(2.0 - s.abs()), -2.0, 2.0).max.unwrap().1;
        assert!(at.len() == 1 && (at[0].0 + 1.0).abs() < 1e-6 && (at[0].1 - 1.0).abs() < 1e-6, "{at:?}");
        let p = run(|_| 0.0, -2.0, 2.0);
        assert_eq!((p.total, p.plus.center(), p.minus.center()), (Some(0.0), None, None));
        assert_eq!(p.max.unwrap(), (0.0, vec![(-2.0, 2.0)]));
        let at = run(|s| s, -3.0, 5.0).max.unwrap();
        assert_eq!(at, (5.0, vec![(5.0, 5.0)]));
        // たくさんの同じ高さの山
        let at = run(|s| s.sin().powi(2), 0.0, 100.0).max.unwrap().1;
        assert_eq!(at.len(), 32, "{at:?}");
    }

    #[test]
    fn huge_and_tiny_values_keep_their_shape() {
        // f32 に入らない大きさでも、グラフの点は有限で、0 につぶれない
        for k in [200.0, -200.0] {
            let p = even(|s| (k + s * s).exp(), -1.0, 1.0);
            let line = thinned(&p, -1.0, 2.0);
            let v: Vec<f64> = line.chunks(2).map(|q| q[1] as f64 * unit(&p)).filter(|v| v.is_finite()).collect();
            let (lo, hi) = v.iter().fold((f64::INFINITY, 0.0f64), |(l, h), v| (l.min(*v), h.max(*v)));
            assert!((hi / lo / 1f64.exp() - 1.0).abs() < 1e-5 && (hi / (k + 1.0).exp() - 1.0).abs() < 1e-5, "{lo} {hi}");
        }
        // 極があっても、ほかの所の大きさはそのまま
        assert_eq!(unit(&run(|s| 1.0 / s.abs(), -1.0, 1.0)), 1.0);
    }

    #[test]
    fn the_thinned_line_keeps_the_ends_and_the_peak() {
        let p = even(|s| (-(s * 1e3).powi(2)).exp(), -1.0, 1.0);
        let line = thinned(&p, -1.0, 2.0);
        assert!(line.len() < 6000 && line.chunks(2).any(|q| q[1] > 0.999) && line[0] < 1e-3);
    }
}
