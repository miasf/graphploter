//! 集積点・孤立点と、曲線の閉包（文書 11 `docs/plan-set-boundary.md` の PT3・D14）。
//!
//! どれも数値の推定なので、決まった場合のほかは「求められません」にする（偽の集積点を出さない）。
//!
//! **点の列** $\{a_n\}$ の集積点（[`sequence_tail`]。$n \to \pm\infty$ の向きごと）は、次の順に決める:
//! 1. 列そのもの（成分ごと）の極限を [`crate::limit`] で求める。全部の成分が有限なら、その点が集積点
//!    （後ろの項が 1 点に止まる = 有限個の点を繰り返すなら、集積点は無い）。どれかの成分が ±∞ なら、項は遠くへ行くので集積点は無い
//! 2. 振動するなら、周期 $p \le 8$ の部分列 $a_{pm + r}$ に分けて、どの $r$ でも 1 と同じく決まれば、その極限の集まり（$(-1)^n (1 + 1/n)$ の $\pm 1$）
//! 3. それでも決まらなければ、後ろの 2 つの区間の項を升（表示範囲の対角線の $10^{-3}$ 倍）でまとめ、両方の区間に現れて、
//!    後ろの区間のほうが速く縮むまとまり（残りの動きが升より小さいと見込めるもの）を集積点とする。
//!    縮まないまとまり（$\sin n$ の区間を埋める項・$1/\ln n$ のとても遅い収束）が 1 つでもあれば「求められません」
//!
//! **曲線の開いた端** $t \to a$（[`curve_end`]）は、$t = a + (b-a)2^{-j}$（計画の $j = 8, \dots, 40$ のうち、判定に使う最後の 8 区間 $j = 33, \dots, 40$ だけ計算する）の区間ごとの成分の最小・最大を見て、
//! 最後の 8 区間で全部の成分が 1 点に縮むなら端の点、1 つの成分だけが同じ幅 $[m, M]$ で振動し（式が連続で、区間を埋める）、
//! ほかが 1 点に縮むなら線分、項が遠くへ行くなら何も足さない。それ以外は「求められません」

use crate::limit::{self, Behavior};
use std::collections::HashMap;

/// 点の列の、1 つの向きの後ろの項の様子
#[derive(Debug, Clone, PartialEq)]
pub enum Tail {
    /// 集積点（全部）
    Found(Vec<[f64; 3]>),
    /// 項は限りなく遠くへ行く（集積点は無い）
    Escapes,
    /// 項は有限個の点を繰り返す（集積点は無い）
    Repeats,
    /// 見つけた集積点のほかにもあるかは求められない
    Partial(Vec<[f64; 3]>),
    /// 求められない
    Unknown,
}

/// 集積点は 8 個まで（PT3 の 2）
pub const MAX_POINTS: usize = 8;

/// 部分列の極限
#[derive(Debug, Clone, Copy, PartialEq)]
enum Lim {
    /// 有限の点。`moving` は、後ろの項が 1 点に止まらない（いくらでも違う点が出る）か
    Point([f64; 3], bool),
    /// どれかの成分が ±∞（項が遠くへ行く）
    Infinite,
    /// 決まらない
    Other,
}

/// 項の点を返す関数（添字 n の並び → 点の並び。dims 成分より後ろは 0、定義されない項は NaN）
pub type TermMap<'a> = &'a dyn Fn(&[f64]) -> Vec<[f64; 3]>;

/// 添字 n(m) = start + dir·(r + p·(m − 1))（m = 1, 2, …）の部分列の極限
fn sub_limit(map: TermMap, dims: usize, start: f64, dir: f64, p: usize, r: usize) -> Lim {
    let n_of = |m: f64| start + dir * (r as f64 + p as f64 * (m - 1.0));
    let mut point = [0.0; 3];
    let mut infinite = false;
    let mut settled = true;
    for (c, slot) in point.iter_mut().enumerate().take(dims) {
        let mut sample = |ms: &[f64]| -> Result<Vec<f64>, String> {
            let ns: Vec<f64> = ms.iter().map(|&m| n_of(m)).collect();
            Ok(map(&ns).into_iter().map(|q| q[c]).collect())
        };
        match limit::sequence(&mut sample, "n", false, 1.0).map(|(_, report)| report.right) {
            Ok(Behavior::Value(v)) if v.is_finite() => *slot = v,
            // どれかの成分が ±∞ なら、ほかの成分が振動していても項は遠くへ行く
            Ok(Behavior::Value(_)) => infinite = true,
            _ => settled = false,
        }
    }
    if infinite {
        return Lim::Infinite;
    }
    if !settled {
        return Lim::Other;
    }
    // 後ろの項が 1 点に止まるか（有限個の点を繰り返す列）: 後ろの 16 項がどれも同じ点なら止まっている
    let ns: Vec<f64> = (2048..2064).map(|m| n_of(f64::from(m))).collect();
    let pts = map(&ns);
    let first = pts[0];
    let scale = (0..dims).fold(1.0_f64, |s, c| s.max(first[c].abs()));
    let moving = pts.iter().any(|q| (0..dims).any(|c| !((q[c] - first[c]).abs() <= 1e-12 * scale)));
    Lim::Point(point, moving)
}

/// 点の列の 1 つの向き（n → +∞ なら dir = 1、n → −∞ なら dir = −1。n = start, start + dir, …）の集積点。
/// `limits` が偽なら極限（[`crate::limit`]）を使わない（条件で項を間引いていて、添字を順に並べた列と違うとき）。
/// `a`・`b` は描く項のうち、後ろから 2 番目と最後の区間（[N/2, N] と [N, 2N]）の項、`cell` は升の幅
pub fn sequence_tail(map: TermMap, dims: usize, start: f64, dir: f64, limits: bool, a: &[[f64; 3]], b: &[[f64; 3]], cell: f64) -> Tail {
    if limits {
        for p in 1..=MAX_POINTS {
            let lims: Vec<Lim> = (0..p).map(|r| sub_limit(map, dims, start, dir, p, r)).collect();
            if lims.iter().any(|l| *l == Lim::Other) {
                continue;
            }
            let mut points: Vec<[f64; 3]> = Vec::new();
            for l in &lims {
                if let Lim::Point(q, true) = l {
                    if !points.iter().any(|o| dist(o, q, dims) <= cell * 1e-6) {
                        points.push(*q);
                    }
                }
            }
            return if !points.is_empty() {
                Tail::Found(points)
            } else if lims.iter().all(|l| *l == Lim::Infinite) {
                Tail::Escapes
            } else {
                Tail::Repeats
            };
        }
    }
    clusters(a, b, dims, cell)
}

fn dist(a: &[f64; 3], b: &[f64; 3], dims: usize) -> f64 {
    (0..dims).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt()
}

/// 升でまとめた、後ろの 2 つの区間の項（[`sequence_tail`] の 3）
fn clusters(a: &[[f64; 3]], b: &[[f64; 3]], dims: usize, cell: f64) -> Tail {
    if !(cell > 0.0) {
        return Tail::Unknown;
    }
    let key = |p: &[f64; 3]| -> Option<[i64; 3]> {
        let mut k = [0i64; 3];
        for c in 0..dims {
            let v = (p[c] / cell).floor();
            if !(v.abs() < 1e15) {
                return None;
            }
            k[c] = v as i64;
        }
        Some(k)
    };
    // 升 → 番号
    let mut cells: HashMap<[i64; 3], usize> = HashMap::new();
    for p in a.iter().chain(b) {
        if let Some(k) = key(p) {
            let n = cells.len();
            cells.entry(k).or_insert(n);
        }
    }
    if cells.is_empty() {
        return Tail::Unknown;
    }
    // 隣り合う升をつなぐ（union-find）
    let mut parent: Vec<usize> = (0..cells.len()).collect();
    fn find(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let offsets: Vec<[i64; 3]> = {
        let r = |c: usize| if c < dims { -1..=1 } else { 0..=0 };
        let mut v = Vec::new();
        for i in r(0) {
            for j in r(1) {
                for k in r(2) {
                    v.push([i, j, k]);
                }
            }
        }
        v
    };
    for (k, &id) in &cells {
        for o in &offsets {
            if let Some(&other) = cells.get(&[k[0] + o[0], k[1] + o[1], k[2] + o[2]]) {
                let (x, y) = (find(&mut parent, id), find(&mut parent, other));
                if x != y {
                    parent[x] = y;
                }
            }
        }
    }
    // まとまりごとの項
    #[derive(Default, Clone)]
    struct Group {
        a: Vec<[f64; 3]>,
        b: Vec<[f64; 3]>,
    }
    let mut groups: HashMap<usize, Group> = HashMap::new();
    let mut stray = 0usize;
    for (pts, second) in [(a, false), (b, true)] {
        for p in pts {
            let Some(k) = key(p) else {
                stray += usize::from(second);
                continue;
            };
            let root = find(&mut parent, cells[&k]);
            let g = groups.entry(root).or_default();
            if second {
                g.b.push(*p);
            } else {
                g.a.push(*p);
            }
        }
    }
    let center = |pts: &[[f64; 3]]| {
        let mut c = [0.0; 3];
        for p in pts {
            for i in 0..dims {
                c[i] += p[i];
            }
        }
        c.map(|v| v / pts.len() as f64)
    };
    // 広がり: 箱の対角線
    let spread = |pts: &[[f64; 3]]| {
        (0..dims)
            .map(|i| {
                let lo = pts.iter().map(|p| p[i]).fold(f64::INFINITY, f64::min);
                let hi = pts.iter().map(|p| p[i]).fold(f64::NEG_INFINITY, f64::max);
                (hi - lo).powi(2)
            })
            .sum::<f64>()
            .sqrt()
    };
    let mut found: Vec<[f64; 3]> = Vec::new();
    let mut rejected = stray > 0;
    let mut groups: Vec<Group> = groups.into_values().collect();
    groups.sort_by(|x, y| y.b.len().cmp(&x.b.len()));
    for g in &groups {
        if g.b.is_empty() {
            // 前の区間にだけある項（もう通り過ぎた所）
            continue;
        }
        if g.a.len() < 3 || g.b.len() < 3 {
            rejected = true;
            continue;
        }
        let (ca, cb) = (center(&g.a), center(&g.b));
        let (sa, sb) = (spread(&g.a), spread(&g.b));
        // 後ろの区間に違う点が 3 個以上（有限個の点を繰り返すだけのまとまりは集積点でない）
        let mut distinct: Vec<[f64; 3]> = Vec::new();
        for p in &g.b {
            if !distinct.iter().any(|q| dist(p, q, dims) <= cell * 1e-9) {
                distinct.push(*p);
                if distinct.len() >= 3 {
                    break;
                }
            }
        }
        if distinct.len() < 3 || !(sa > 0.0) {
            rejected = true;
            continue;
        }
        // 区間を倍にするごとに広がりが r 倍に縮むと見て、残りの動き（重心と広がり）が升より小さいこと
        let r = sb / sa;
        let moved = dist(&ca, &cb, dims);
        if !(r < 0.75) || moved.max(sb) * r / (1.0 - r) > cell {
            rejected = true;
            continue;
        }
        // 重心の動きを、同じ比で縮む等比の和として外挿する
        let k = r / (1.0 - r);
        let mut est = [0.0; 3];
        for i in 0..dims {
            est[i] = cb[i] + (cb[i] - ca[i]) * k;
        }
        found.push(est);
    }
    if found.len() > MAX_POINTS {
        found.truncate(MAX_POINTS);
        rejected = true;
    }
    match (found.is_empty(), rejected) {
        (false, false) => Tail::Found(found),
        (false, true) => Tail::Partial(found),
        (true, _) => Tail::Unknown,
    }
}

/// 曲線の開いた端に、閉包が足すもの
#[derive(Debug, Clone, PartialEq)]
pub enum EndLimit {
    /// 端の点
    Point([f64; 3]),
    /// 線分（1 つの成分だけが同じ幅で振動する）
    Segment([f64; 3], [f64; 3]),
    /// 曲線は遠くへ行く（何も足さない）
    Escapes,
    /// 求められない
    Unknown,
}

/// 区間 1 つの標本の数
const END_SAMPLES: usize = 512;

/// 曲線の端 t → a の閉包に加わるもの（[`EndLimit`]。モジュールの説明）。`toward` はもう一方の端（無ければ ±∞ で向きだけ）。
/// a が ±∞ なら、t = base ± 2^j（base はもう一方の端か 0）の区間で見る。`continuous(lo, hi)` は、t ∈ [lo, hi] で式が連続と言えるか
/// （線分にするのは、区間ごとに値が [m, M] を埋めるときだけ）。`tol` は「1 点に縮む」の許し（表示範囲の対角線の 10⁻⁴ 倍）
pub fn curve_end(map: TermMap, dims: usize, a: f64, toward: f64, continuous: &dyn Fn(f64, f64) -> bool, tol: f64) -> EndLimit {
    const LAST: i32 = 40;
    const KEEP: usize = 8;
    // 区間 j の両端
    let bounds = |j: i32| -> (f64, f64) {
        if a.is_finite() {
            let span = if toward.is_finite() { (toward - a).abs().min(1.0) } else { 1.0 };
            let dir = if toward > a { 1.0 } else { -1.0 };
            let (p, q) = (a + dir * span * 0.5_f64.powi(j + 1), a + dir * span * 0.5_f64.powi(j));
            (p.min(q), p.max(q))
        } else {
            let dir = a.signum();
            let base = if toward.is_finite() { toward } else { 0.0 };
            let (p, q) = (base + dir * 2.0_f64.powi(j), base + dir * 2.0_f64.powi(j + 1));
            (p.min(q), p.max(q))
        }
    };
    struct Stat {
        lo: [f64; 3],
        hi: [f64; 3],
        near: [f64; 3],
        min_norm: f64,
        filled: [bool; 3],
    }
    let mut stats: Vec<Stat> = Vec::new();
    for j in (LAST - KEEP as i32 + 1)..=LAST {
        let (lo, hi) = bounds(j);
        let ts: Vec<f64> = (0..END_SAMPLES).map(|k| lo + (hi - lo) * (k as f64 + 0.5) / END_SAMPLES as f64).collect();
        let pts = map(&ts);
        let finite: Vec<&[f64; 3]> = pts.iter().filter(|p| (0..dims).all(|c| p[c].is_finite())).collect();
        if finite.len() < END_SAMPLES / 2 {
            return EndLimit::Unknown;
        }
        let mut s = Stat { lo: [f64::INFINITY; 3], hi: [f64::NEG_INFINITY; 3], near: [0.0; 3], min_norm: f64::INFINITY, filled: [true; 3] };
        for p in &finite {
            for c in 0..dims {
                s.lo[c] = s.lo[c].min(p[c]);
                s.hi[c] = s.hi[c].max(p[c]);
            }
            s.min_norm = s.min_norm.min((0..dims).map(|c| p[c] * p[c]).sum::<f64>().sqrt());
        }
        // 端にいちばん近い（有限の）標本: 端が区間の下にあれば先頭から、上にあれば後ろから
        let ok = |p: &&[f64; 3]| (0..dims).all(|c| p[c].is_finite());
        let below = if a.is_finite() { a <= lo } else { a < 0.0 };
        let nearest = if below { pts.iter().find(ok) } else { pts.iter().rev().find(ok) };
        s.near = *nearest.unwrap_or(&[f64::NAN; 3]);
        // 区間を埋めるか: 並べた値のすき間が幅の 1/5 以下
        for c in 0..dims {
            let mut v: Vec<f64> = finite.iter().map(|p| p[c]).collect();
            v.sort_by(f64::total_cmp);
            let w = s.hi[c] - s.lo[c];
            s.filled[c] = v.windows(2).all(|x| x[1] - x[0] <= 0.2 * w);
        }
        stats.push(s);
    }
    // 遠くへ行く: いちばん近い点の大きさが増え続け、とても大きい
    // （表示範囲の対角線の 10⁶ 倍より遠い。対角線は許しの 10⁴ 倍）
    if stats.windows(2).all(|w| w[1].min_norm > w[0].min_norm) && stats[KEEP - 1].min_norm > 1e6 * tol * 1e4 {
        return EndLimit::Escapes;
    }
    // 成分ごとに、1 点に縮むか: どの区間でも幅が許し以下で、端に近い点が動かない
    let last = &stats[KEEP - 1];
    let shrinks = |c: usize| stats.iter().all(|s| s.hi[c] - s.lo[c] <= tol && (s.near[c] - last.near[c]).abs() <= tol);
    let still: Vec<usize> = (0..dims).filter(|&c| !shrinks(c)).collect();
    match still.as_slice() {
        [] => EndLimit::Point(last.near),
        &[c] => {
            // 1 つの成分だけが、同じ幅 [m, M] で振動する（区間ごとの最小・最大の変化が幅の 1 % 以内）
            let m = stats.iter().map(|s| s.lo[c]).fold(f64::INFINITY, f64::min);
            let big = stats.iter().map(|s| s.hi[c]).fold(f64::NEG_INFINITY, f64::max);
            let w = big - m;
            let steady = w > tol && stats.iter().all(|s| (s.lo[c] - m).abs() <= 0.01 * w && (s.hi[c] - big).abs() <= 0.01 * w && s.filled[c]);
            let (lo, _) = bounds(LAST);
            let (_, hi) = bounds(LAST - KEEP as i32 + 1);
            if steady && continuous(lo, hi) {
                let mut p = last.near;
                let mut q = last.near;
                p[c] = m;
                q[c] = big;
                EndLimit::Segment(p, q)
            } else {
                EndLimit::Unknown
            }
        }
        _ => EndLimit::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seq(f: fn(f64) -> [f64; 3]) -> impl Fn(&[f64]) -> Vec<[f64; 3]> {
        move |ns: &[f64]| ns.iter().map(|&n| f(n)).collect()
    }

    fn tails(map: &dyn Fn(&[f64]) -> Vec<[f64; 3]>, limits: bool) -> Tail {
        let a = map(&(501..=1000).map(f64::from).collect::<Vec<_>>());
        let b = map(&(1001..=2000).map(f64::from).collect::<Vec<_>>());
        sequence_tail(map, 2, 1.0, 1.0, limits, &a, &b, 6.0 * 2f64.sqrt() * 1e-3)
    }

    #[test]
    fn harmonic_and_alternating() {
        let Tail::Found(p) = tails(&seq(|n| [1.0 / n, 0.0, 0.0]), true) else { panic!() };
        assert!(p.len() == 1 && p[0][0].abs() < 1e-6, "{p:?}");
        let Tail::Found(p) = tails(&seq(|n| [(-1f64).powf(n) * (1.0 + 1.0 / n), 0.0, 0.0]), true) else { panic!() };
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p.iter().any(|q| (q[0] - 1.0).abs() < 1e-6) && p.iter().any(|q| (q[0] + 1.0).abs() < 1e-6), "{p:?}");
        assert_eq!(tails(&seq(|n| [n, 0.0, 0.0]), true), Tail::Escapes);
        assert_eq!(tails(&seq(|n| [n.sin(), 0.0, 0.0]), true), Tail::Unknown);
        assert_eq!(tails(&seq(|n| [(-1f64).powf(n), 0.0, 0.0]), true), Tail::Repeats);
    }

    #[test]
    fn clusters_only() {
        // 周期の無い 2 つの集積点 ±1（ブロックの長さが増える）: 升でまとめる道
        let Tail::Found(p) = tails(&seq(|n| [if (n.sqrt().floor() as i64) % 2 == 0 { 1.0 } else { -1.0 } + 1.0 / n, 0.0, 0.0]), true) else { panic!() };
        assert_eq!(p.len(), 2, "{p:?}");
        assert!(p.iter().all(|q| (q[0].abs() - 1.0).abs() < 1e-3), "{p:?}");
        // とても遅い収束・区間を埋める列は、偽の点を出さない
        assert_eq!(tails(&seq(|n| [1.0 / n.ln(), 0.0, 0.0]), false), Tail::Unknown);
        assert_eq!(tails(&seq(|n| [n.sin(), 1.0 / n, 0.0]), false), Tail::Unknown);
        assert_eq!(tails(&seq(|n| [n.cos(), n.sin(), 0.0]), true), Tail::Unknown);
    }

    #[test]
    fn curve_ends() {
        let yes = |_: f64, _: f64| true;
        let tol = 6.0 * 2f64.sqrt() * 1e-4;
        let f = seq(|x| [x, (1.0 / x).sin(), 0.0]);
        let EndLimit::Segment(p, q) = curve_end(&f, 2, 0.0, 1.0, &yes, tol) else { panic!() };
        assert!(p[0].abs() < 1e-9 && (p[1] + 1.0).abs() < 1e-3 && (q[1] - 1.0).abs() < 1e-3, "{p:?} {q:?}");
        let f = seq(|x| [x, x * (1.0 / x).sin(), 0.0]);
        let EndLimit::Point(p) = curve_end(&f, 2, 0.0, 1.0, &yes, tol) else { panic!() };
        assert!(p[0].abs() < 1e-9 && p[1].abs() < 1e-9, "{p:?}");
        let f = seq(|x| [x, (1.0 / x).sin() / x, 0.0]);
        assert_eq!(curve_end(&f, 2, 0.0, 1.0, &yes, tol), EndLimit::Unknown);
        // 連続と言えない式（飛ぶ値）は線分にしない
        let f = seq(|x| [x, ((1.0 / x).floor() % 2.0), 0.0]);
        assert_eq!(curve_end(&f, 2, 0.0, 1.0, &|_, _| false, tol), EndLimit::Unknown);
        // とても遅い収束は点にしない
        let f = seq(|x| [x, 1.0 / (-x.ln()), 0.0]);
        assert_eq!(curve_end(&f, 2, 0.0, 1.0, &yes, tol), EndLimit::Unknown);
        // t → ∞
        let f = seq(|t| [1.0 / t, t.sin(), 0.0]);
        assert!(matches!(curve_end(&f, 2, f64::INFINITY, 1.0, &yes, tol), EndLimit::Segment(..)));
        let f = seq(|t| [t, t.sin(), 0.0]);
        assert_eq!(curve_end(&f, 2, f64::INFINITY, 1.0, &yes, tol), EndLimit::Escapes);
    }
}
