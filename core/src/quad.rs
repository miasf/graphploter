//! 適応型の数値積分（値が定数になる積分を、誤差を見積もりながら求める）。
//!
//! グラフに描く積分（端や中身が座標で変わるもの）は、点ごとに同じ式を何万回も計算するので、点の数を決めた
//! ガウス・ルジャンドルの和の式にしている（`expand.rs`）。値が定数になる積分（$\int_0^1 \frac{dt}{\sqrt t}$・
//! 教科書の重積分）は 1 回だけ計算すればよいので、ここで精度よく求める:
//! - 区間ごとにガウス・クロンロッドの 7–15 点の公式で値と誤差を見積もり、誤差のいちばん大きい区間を 2 つに分けていく
//!   （大域的な適応型。QUADPACK の QAG と同じ考え方。誤差の見積もりも QUADPACK の qk15 と同じ式）。
//!   端で √ の形になる関数・端で発散する関数（積分できるもの）・途中で折れる関数も、その近くの区間が細かくなって収束する
//! - 無限の区間は変数変換で有限にする: $[a, \infty)$ は $t = a + s/(1-s)$、$(-\infty, \infty)$ は $[0, \infty)$ と $(-\infty, 0]$ に分ける
//! - 関数の値の計算の回数に上限を付ける（[`Budget`]）。超えたら諦めて、呼び出し側が今までの方法に戻す

use num_complex::Complex64 as C;
use std::cell::Cell;
use std::collections::BinaryHeap;

/// ガウス・クロンロッド 15 点の点（正の側。最後が 0）
pub(crate) const XGK: [f64; 8] = [
    0.991_455_371_120_812_6,
    0.949_107_912_342_758_5,
    0.864_864_423_359_769_1,
    0.741_531_185_599_394_4,
    0.586_087_235_467_691_1,
    0.405_845_151_377_397_2,
    0.207_784_955_007_898_5,
    0.0,
];
/// クロンロッド 15 点の重み
pub(crate) const WGK: [f64; 8] = [
    0.022_935_322_010_529_22,
    0.063_092_092_629_978_55,
    0.104_790_010_322_250_18,
    0.140_653_259_715_525_92,
    0.169_004_726_639_267_9,
    0.190_350_578_064_785_4,
    0.204_432_940_075_298_9,
    0.209_482_141_084_727_83,
];
/// ガウス 7 点の重み（点は XGK[1], XGK[3], XGK[5], 0）
pub(crate) const WG: [f64; 4] = [0.129_484_966_168_869_7, 0.279_705_391_489_276_7, 0.381_830_050_505_118_9, 0.417_959_183_673_469_4];

/// 関数の値を計算する回数の上限（入れ子の積分全体で共有する）
pub struct Budget {
    left: Cell<u64>,
    /// 誤差の見積もりが目標に届かなかった区間があったか
    pub rough: Cell<bool>,
    /// 0 でない端 $a$ で発散する中身の、点の位置 $a\pm\delta$ の丸めによる誤差が、値の 10⁻⁹ 倍を超えるか
    pub blurred: Cell<bool>,
    /// ∞ までの積分で、振動が小さくならなかった（零点の間の積分が 0 に近づかない。$\int_0^\infty \sin t\,dt$）
    pub nondecay: Cell<bool>,
    /// ∞ までの積分で、振動は小さくなっていくが遅すぎて、収束を確かめられない（$\int_0^\infty \sin t / t^{0.1}\,dt$）
    pub slowdecay: Cell<bool>,
    /// 有限の端の近くで激しく振動する有界な中身を、区間に分けても置き換え（∞ までの積分）でも求められなかった
    /// （$\int_0^{10^4} \sin x^2\,dx$。振動の回数が多すぎる。値は意味の無い数になる。#260）
    pub unresolved: Cell<bool>,
    /// これより小さい誤差は、丸めの程度とみなす（入れ子の積分の外側。内側の値が打ち消し合って 0 の端数だけになると、相対誤差は
    /// いつまでも目標に届かない。`region.rs` が、内側の中身の大きさから決める。ふだんは 0）
    pub floor: Cell<f64>,
    /// 直前に終えた有限の区間の積分の、小区間ごとの値の絶対値の和（$\int\lvert f\rvert$ の見積もり）
    pub size: Cell<f64>,
}

impl Budget {
    pub fn new(evals: u64) -> Budget {
        Budget { left: Cell::new(evals), rough: Cell::new(false), blurred: Cell::new(false), nondecay: Cell::new(false), slowdecay: Cell::new(false), unresolved: Cell::new(false), floor: Cell::new(0.0), size: Cell::new(0.0) }
    }

    /// n 回分を使う。足りなければ false
    pub fn take(&self, n: u64) -> bool {
        let left = self.left.get();
        if left < n || crate::timing::overtime_now_and_then() {
            self.left.set(0);
            return false;
        }
        self.left.set(left - n);
        true
    }

    pub fn left(&self) -> u64 {
        self.left.get()
    }

    pub fn exhausted(&self) -> bool {
        self.left.get() == 0
    }
}

/// 積分の設定
#[derive(Clone, Copy)]
pub struct Tol {
    /// 相対誤差の目標
    pub rel: f64,
    /// 区間の数の上限
    pub panels: usize,
    /// 有限の区間で、t = 中点 + 半幅 · sin(πs/2) と置き換えるか。端で √ の形に 0 になる関数（円の切り口の長さ）・
    /// 端で 1/√ の形に発散する関数は、置き換えるとなめらかになり、区間をほとんど分けずに収束する
    pub ends: bool,
}

/// 区間 [a, b] の 15 点（`out` に入れる。並びは中心、そのあと ±XGK[j]）
fn nodes15(a: f64, b: f64, out: &mut [f64; 15]) {
    let (c, h) = (0.5 * (a + b), 0.5 * (b - a));
    out[0] = c;
    for j in 0..7 {
        out[1 + 2 * j] = c - h * XGK[j];
        out[2 + 2 * j] = c + h * XGK[j];
    }
}

/// 15 点の値から、積分の値と誤差の見積もり（QUADPACK の qk15 と同じ）
fn rule15(a: f64, b: f64, f: &[f64; 15]) -> (f64, f64, f64) {
    let h = 0.5 * (b - a);
    let fc = f[0];
    let mut resk = WGK[7] * fc;
    let mut resg = WG[3] * fc;
    let mut resabs = resk.abs();
    for j in 0..7 {
        let (f1, f2) = (f[1 + 2 * j], f[2 + 2 * j]);
        resk += WGK[j] * (f1 + f2);
        resabs += WGK[j] * (f1.abs() + f2.abs());
        if j % 2 == 1 {
            resg += WG[j / 2] * (f1 + f2);
        }
    }
    let reskh = 0.5 * resk;
    let mut resasc = WGK[7] * (fc - reskh).abs();
    for j in 0..7 {
        resasc += WGK[j] * ((f[1 + 2 * j] - reskh).abs() + (f[2 + 2 * j] - reskh).abs());
    }
    let (result, ah) = (resk * h, h.abs());
    let (resabs, resasc) = (resabs * ah, resasc * ah);
    let raw = ((resk - resg) * h).abs();
    let mut err = raw;
    if resasc != 0.0 && err != 0.0 {
        err = resasc * (200.0 * err / resasc).powf(1.5).min(1.0);
    }
    if resabs > f64::MIN_POSITIVE / (50.0 * f64::EPSILON) {
        err = err.max(50.0 * f64::EPSILON * resabs);
    }
    (result, err, raw)
}

/// [a, b]（有限）の上の f の積分。`f(ts, out)` は 15 点ずつまとめて計算する。値が有限でなければ NaN を返す
fn finite(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, b: f64, tol: Tol, budget: &Budget) -> f64 {
    if a == b {
        return 0.0;
    }
    let mut xs = [0.0; 15];
    let mut fs = [0.0; 15];
    // 区間の値・誤差・分ける所
    let mut eval = |a: f64, b: f64, xs: &mut [f64; 15], fs: &mut [f64; 15]| -> Option<(f64, f64, f64)> {
        if !budget.take(15) {
            return None;
        }
        nodes15(a, b, xs);
        f(xs, fs);
        let r = rule15(a, b, fs);
        if !(r.0.is_finite() && r.1.is_finite()) {
            return None;
        }
        // 折れ目があれば、その位置を 1 点ずつの計算で詰める: 折れ目の左では値が左の直線に、右では右の直線に近い
        let mut err = r.1;
        let cut = match kink(xs, fs) {
            None => 0.5 * (a + b),
            Some(k) => {
                // 折れ目のある区間では、QUADPACK の見積もり（なめらかな関数に合わせて小さめに出る）ではなく、
                // 7 点と 15 点の公式の差そのものを誤差とする
                err = err.max(r.2);
                let (mut lo, mut hi, mut t) = (k.lo, k.hi, k.t);
                for _ in 0..48 {
                    if !budget.take(1) {
                        break;
                    }
                    let mut o = [0.0];
                    f(&[t], &mut o);
                    let (dl, dr) = ((o[0] - quad3(&k.left, t)).abs(), (o[0] - quad3(&k.right, t)).abs());
                    if !(dl.is_finite() && dr.is_finite()) {
                        break;
                    }
                    if dl <= dr { lo = t } else { hi = t }
                    t = 0.5 * (lo + hi);
                    if hi - lo <= 1e-15 * lo.abs().max(hi.abs()).max(1e-300) {
                        break;
                    }
                }
                t
            }
        };
        Some((r.0, err, cut))
    };
    // 区間の並び: (a, b, 値, 誤差, 分ける所)。関数が有限でない点に当たった区間は、値 0・誤差 ∞ にして分け直す
    // （区間の中の 1 点で発散するだけなら、分けると点が区間の端に来て、計算しなくなる）
    let mut panel = |a: f64, b: f64, xs: &mut [f64; 15], fs: &mut [f64; 15]| -> Option<(f64, f64, f64, f64, f64)> {
        if budget.exhausted() {
            return None;
        }
        Some(match eval(a, b, xs, fs) {
            Some((v, e, cut)) => (a, b, v, e, cut),
            None => (a, b, 0.0, f64::INFINITY, 0.5 * (a + b)),
        })
    };
    // 最初は、真ん中から少しずらした所で 2 つに分ける（対称な区間の真ん中 x = 0 は、発散する点・定義されない点のことが多い）
    let split = a + (b - a) * 0.534_726_195_3;
    let (Some(l), Some(r)) = (panel(a, split, &mut xs, &mut fs), panel(split, b, &mut xs, &mut fs)) else { return f64::NAN };
    let mut panels: Vec<(f64, f64, f64, f64, f64)> = vec![l, r];
    // 誤差の大きい順のヒープ（区間の番号つき。分けた区間の古い項目は、誤差が今の値と違うので読み飛ばす）。
    // 値と誤差の合計は増減で持ち、64 回ごとに足し直す（区間が 2 万個でも、分けるたびに全部を見ない）
    let mut heap: BinaryHeap<ByErr> = BinaryHeap::from([ByErr(l.3, 0), ByErr(r.3, 1)]);
    let sums = |ps: &[(f64, f64, f64, f64, f64)]| {
        let total: f64 = ps.iter().map(|p| p.2).sum();
        let err: f64 = ps.iter().map(|p| p.3).sum();
        let size: f64 = ps.iter().map(|p| p.2.abs()).sum();
        (total, err, size)
    };
    // size は ∫|f| の見積もり（正と負が打ち消し合って合計が 0 に近いとき、丸めの誤差の大きさはこれで決まる）
    let (mut total, mut err, mut size) = sums(&panels);
    let mut steps = 0usize;
    loop {
        if steps % 64 == 0 || !err.is_finite() {
            (total, err, size) = sums(&panels);
        }
        // 丸めの誤差だけが残っていれば、それ以上分けても良くならない（1 区間の見積もりの下限は 50ε∫|f|）
        budget.size.set(size);
        if err <= tol.rel * total.abs() || err <= (200.0 * f64::EPSILON * size).max(f64::MIN_POSITIVE).max(budget.floor.get()) {
            return sums(&panels).0;
        }
        // 誤差のいちばん大きい区間を 2 つに分ける
        let k = loop {
            let Some(ByErr(e, k)) = heap.pop() else { return sums(&panels).0 };
            if e.to_bits() == panels[k].3.to_bits() {
                break k;
            }
        };
        let (pa, pb, pv, pe, cut) = panels[k];
        let mid = if cut > pa && cut < pb { cut } else { 0.5 * (pa + pb) };
        if panels.len() >= tol.panels || mid <= pa || mid >= pb {
            // 区間の数の上限・浮動小数点の幅の下限に届いた。有限でない区間が残っていれば、積分できない
            let (total, err, size) = sums(&panels);
            if !err.is_finite() {
                return f64::NAN;
            }
            if err > 1e3 * tol.rel * total.abs().max(1e-3 * size) {
                budget.rough.set(true);
            }
            return total;
        }
        let (Some(l), Some(r)) = (panel(pa, mid, &mut xs, &mut fs), panel(mid, pb, &mut xs, &mut fs)) else { return f64::NAN };
        total += l.2 + r.2 - pv;
        err += l.3 + r.3 - pe;
        size += l.2.abs() + r.2.abs() - pv.abs();
        panels[k] = l;
        panels.push(r);
        heap.push(ByErr(l.3, k));
        heap.push(ByErr(r.3, panels.len() - 1));
        steps += 1;
    }
}

/// 誤差で並べるヒープの項目（誤差, 区間の番号）
struct ByErr(f64, usize);

impl PartialEq for ByErr {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}
impl Eq for ByErr {}
impl PartialOrd for ByErr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for ByErr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0).then(other.1.cmp(&self.1))
    }
}

/// 区間の中の折れ目（傾きが急に変わる所。|x − c|・min・max・領域の切り口の形が変わる所）の見積もり。
/// 両側の直線（左: 点 (xl, yl) を通る傾き sl、右: (xr, yr)・sr）と、その交点 t、折れ目のある範囲 [lo, hi]
struct Kink {
    t: f64,
    lo: f64,
    hi: f64,
    /// 左側・右側の 3 点（2 次式で近似する。直線だと、曲がった側の曲率の分だけ折れ目の位置がずれる）
    left: [(f64, f64); 3],
    right: [(f64, f64); 3],
}

/// 3 点を通る 2 次式の t での値
fn quad3(p: &[(f64, f64); 3], t: f64) -> f64 {
    let [(x0, y0), (x1, y1), (x2, y2)] = *p;
    y0 * (t - x1) * (t - x2) / ((x0 - x1) * (x0 - x2)) + y1 * (t - x0) * (t - x2) / ((x1 - x0) * (x1 - x2)) + y2 * (t - x0) * (t - x1) / ((x2 - x0) * (x2 - x1))
}

/// 15 点の値から折れ目を探す（はっきりした折れ目が無ければ None）。折れ目で区間を分けると、折れ目が区間の端に来るので、
/// 次の段でほぼ誤差が無くなる（真ん中で分け続けるより、ずっと少ない回数で済む）
fn kink(xs: &[f64; 15], fs: &[f64; 15]) -> Option<Kink> {
    let mut idx: [usize; 15] = std::array::from_fn(|i| i);
    idx.sort_by(|&i, &j| xs[i].total_cmp(&xs[j]));
    let x: [f64; 15] = std::array::from_fn(|k| xs[idx[k]]);
    let y: [f64; 15] = std::array::from_fn(|k| fs[idx[k]]);
    if !y.iter().all(|v| v.is_finite()) {
        return None;
    }
    let s: [f64; 14] = std::array::from_fn(|k| (y[k + 1] - y[k]) / (x[k + 1] - x[k]));
    // 2 階の差分（点 k+1 の近くの曲がり方）
    let d2: [f64; 13] = std::array::from_fn(|k| (s[k + 1] - s[k]).abs() / (x[k + 2] - x[k]));
    let (km, m) = d2.iter().enumerate().fold((0, 0.0f64), |acc, (k, &v)| if v > acc.1 { (k, v) } else { acc });
    let others = d2.iter().enumerate().filter(|(k, _)| k + 1 < km || *k > km + 1).map(|(_, v)| *v).fold(0.0f64, f64::max);
    // 折れ目は [x_km, x_{km+2}] の中。両側のきれいな直線（左は点 km−1, km、右は点 km+2, km+3）の交点
    if !(m > 0.0 && m > 100.0 * others) || km < 2 || km + 4 > 14 {
        return None;
    }
    let (xl, yl, sl) = (x[km], y[km], s[km - 1]);
    let (xr, yr, sr) = (x[km + 2], y[km + 2], s[km + 2]);
    if sl == sr {
        return None;
    }
    let t = (yr - yl + sl * xl - sr * xr) / (sl - sr);
    let t = if t > x[km] && t < x[km + 2] { t } else { 0.5 * (x[km] + x[km + 2]) };
    Some(Kink { t, lo: x[km], hi: x[km + 2], left: [(x[km - 2], y[km - 2]), (x[km - 1], y[km - 1]), (x[km], y[km])], right: [(x[km + 2], y[km + 2]), (x[km + 3], y[km + 3]), (x[km + 4], y[km + 4])] })
}

/// [a, b] の上の f の積分（端は ±∞ でもよい。a > b なら符号を変える）。値が有限でなければ NaN
pub fn integrate(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, b: f64, tol: Tol, budget: &Budget) -> f64 {
    if a.is_nan() || b.is_nan() {
        return f64::NAN;
    }
    if a > b {
        return -integrate(f, b, a, tol, budget);
    }
    if a == b {
        return 0.0;
    }
    match (a.is_finite(), b.is_finite()) {
        (true, true) if tol.ends => {
            // t = c + h sin(πs/2)、dt = h (π/2) cos(πs/2) ds
            let (c, h) = (0.5 * (a + b), 0.5 * (b - a));
            let q = std::f64::consts::FRAC_PI_2;
            let mut ts = [0.0; 15];
            let mut g = |ss: &[f64], out: &mut [f64]| {
                let n = ss.len();
                for (t, &s) in ts[..n].iter_mut().zip(ss) {
                    *t = c + h * (q * s).sin();
                }
                f(&ts[..n], out);
                for (o, &s) in out.iter_mut().zip(ss) {
                    *o *= h * q * (q * s).cos();
                }
            };
            finite(&mut g, -1.0, 1.0, tol, budget)
        }
        (true, true) => finite(f, a, b, tol, budget),
        (true, false) => infinite(f, a, 1.0, tol, budget),
        (false, true) => infinite(f, b, -1.0, tol, budget),
        (false, false) => infinite(f, 0.0, 1.0, tol, budget) + infinite(f, 0.0, -1.0, tol, budget),
    }
}

/// 端の近くを調べた結果、値を出せないとき（計画 `docs/plan-stage2b-integrals.md` の 2.2）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Trouble {
    /// 端 `at` の近くで |f| が |t − at|^power（power ≤ −1）のように大きくなり、積分が発散する
    Diverges { at: f64, power: f64 },
    /// 端 `at` の近くで、収束が遅すぎる（−1 < power ≤ −0.956）・きれいな累乗にならない・振動しながら大きくなる
    /// ので、収束するかを確かめられない
    Unsure { at: f64, power: f64, oscillating: bool },
    /// 発散しうる点（分母が 0 になる所など）が多すぎて、区間を分けきれない
    TooManyPoints,
    /// 区間が端 `at` の数の大きさに比べて短すぎて（端の数の ulp の数百倍まで）、端の近くで |f| がどう大きくなるかを調べられない（#302）
    Unchecked { at: f64 },
}

/// 端 `a` から内側へ、幅 h の区間（dir > 0 なら [a, a + h]、dir < 0 なら [a − h, a]）の、ふつうの向きの積分。端に向かって幅を半分ずつにした区間
/// $[a + h 2^{-k-1}, a + h 2^{-k}]$ に分けて積分し、区間ごとの |f| の最大 $M_k$ の増え方から、端での f の振る舞い
/// $f \approx C (t - a)^p$ の p を見積もる（$M_k \propto 2^{-kp}$）。
/// - p ≤ −1（振動していない）: 発散する
/// - −1 < p ≤ −0.956、または p < −0.5 で見積もりが区間ごとにそろわない（$1/(t \ln^2 t)$）: 確かめられない
/// - それ以外: 収束する。最後の区間から先の分は、公比 $r = 2^{-(p+1)}$ の等比級数で足す
fn toward_end(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, dir: f64, h: f64, tol: Tol, budget: &Budget) -> Result<f64, Trouble> {
    toward_end_until(f, a, dir, h, tol, budget, end_min_width(a, h))
}

/// 端 `a` から幅 h の区間を調べるときの、端からの距離の下限。ふつうは端の数の桁の 10⁻¹²（a + δ が a と区別できる所まで）。
/// 区間が端の数に比べて短く（h < 10⁻⁹|a|）、それでは端の近くを 10 区間まで分けられないときは、幅の 2⁻¹⁰ まで
/// （ただし端の数の ulp の 64 倍より細かくはしない）。∫_{10⁶}^{10⁶+10⁻⁴} dx/(x − 10⁶) が区間 5 つで止まり、
/// 端の |f| の大きくなり方を見ずに有限の値を返していた（#302）
fn end_min_width(a: f64, h: f64) -> f64 {
    (1e-12 * a.abs()).min(h * 2f64.powi(-10)).max(64.0 * f64::EPSILON * a.abs())
}

/// [`toward_end`] で、端からの距離が `min_width` より細かい所は計算しない（主値の両側の和は、端の数の桁の 10⁻⁶ まで）
fn toward_end_until(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, dir: f64, h: f64, tol: Tol, budget: &Budget, min_width: f64) -> Result<f64, Trouble> {
    const SHELLS: usize = 60;
    // 区間ごとの (積分, 幅, |f| の最大)
    let mut shells: Vec<(f64, f64, f64)> = Vec::with_capacity(SHELLS);
    let mut sum = 0.0;
    // 端の近くの区間で、誤差が目標に届かなかったか（激しく振動して区間の数の上限に届いた）
    let was_rough = budget.rough.replace(false);
    // `bounded`: 調べた区間で |f| が大きくなっていない（端で有界）
    let reciprocal = |f: &mut dyn FnMut(&[f64], &mut [f64]), budget: &Budget, bounded: bool| -> Option<f64> {
        // t = a ± 1/u と置き換えて、u の ∞ までの積分にする（∫_a^{a+h} f dt = ∫_{1/h}^∞ f(a + 1/u) / u² du。
        // sin(1/t) のように端の近くで激しく振動する関数も、振動の加速 [`oscillatory`] で求まる）
        let was = budget.rough.replace(false);
        let mut ts = [0.0; 15];
        let mut g = |us: &[f64], out: &mut [f64]| {
            let n = us.len();
            for (t, &u) in ts[..n].iter_mut().zip(us) {
                *t = a + dir / u;
            }
            f(&ts[..n], out);
            for (o, &u) in out.iter_mut().zip(us) {
                *o = if *o == 0.0 { 0.0 } else { *o / (u * u) };
            }
        };
        // 置き換えた先は ∞ までの積分なので、振動の加速が「零点の間の積分が小さくならない」（nondecay・slowdecay）を立てることがある。
        // 端で f が有界なら、置き換えた中身は |f|/u² で抑えられて必ず収束するので、これは振動が速すぎて零点の間を見誤ったもの:
        // 「収束しません」は残さず、求められなかった（unresolved）とする（#260。∫₀^{10⁴} sin(x²) に「上の端までの積分が振動し続けて」と言っていた）。
        // 端で f が大きくなる（sin(1/t)/t²）なら、今までどおり残す
        let (nondecay, slowdecay) = (budget.nondecay.get(), budget.slowdecay.get());
        let v = integrate(&mut g, 1.0 / h, f64::INFINITY, tol, budget);
        if bounded && (budget.nondecay.get() > nondecay || budget.slowdecay.get() > slowdecay) {
            budget.nondecay.set(nondecay);
            budget.slowdecay.set(slowdecay);
            budget.unresolved.set(true);
        }
        let rough = budget.rough.replace(was);
        (v.is_finite() && !rough && !budget.exhausted()).then_some(v)
    };
    let unresolved = |budget: &Budget| budget.rough.get();
    // 端のすぐ近くの区間で、中身が有限でない値になって積分できなかったか（#299）
    let mut hit_nonfinite = false;
    // 端の数の桁の 10⁻¹² より細い区間（区間が端の数に比べて短いときだけ調べる。#302）で、誤差の見積もりが目標に届かなかったか。
    // そこでは点の位置の丸め（端の数の ulp）だけで届かないのがふつうなので、置き換え（reciprocal）の合図にはしない
    // （置き換えても同じ丸めで求まらず、計算の回数を使い切っていた）。届かなかったことは、最後に budget.rough に残す
    let mut fine_rough = false;
    for k in 0..SHELLS {
        let outer = h * 0.5f64.powi(k as i32);
        let inner = 0.5 * outer;
        // 端の数の桁より細かい所は計算しない（a + δ が a と区別できない）
        if inner < min_width || inner < f64::MIN_POSITIVE * 1e10 {
            break;
        }
        // 区間の数の上限: 端から遠い区間（幅が広く、振動の回数が多いかもしれない）ほど多く、端に近づくほど少なく
        // （sin(1/t) のように端の近くで激しく振動する関数で、細い区間に計算を使い切らない。値は幅 × 最大 で抑えられる）
        let shell_tol = Tol { rel: tol.rel, panels: (tol.panels >> k.min(20)).max(200), ends: false };
        let (lo, hi) = if dir > 0.0 { (a + inner, a + outer) } else { (a - outer, a - inner) };
        let mut big = 0.0f64;
        let mut g = |ts: &[f64], out: &mut [f64]| {
            f(ts, out);
            for v in out.iter() {
                if v.is_finite() {
                    big = big.max(v.abs());
                }
            }
        };
        let fine = inner < 1e-12 * a.abs();
        let rough_before = fine.then(|| budget.rough.replace(false));
        let c = finite(&mut g, lo, hi, shell_tol, budget);
        if let Some(r) = rough_before {
            fine_rough |= budget.rough.get();
            budget.rough.set(r);
        }
        if !c.is_finite() {
            // 端のすぐ近くで中身が ∞ になる（1/(1 − cos x) は |x| < 10⁻⁸ で cos x が丸めで 1 になり、1/0。展開した (x − 3)² は
            // 打ち消し合いで 0 になる）。ここで止めて、それまでの区間で発散が分かれば発散、分からなければ今までどおり値を出さない（#299）
            hit_nonfinite = true;
            break;
        }
        sum += c;
        shells.push((c, outer - inner, big));
        if budget.exhausted() {
            return Ok(f64::NAN);
        }
        // 端の近くで f が大きくならず、残りの区間の分（幅 × 最大 の和は、この区間の分の 2 倍まで）が無視できるなら、先へ進まない
        if k >= 8 && big <= 2.0 * shells[k - 4].2 && 2.0 * (outer - inner) * big <= 1e-4 * tol.rel * sum.abs() {
            break;
        }
    }
    let n = shells.len();
    // 区間の番号 k に対する log₂ M_k の傾き = −p（最小二乗）
    let slope = |from: usize, to: usize| -> Option<f64> {
        let pts: Vec<(f64, f64)> = (from..to).filter(|&k| shells[k].2 > 0.0).map(|k| (k as f64, shells[k].2.log2())).collect();
        if pts.len() < 3 {
            return None;
        }
        let m = pts.len() as f64;
        let (sx, sy) = pts.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
        let (mx, my) = (sx / m, sy / m);
        let (num, den) = pts.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + (x - mx) * (y - my), b + (x - mx) * (x - mx)));
        Some(num / den)
    };
    let last = n.saturating_sub(16);
    // 振動して打ち消し合っているか（積分が、幅 × 最大 よりずっと小さい）
    let cancel = shells[last..].iter().filter(|(c, w, m)| c.abs() < 0.1 * w * m).count();
    let oscillating = cancel * 2 > n - last;
    // はっきり発散している: 振動せず、最後の 8 区間でも 16 区間でも |f| が −1 乗かそれより速く大きくなる。
    // 端のすぐ近くの区間が丸めの雑音で積分しきれなくても（(x² − 2)² の √2 の近く。誤差が目標に届かない・中身が ∞）、それより外の区間で決まる（#299）
    let divergence = match (n >= 8 && !oscillating, slope(n.saturating_sub(8), n), slope(last, n)) {
        (true, Some(second), Some(all)) if second >= 0.999 && all >= 0.999 => Some(Trouble::Diverges { at: a, power: -second.max(all) }),
        _ => None,
    };
    if hit_nonfinite {
        return match divergence {
            Some(t) => Err(t),
            None => Ok(f64::NAN),
        };
    }
    // 端で |f| が大きくなっていないか（どの区間の最大も、端から最も遠い 2 区間の最大の 4 倍まで）
    let bounded = shells.len() >= 2 && {
        let far = shells[0].2.max(shells[1].2);
        shells.iter().all(|s| s.2 <= 4.0 * far)
    };
    if unresolved(budget) && divergence.is_none() {
        if let Some(v) = reciprocal(f, budget, bounded) {
            budget.rough.set(was_rough);
            return Ok(v);
        }
    }
    budget.rough.set(was_rough || budget.rough.get() || fine_rough);
    // 打ち切った先の分: 最後の 2 区間の比を公比とする等比級数（端で f が有限なら、公比はほぼ 1/2）
    let geometric_tail = |shells: &[(f64, f64, f64)]| -> f64 {
        let n = shells.len();
        if n < 2 {
            return 0.0;
        }
        let r = shells[n - 1].0 / shells[n - 2].0;
        if r.is_finite() && r > 0.0 && r < 0.9 { shells[n - 1].0 * r / (1.0 - r) } else { 0.0 }
    };
    if n < 8 {
        // 区間が端の数に比べて短く、端からの距離の下限までに 8 区間に分けられなかった（#302）。|f| が大きくなっていくなら、
        // ある区間だけで傾きを見て、−1 乗かそれより速ければ発散。区間が 3 つも無ければ調べられないので値を出さない
        if !bounded {
            if n < 3 {
                return Err(Trouble::Unchecked { at: a });
            }
            if let Some(s) = slope(0, n).filter(|&s| s >= 0.999 && !oscillating) {
                return Err(Trouble::Diverges { at: a, power: -s });
            }
        }
        return Ok(sum + geometric_tail(&shells));
    }
    if 2.0 * shells.last().map_or(0.0, |s| s.1 * s.2) <= 1e-4 * tol.rel * sum.abs() && shells.len() < SHELLS {
        return Ok(sum + geometric_tail(&shells));
    }
    // 最後の 8 区間の傾き（端のすぐ近くの p）と、真ん中の 8 区間の傾き。きれいな累乗 (t − a)^p ならそろう。
    // 1/(t ln² t) のように累乗からずれる関数は、端に近づくほど傾きが −1 に寄っていくのでそろわない
    let mid = (n / 2).saturating_sub(4);
    let (Some(all), Some(middle), Some(second)) = (slope(last, n), slope(mid, (mid + 8).min(n)), slope(n - 8, n)) else {
        // 端の近くで f が 0（区間の外を 0 にした場合分けなど）
        return Ok(sum + geometric_tail(&shells));
    };
    let (p, p_first) = (-second, -middle);
    let at = a;
    if oscillating {
        if let Some(v) = reciprocal(f, budget, bounded) {
            return Ok(v);
        }
    }
    if p <= -0.999 || -all <= -0.999 {
        return Err(if oscillating { Trouble::Unsure { at, power: p, oscillating } } else { Trouble::Diverges { at, power: p.min(-all) } });
    }
    if p < -0.956 || (p < -0.5 && (p - p_first).abs() > 0.01) {
        // 端が 0 なら、端のすぐ近くまで点を取れる。t = 1/u と置いて、ゆっくり小さくなる ∞ までの積分として求める
        if a == 0.0 && !oscillating {
            if let Some(v) = crate::quad_tail::at_zero(f, dir, h, tol, budget) {
                return Ok(v);
            }
        }
        return Err(Trouble::Unsure { at, power: p, oscillating });
    }
    // 先の分: 公比 r の等比級数（振動していて区間ごとの値がそろわなければ、足さずに誤差として見る）
    let r = 2f64.powf(-(p + 1.0));
    let (c_last, w_last, m_last) = shells[n - 1];
    let tail = if oscillating { 0.0 } else { c_last * r / (1.0 - r) };
    let bound = w_last * m_last * r / (1.0 - r);
    // 端までの距離の相対誤差は ulp(a)/δ。最後の区間がいちばん大きい
    if p < 0.0 && 2.0 * p.abs() * c_last.abs() * f64::EPSILON * a.abs() / w_last > 1e-9 * sum.abs() {
        budget.blurred.set(true);
    }
    if bound > 1e3 * tol.rel * sum.abs().max(f64::MIN_POSITIVE) && oscillating {
        budget.rough.set(true);
    }
    Ok(sum + tail)
}

/// 端 `a` の近く（dir の向きに幅 h）で、積分が発散しないか・収束を確かめられるか（変数上限の積分 $\int_a^x$ の端を先に調べる）
pub fn end_check(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, dir: f64, h: f64) -> Option<Trouble> {
    let budget = Budget::new(600_000);
    toward_end(f, a, dir, h, Tol { rel: 1e-10, panels: 2000, ends: false }, &budget).err()
}

/// 中身の山 1 つ（[`humps`]）: 頂上に近い点・その高さ・高さが 1000 分の 1 に落ちるまでの幅・区間を分ける、頂上からの離れ
/// （その幅から 4 倍ずつ、高さの 10⁻¹⁷ まで。裾の分も落とさない）
struct Hump {
    at: f64,
    height: f64,
    width: f64,
    steps: Vec<f64>,
}

/// 点 `centers`（式から分かる山の真ん中の候補）と区間の端・0 の近くを、幅を √2 倍ずつ広げながら見て、山を探す
fn humps(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, b: f64, centers: &[f64]) -> Vec<Hump> {
    let mut starts: Vec<f64> = centers.iter().copied().chain([0.0, a, b]).filter(|c| c.is_finite() && *c >= a && *c <= b).collect();
    starts.sort_by(f64::total_cmp);
    starts.dedup();
    let reach = if (b - a).is_finite() { b - a } else { 1e15 };
    let steps = (2.0 * reach.max(1.0).log2()).ceil() as i32;
    let size = |f: &mut dyn FnMut(&[f64], &mut [f64]), t: f64| {
        let mut out = [0.0];
        f(&[t], &mut out);
        if out[0].is_finite() { out[0].abs() } else { 0.0 }
    };
    let mut found = Vec::new();
    for c in starts {
        let (mut at, mut height) = (c, size(f, c));
        for k in -20..=steps {
            let d = 2f64.powf(0.5 * k as f64);
            for t in [c - d, c + d] {
                if t > a && t < b {
                    let v = size(f, t);
                    if v > height {
                        (at, height) = (t, v);
                    }
                }
            }
        }
        if height == 0.0 {
            continue;
        }
        // 両側とも小さくなる幅（ならない側は区間の外まで続く）
        let low = |f: &mut dyn FnMut(&[f64], &mut [f64]), t: f64| t <= a || t >= b || size(f, t) < 1e-3 * height;
        let width = (-20..=steps).map(|k| 2f64.powf(0.5 * k as f64)).find(|&d| low(f, at - d) && low(f, at + d)).unwrap_or(f64::INFINITY);
        let mut steps = vec![width];
        while let Some(&d) = steps.last().filter(|d| **d < reach && steps.len() < 16) {
            if [at - d, at + d].iter().all(|&t| t <= a || t >= b || size(f, t) < 1e-17 * height) {
                break;
            }
            steps.push(4.0 * d);
        }
        found.push(Hump { at, height, width, steps });
    }
    found
}

/// [`integrate_split`] の後で、中身の山（`centers` は式から分かる真ん中の候補）を本当に見たかを確かめる。区間が山よりずっと広いと、
/// 求積の点が 1 つも山に入らず、0 をよい精度の答えとして返すため（$\int_{-10^5}^{10^5}e^{-t^2}dt$）。見ていない山があれば、そこで分けて求め直す
#[allow(clippy::too_many_arguments)]
pub fn integrate_humps(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, b: f64, cuts: &[f64], centers: &[f64], pv: bool, tol: Tol, budget: &Budget) -> Result<f64, Trouble> {
    if a > b {
        return integrate_humps(f, b, a, cuts, centers, pv, tol, budget).map(|v| -v);
    }
    // 主値は、分ける点が特異点なので足さない。短い区間の求積は、点が山より細かい
    if pv || a.is_nan() || b.is_nan() || (b - a < 64.0 && centers.is_empty()) {
        return integrate_split(f, a, b, cuts, pv, tol, budget);
    }
    let found = humps(f, a, b, centers);
    let top = found.iter().fold(0.0f64, |m, h| m.max(h.height));
    let watched: Vec<&Hump> = found.iter().filter(|h| h.height > 1e-10 * top && h.width.is_finite()).collect();
    let nearest = Cell::new(vec![f64::INFINITY; watched.len()]);
    let value = {
        let mut seen = |ts: &[f64], out: &mut [f64]| {
            let mut near = nearest.take();
            for (n, h) in near.iter_mut().zip(&watched) {
                *n = ts.iter().fold(*n, |m, t| m.min((t - h.at).abs()));
            }
            nearest.set(near);
            f(ts, out);
        };
        integrate_split(&mut seen, a, b, cuts, pv, tol, budget)?
    };
    let missed = nearest.take().iter().zip(&watched).any(|(n, h)| *n > 0.5 * h.width);
    if !missed {
        return Ok(value);
    }
    let mut more = cuts.to_vec();
    for h in &watched {
        more.push(h.at);
        more.extend(h.steps.iter().flat_map(|d| [h.at - d, h.at + d]));
    }
    integrate_split(f, a, b, &more, pv, tol, budget)
}

/// 区間 [a, b]（端は ±∞ でもよい。a > b なら符号を変える）の f の積分を、点 `cuts` で分けて求める。
/// 有限の端（分けた点も、小区間の端になる）ごとに [`toward_end`] で発散しないかを確かめる。
/// `pv` なら、区間の中の点 c では、c から等しい距離の両側をまとめて積分する（コーシーの主値。$\frac1t$ の打ち消し合いを使う）
pub fn integrate_split(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, b: f64, cuts: &[f64], pv: bool, tol: Tol, budget: &Budget) -> Result<f64, Trouble> {
    if a.is_nan() || b.is_nan() {
        return Ok(f64::NAN);
    }
    if a > b {
        return integrate_split(f, b, a, cuts, pv, tol, budget).map(|v| -v);
    }
    if a == b {
        return Ok(0.0);
    }
    let mut inner: Vec<f64> = cuts.iter().copied().filter(|c| *c > a && *c < b && c.is_finite()).collect();
    inner.sort_by(f64::total_cmp);
    inner.dedup();
    // 無限の端は、最後の点から先を今までの無限区間の積分にする（振動の加速も含む）。その前の 1 区間は有限の端の扱い
    let mut total = 0.0;
    let (mut lo, mut hi) = (a, b);
    if !a.is_finite() || !b.is_finite() {
        let mut fin: Vec<f64> = inner.clone();
        if fin.is_empty() {
            fin.push(if a.is_finite() { a } else if b.is_finite() { b } else { 0.0 });
        }
        let first = if a.is_finite() { a } else { fin[0] };
        let last = if b.is_finite() { b } else { *fin.last().unwrap() };
        if !b.is_finite() {
            let start = last + last.abs().max(1.0);
            total += integrate(f, start, f64::INFINITY, tol, budget);
            hi = start;
        }
        if !a.is_finite() {
            let end = first - first.abs().max(1.0);
            total += integrate(f, f64::NEG_INFINITY, end, tol, budget);
            lo = end;
        }
        if !total.is_finite() {
            return Ok(f64::NAN);
        }
        inner.retain(|c| *c > lo && *c < hi);
    }
    let mut points = vec![lo];
    points.extend(&inner);
    points.push(hi);
    // 主値: 区間の中の点ごとに、両側の等しい距離 hs の所までをまとめて積分する
    let mut sym: Vec<(f64, f64)> = Vec::new();
    if pv {
        // 両側の幅 hs: 隣が区間の端ならその端まで、隣も分ける点なら、その点との中点まで（両側の対称な所どうしが重ならない）
        let last = points.len() - 1;
        for k in 1..last {
            let c = points[k];
            let left = if k - 1 == 0 { points[0] } else { 0.5 * (points[k - 1] + c) };
            let right = if k + 1 == last { points[last] } else { 0.5 * (c + points[k + 1]) };
            sym.push((c, (c - left).min(right - c)));
        }
    }
    // 端から端までの小区間。主値なら、点の周りの対称な所を除いた残り
    let mut pieces: Vec<(f64, f64)> = Vec::new();
    for k in 0..points.len() - 1 {
        let (mut x0, mut x1) = (points[k], points[k + 1]);
        if pv {
            if k > 0 {
                x0 = sym[k - 1].0 + sym[k - 1].1;
            }
            if k + 1 < points.len() - 1 {
                x1 = sym[k].0 - sym[k].1;
            }
        }
        if x1 > x0 {
            pieces.push((x0, x1));
        }
    }
    for (i, &(x0, x1)) in pieces.iter().enumerate() {
        let h = 0.5 * (x1 - x0);
        total += toward_end(f, x0, 1.0, h, tol, budget)?;
        let right = toward_end(f, x1, -1.0, h, tol, budget)?;
        total += right;
        if !right.is_finite() {
            // 分けた点の左側で、中身が有限でない所に当たって値が出なかった。丸めで中身が ∞ になる所が点の片側に寄っていると
            // （1/(1 − cos x) の 0 を、cos x = 1 になる幅 2×10⁻⁸ の端で分けた）、反対側からは |f| の大きくなり方が見えて発散と分かる（#299）
            if let Some(&(y0, y1)) = pieces.get(i + 1).filter(|p| p.0 == x1) {
                toward_end(f, y0, 1.0, 0.5 * (y1 - y0), tol, budget)?;
            }
        }
        if !total.is_finite() {
            return Ok(f64::NAN);
        }
    }
    for (c, hs) in sym {
        // g(u) = f(c + u) + f(c − u)（u ∈ (0, hs]）。c + u の丸め（絶対で ε|c|）で f は相対 ε|c|/u ずれるので、
        // 打ち消し合って丸めの大きさ以下になった g は 0 とみなす（1/(t − 1) の両側は、ちょうど打ち消し合う）
        let mut buf = Vec::new();
        let mut g = |us: &[f64], out: &mut [f64]| {
            let n = us.len();
            buf.clear();
            buf.extend(us.iter().map(|u| c + u));
            buf.extend(us.iter().map(|u| c - u));
            let mut both = vec![0.0; 2 * n];
            f(&buf, &mut both);
            for k in 0..n {
                let (l, r) = (both[k], both[n + k]);
                let noise = 64.0 * f64::EPSILON * (c.abs() + us[k]) * (l.abs() + r.abs()) / us[k];
                let v = l + r;
                out[k] = if v.abs() <= noise { 0.0 } else { v };
            }
        };
        total += toward_end_until(&mut g, 0.0, 1.0, hs, tol, budget, 1e-6 * c.abs()).map_err(|e| match e {
            Trouble::Diverges { power, .. } => Trouble::Diverges { at: c, power },
            Trouble::Unsure { power, oscillating, .. } => Trouble::Unsure { at: c, power, oscillating },
            Trouble::Unchecked { .. } => Trouble::Unchecked { at: c },
            t => t,
        })?;
    }
    Ok(total)
}

// ---- 値が複素数の積分（文書 6 の Z2。複素積分 ∮ f(z) dz を媒介変数にした 1 変数の積分） ----

/// 15 点の複素数の値から、積分の値・誤差の見積もり・|f| の積分。誤差は実部・虚部それぞれの QUADPACK の見積もり（[`rule15`]）の大きい方
fn rule15_c(a: f64, b: f64, f: &[C; 15]) -> (C, f64, f64) {
    let re: [f64; 15] = std::array::from_fn(|k| f[k].re);
    let im: [f64; 15] = std::array::from_fn(|k| f[k].im);
    let (vr, er, _) = rule15(a, b, &re);
    let (vi, ei, _) = rule15(a, b, &im);
    let size = 0.5 * (b - a).abs() * (WGK[7] * f[0].norm() + (0..7).map(|j| WGK[j] * (f[1 + 2 * j].norm() + f[2 + 2 * j].norm())).sum::<f64>());
    (C::new(vr, vi), er.max(ei), size)
}

fn c_finite(v: C) -> bool {
    v.re.is_finite() && v.im.is_finite()
}

/// [`finite`] の複素数の版（折れ目の探しは無し）。[a, b]（有限）の上の f の積分。値が有限でなければ NaN。
/// 止める条件は、誤差の合計 ≤ 目標 × max(|値の合計|, 10⁻³ ∫|f|)（複素数の大きさ。実部か虚部の片方が 0 の値 2πi でも、相手の大きさで止まる。
/// 打ち消し合って 0 になる区間（$\int_{\pi/2}^{\pi} e^{4it}\,dt$）は、丸めの誤差（QUADPACK の見積もりの下限 50ε ∫|f|）の 10 倍の
/// 絶対の誤差 10⁻¹³ ∫|f| で止める。実数の版のように区間の数の上限まで分け続けて「届かない」にしない）
pub(crate) fn finite_c(f: &mut dyn FnMut(&[f64], &mut [C]), a: f64, b: f64, tol: Tol, budget: &Budget) -> C {
    let zero = C::new(0.0, 0.0);
    let nan = C::new(f64::NAN, f64::NAN);
    if a == b {
        return zero;
    }
    let mut xs = [0.0; 15];
    let mut fs = [zero; 15];
    // 区間 (a, b, 値, 誤差, |f| の積分)。関数が有限でない点に当たった区間は、値 0・誤差 ∞ にして分け直す
    let mut panel = |a: f64, b: f64| -> Option<(f64, f64, C, f64, f64)> {
        if !budget.take(15) {
            return None;
        }
        nodes15(a, b, &mut xs);
        f(&xs, &mut fs);
        let (v, e, size) = rule15_c(a, b, &fs);
        Some(if c_finite(v) && e.is_finite() && size.is_finite() { (a, b, v, e, size) } else { (a, b, zero, f64::INFINITY, 0.0) })
    };
    let split = a + (b - a) * 0.534_726_195_3;
    let (Some(l), Some(r)) = (panel(a, split), panel(split, b)) else { return nan };
    let mut panels: Vec<(f64, f64, C, f64, f64)> = vec![l, r];
    let mut heap: BinaryHeap<ByErr> = BinaryHeap::from([ByErr(l.3, 0), ByErr(r.3, 1)]);
    let sums = |ps: &[(f64, f64, C, f64, f64)]| {
        let total: C = ps.iter().map(|p| p.2).sum();
        let err: f64 = ps.iter().map(|p| p.3).sum();
        let size: f64 = ps.iter().map(|p| p.4).sum();
        (total, err, size)
    };
    let goal = |total: C, size: f64| tol.rel * total.norm().max(1e-3 * size);
    let (mut total, mut err, mut size) = sums(&panels);
    let mut steps = 0usize;
    loop {
        if steps % 64 == 0 || !err.is_finite() {
            (total, err, size) = sums(&panels);
        }
        if err <= goal(total, size) || err <= f64::MIN_POSITIVE {
            return sums(&panels).0;
        }
        let k = loop {
            let Some(ByErr(e, k)) = heap.pop() else { return sums(&panels).0 };
            if e.to_bits() == panels[k].3.to_bits() {
                break k;
            }
        };
        let (pa, pb, pv, pe, ps) = panels[k];
        let mid = 0.5 * (pa + pb);
        if panels.len() >= tol.panels || mid <= pa || mid >= pb {
            let (total, err, size) = sums(&panels);
            if !err.is_finite() {
                return nan;
            }
            if err > 1e3 * goal(total, size) {
                budget.rough.set(true);
            }
            return total;
        }
        let (Some(l), Some(r)) = (panel(pa, mid), panel(mid, pb)) else { return nan };
        total += l.2 + r.2 - pv;
        err += l.3 + r.3 - pe;
        size += l.4 + r.4 - ps;
        panels[k] = l;
        panels.push(r);
        heap.push(ByErr(l.3, k));
        heap.push(ByErr(r.3, panels.len() - 1));
        steps += 1;
    }
}

/// [`toward_end`] の複素数の版: 端 `a` から内側へ幅 h の積分を、端に向かって幅を半分ずつにした区間に分けて求め、区間ごとの |f| の最大の
/// 増え方から端での振る舞い $\lvert f\rvert \approx C \lvert t - a\rvert^p$ の p を見積もる。p ≤ −1 なら発散（経路の上の極）、
/// −1 < p ≤ −0.956 などは確かめられない（[`Trouble`]）。端の近くで激しく振動する関数の加速（実数の版の `reciprocal`）は無い
fn toward_end_c(f: &mut dyn FnMut(&[f64], &mut [C]), a: f64, dir: f64, h: f64, tol: Tol, budget: &Budget) -> Result<C, Trouble> {
    const SHELLS: usize = 60;
    let nan = C::new(f64::NAN, f64::NAN);
    let min_width = end_min_width(a, h);
    // 区間ごとの (積分, 幅, |f| の最大)
    let mut shells: Vec<(C, f64, f64)> = Vec::with_capacity(SHELLS);
    let mut sum = C::new(0.0, 0.0);
    for k in 0..SHELLS {
        let outer = h * 0.5f64.powi(k as i32);
        let inner = 0.5 * outer;
        if inner < min_width || inner < f64::MIN_POSITIVE * 1e10 {
            break;
        }
        let shell_tol = Tol { rel: tol.rel, panels: (tol.panels >> k.min(20)).max(200), ends: false };
        let (lo, hi) = if dir > 0.0 { (a + inner, a + outer) } else { (a - outer, a - inner) };
        let mut big = 0.0f64;
        let mut g = |ts: &[f64], out: &mut [C]| {
            f(ts, out);
            for v in out.iter() {
                if c_finite(*v) {
                    big = big.max(v.norm());
                }
            }
        };
        let c = finite_c(&mut g, lo, hi, shell_tol, budget);
        if !c_finite(c) || budget.exhausted() {
            return Ok(nan);
        }
        sum += c;
        shells.push((c, outer - inner, big));
        if k >= 8 && big <= 2.0 * shells[k - 4].2 && 2.0 * (outer - inner) * big <= 1e-4 * tol.rel * sum.norm() {
            break;
        }
    }
    // 打ち切った先の分: 最後の 2 区間の比を公比とする等比級数（端で f が有限なら、公比はほぼ 1/2 の実数）
    let geometric_tail = |shells: &[(C, f64, f64)]| -> C {
        let n = shells.len();
        if n < 2 || shells[n - 2].0.norm() == 0.0 {
            return C::new(0.0, 0.0);
        }
        let r = shells[n - 1].0 / shells[n - 2].0;
        if c_finite(r) && r.im.abs() < 0.1 && r.re > 0.0 && r.re < 0.9 { shells[n - 1].0 * r / (1.0 - r) } else { C::new(0.0, 0.0) }
    };
    let n = shells.len();
    let slope = |from: usize, to: usize| -> Option<f64> {
        let pts: Vec<(f64, f64)> = (from..to).filter(|&k| shells[k].2 > 0.0).map(|k| (k as f64, shells[k].2.log2())).collect();
        if pts.len() < 3 {
            return None;
        }
        let m = pts.len() as f64;
        let (sx, sy) = pts.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
        let (mx, my) = (sx / m, sy / m);
        let (num, den) = pts.iter().fold((0.0, 0.0), |(a, b), (x, y)| (a + (x - mx) * (y - my), b + (x - mx) * (x - mx)));
        Some(num / den)
    };
    if n < 8 && !(n >= 2 && shells.iter().all(|s| s.2 <= 4.0 * shells[0].2.max(shells[1].2))) {
        // 実数の版と同じ（#302）: 区間が端の数に比べて短く、8 区間に分けられないまま |f| が大きくなっていく
        if n < 3 {
            return Err(Trouble::Unchecked { at: a });
        }
        let oscillating = shells.iter().filter(|(c, w, m)| c.norm() < 0.1 * w * m).count() * 2 > n;
        if let Some(s) = slope(0, n).filter(|&s| s >= 0.999 && !oscillating) {
            return Err(Trouble::Diverges { at: a, power: -s });
        }
    }
    if n < 8 || (2.0 * shells[n - 1].1 * shells[n - 1].2 <= 1e-4 * tol.rel * sum.norm() && n < SHELLS) {
        return Ok(sum + geometric_tail(&shells));
    }
    let last = n.saturating_sub(16);
    let mid = (n / 2).saturating_sub(4);
    let (Some(all), Some(middle), Some(second)) = (slope(last, n), slope(mid, (mid + 8).min(n)), slope(n - 8, n)) else {
        return Ok(sum + geometric_tail(&shells));
    };
    let (p, p_first) = (-second, -middle);
    let cancel = shells[last..].iter().filter(|(c, w, m)| c.norm() < 0.1 * w * m).count();
    let oscillating = cancel * 2 > n - last;
    if p <= -0.999 || -all <= -0.999 {
        return Err(if oscillating { Trouble::Unsure { at: a, power: p, oscillating } } else { Trouble::Diverges { at: a, power: p.min(-all) } });
    }
    if oscillating || p < -0.956 || (p < -0.5 && (p - p_first).abs() > 0.01) {
        return Err(Trouble::Unsure { at: a, power: p, oscillating });
    }
    // 最後の 3 区間で |f| がほぼ一定（極が端のすぐ近く、端からの距離 δ より区間が細かくなった）なら、残り（端から最後の区間の内側まで）は
    // 直接積分する。8 区間の傾きの p は 1/t から一定への移り目にまたがって 0 からずれ、等比級数の残りが合わない
    // （端 2π の 10⁻¹² 倍までしか分けないので、経路から 10⁻⁹ の極で 10⁻³ ずれた）
    let local = (shells[n - 1].2 / shells[n - 3].2).log2() / 2.0;
    if local.abs() < 0.1 {
        let w = shells[n - 1].1;
        let (lo, hi) = if dir > 0.0 { (a, a + w) } else { (a - w, a) };
        let rest = finite_c(f, lo, hi, Tol { rel: tol.rel, panels: 200, ends: false }, budget);
        if c_finite(rest) {
            return Ok(sum + rest);
        }
    }
    let r = 2f64.powf(-(p + 1.0));
    Ok(sum + shells[n - 1].0 * (r / (1.0 - r)))
}

/// [`integrate_split`] の、値が複素数の版（文書 6 の Z2）。有限の区間 [a, b]（a > b なら符号を変える）を点 `cuts`（経路の近くの特異点に
/// 一番近い t）で分け、小区間の両端から [`toward_end_c`] で積分する（端・分けた点で発散しないかも確かめる）。
/// 端が有限でなければ NaN（∞ までの複素数の積分は、今までの道）
pub fn integrate_split_c(f: &mut dyn FnMut(&[f64], &mut [C]), a: f64, b: f64, cuts: &[f64], tol: Tol, budget: &Budget) -> Result<C, Trouble> {
    if !(a.is_finite() && b.is_finite()) {
        return Ok(C::new(f64::NAN, f64::NAN));
    }
    if a > b {
        return integrate_split_c(f, b, a, cuts, tol, budget).map(|v| -v);
    }
    if a == b {
        return Ok(C::new(0.0, 0.0));
    }
    let tiny = 1e-12 * (b - a).max(a.abs()).max(b.abs());
    let mut points = vec![a];
    let mut inner: Vec<f64> = cuts.iter().copied().filter(|c| c.is_finite() && *c > a + tiny && *c < b - tiny).collect();
    inner.sort_by(f64::total_cmp);
    inner.dedup_by(|x, y| (*x - *y).abs() <= tiny);
    if inner.len() > crate::breakpoints::MAX_POINTS {
        return Err(Trouble::TooManyPoints);
    }
    points.extend(inner);
    points.push(b);
    let mut total = C::new(0.0, 0.0);
    for w in points.windows(2) {
        let (x0, x1) = (w[0], w[1]);
        let h = 0.5 * (x1 - x0);
        total += toward_end_c(f, x0, 1.0, h, tol, budget)?;
        total += toward_end_c(f, x1, -1.0, h, tol, budget)?;
        if !c_finite(total) {
            return Ok(C::new(f64::NAN, f64::NAN));
        }
    }
    Ok(total)
}

/// 有限の区間 [a, b] の f の積分で、端の置き換え t = c + h sin(πs/2) を 2 回重ねる（端の近くで t − a が (1 − u)⁴ に比例する）。
/// 端で |t − a|^p（p > −1）の形に発散する・尖る中身は、1 回の置き換えでは (1 − s)^{2p+1} の形のなめらかでない中身が残り、
/// 区間の数の上限に届く（#360 の累次積分の内側の積分の値 $|y|^{1/3}$、内側の中身 $|x - y|^{-1/3}$）。2 回重ねると (1 − u)^{4p+3} になり、少ない点で収束する。
/// 端が ∞ のとき・置き換えないとき（`tol.ends` が偽）は [`integrate`] と同じ
pub fn integrate_ends2(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, b: f64, tol: Tol, budget: &Budget) -> f64 {
    if !(a.is_finite() && b.is_finite()) || !tol.ends {
        return integrate(f, a, b, tol, budget);
    }
    if a > b {
        return -integrate_ends2(f, b, a, tol, budget);
    }
    if a == b {
        return 0.0;
    }
    let (c, h) = (0.5 * (a + b), 0.5 * (b - a));
    let q = std::f64::consts::FRAC_PI_2;
    let mut ts = Vec::new();
    let mut g = |ss: &[f64], out: &mut [f64]| {
        ts.clear();
        ts.extend(ss.iter().map(|&s| c + h * (q * s).sin()));
        f(&ts, out);
        for (o, &s) in out.iter_mut().zip(ss) {
            *o *= h * q * (q * s).cos();
        }
    };
    integrate(&mut g, -1.0, 1.0, tol, budget)
}

/// 極限の標本では、長い区間の端や、原点へ近づく端の寄与を拾えるように分割する。
pub(crate) fn integrate_wide(f: &mut dyn FnMut(&[f64], &mut [f64]), a: f64, b: f64, tol: Tol, budget: &Budget) -> f64 {
    if a > b {
        return -integrate_wide(f, b, a, tol, budget);
    }
    if !a.is_finite() || !b.is_finite() {
        // 端が 0 の向こう側で遠いと（∫_{−∞}^x の x → ∞）、0 の近くの山が変換した区間の中の細い所になる
        if a < 0.0 && b > 1.0 && b.is_finite() {
            return integrate(f, a, 0.0, tol, budget) + integrate_wide(f, 0.0, b, tol, budget);
        }
        if a < -1.0 && b > 0.0 && a.is_finite() {
            return integrate_wide(f, a, 0.0, tol, budget) + integrate(f, 0.0, b, tol, budget);
        }
        return integrate(f, a, b, tol, budget);
    }
    if b - a > 32.0 && a < 0.0 && b > 0.0 {
        return integrate_wide(f, a, 0.0, tol, budget) + integrate_wide(f, 0.0, b, tol, budget);
    }
    let mut cuts = vec![a, b];
    if (a > 0.0 && a < b / 32.0) || (b < 0.0 && -b < -a / 32.0) {
        let (mut near, far) = if a > 0.0 { (a, b) } else { (b, a) };
        while near != far {
            near = if a > 0.0 { (2.0 * near).min(far) } else { (2.0 * near).max(far) };
            cuts.push(near);
        }
    }
    if b - a > 32.0 {
        let mut distance = 1.0;
        let half = 0.5 * (b - a);
        while distance < half && distance.is_finite() {
            cuts.extend([a + distance, b - distance]);
            distance *= 2.0;
        }
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|x, y| *x == *y);
    let mut sum = 0.0;
    for w in cuts.windows(2) {
        sum += integrate(f, w[0], w[1], tol, budget);
        if budget.exhausted() || !sum.is_finite() { return f64::NAN; }
    }
    sum
}

/// base から dir の向きの無限の区間: t = base + dir · L s / (1 − s)、dt = L ds / (1 − s)²（s ∈ [0, 1)。L = max(1, |base|)）
fn half_line(f: &mut dyn FnMut(&[f64], &mut [f64]), base: f64, dir: f64, tol: Tol, budget: &Budget) -> f64 {
    // 縮尺 L: 端が原点から遠い（∫_4097^∞）と、L = 1 では被積分関数が s = 1 のすぐ近くに鋭い山を作る
    let l = base.abs().max(1.0);
    let mut ts = [0.0; 15];
    let mut g = |ss: &[f64], out: &mut [f64]| {
        let n = ss.len();
        for (t, &s) in ts[..n].iter_mut().zip(ss) {
            *t = base + dir * l * s / (1.0 - s);
        }
        f(&ts[..n], out);
        for (o, &s) in out.iter_mut().zip(ss) {
            let j = l / ((1.0 - s) * (1.0 - s));
            // 無限遠で 0 になる関数は、変換の重みが大きくても 0（0 · ∞ を NaN にしない）
            *o = if *o == 0.0 { 0.0 } else { *o * j };
        }
    };
    // 端の置き換えも使う（∫_N^∞ x^(−3/2) dx のように遅く 0 になる関数は、写した後に s = 1 で 1/√ の形に発散する）
    integrate(&mut g, 0.0, 1.0, Tol { ends: true, ..tol }, budget)
}

/// base から dir の向きの無限の区間。写して積分し、収束しなければ（振動して遅く 0 になる関数。∫₀^∞ sin t / t dt）、
/// 零点の間ごとに積分して部分和を Wynn の ε で加速する（[`oscillatory`]）
fn infinite(f: &mut dyn FnMut(&[f64], &mut [f64]), base: f64, dir: f64, tol: Tol, budget: &Budget) -> f64 {
    // ゆっくり小さくなる中身: 下の写し方は遠くを丸めて切り捨てるので、発散するときも有限の数を返してしまう
    if let crate::quad_tail::Tail::Slow { p, steady } = crate::quad_tail::tail(f, base, dir, budget) {
        let v = crate::quad_tail::integrate(f, base, dir, p, steady, tol, budget);
        if v.is_none() {
            budget.rough.set(true);
        }
        return v.unwrap_or(f64::NAN);
    }
    let was = budget.rough.replace(false);
    let v = half_line(f, base, dir, tol, budget);
    let rough = budget.rough.get();
    if v.is_finite() && !rough {
        budget.rough.set(was);
        return v;
    }
    if let Some(w) = oscillatory(f, base, dir, tol, budget) {
        budget.rough.set(was);
        return w;
    }
    budget.rough.set(was || rough);
    v
}

/// 振動する関数の、base から dir の向きの無限の区間の積分。零点を順に探し（間隔は直前の零点の間隔の 1/8 の歩幅で。
/// 振動が速くなっていく sin(t²) にもついていく）、零点の間ごとの積分の部分和を Wynn の ε 算法で加速する。
/// 部分和の数を 2 通り（32・48）にして、加速した値が合えば返す。零点が見つからない（振動しない）・合わなければ None
fn oscillatory(f: &mut dyn FnMut(&[f64], &mut [f64]), base: f64, dir: f64, tol: Tol, budget: &Budget) -> Option<f64> {
    let mut at = |x: f64| -> Option<f64> {
        if !budget.take(1) {
            return None;
        }
        let mut o = [0.0];
        f(&[x], &mut o);
        o[0].is_finite().then_some(o[0])
    };
    const ZEROS: usize = 49;
    let mut zeros: Vec<f64> = Vec::with_capacity(ZEROS);
    // 符号の変わらない振動の、|f| が 0 に触れる極小（sin² t / t² の t = kπ。文書 8 の LM4・#258）
    let mut touches: Vec<f64> = Vec::with_capacity(ZEROS);
    let mut step = 0.1f64;
    // 端で値が数でない（sin t / t の t = 0 の 0/0）なら、少し内側から探し始める。端から最初の零点までは適応型で積分するので、値は変わらない
    let (mut x, mut fx) = match at(base) {
        Some(v) => (base, v),
        None => {
            let x = base + dir * 1e-9 * (1.0 + base.abs());
            (x, at(x)?)
        }
    };
    let limit = 1e4 * (1.0 + base.abs());
    // 1 つ前の点と、前の触れる点からの |f| のいちばん大きな値
    let mut before: Option<(f64, f64)> = None;
    let mut peak = fx.abs();
    while zeros.len() < ZEROS {
        if zeros.is_empty() && touches.len() >= ZEROS {
            break;
        }
        let nx = x + dir * step;
        if (nx - base).abs() > limit && zeros.len() < 4 && touches.len() < 4 {
            return None;
        }
        let fn_ = at(nx)?;
        peak = peak.max(fn_.abs());
        // |f| が x で極小（符号の変わる所がまだ無いとき）: 詰めて、0 に触れていれば区切りにする
        if let (true, Some((bx, bf))) = (zeros.is_empty(), before) {
            if fx.abs() <= bf.abs() && fx.abs() < fn_.abs() {
                let (m, fm) = smallest_abs(&mut at, bx, nx)?;
                if fm.abs() <= 1e-6 * peak && touches.last().is_none_or(|&t| (m - t).abs() > 1e-9 * (1.0 + m.abs())) {
                    if let Some(&last) = touches.last() {
                        step = ((m - last).abs() / 8.0).max(1e-9 * (1.0 + m.abs()));
                    }
                    touches.push(m);
                    peak = fn_.abs();
                }
            }
        }
        before = Some((x, fx));
        if fx != 0.0 && fn_ != 0.0 && fx.signum() != fn_.signum() {
            // 符号の変わる所を二分法で詰める
            let (mut lo, mut hi, flo) = (x, nx, fx);
            for _ in 0..60 {
                let m = 0.5 * (lo + hi);
                if m == lo || m == hi {
                    break;
                }
                let fm = at(m)?;
                if fm.signum() == flo.signum() { lo = m } else { hi = m }
            }
            let z = 0.5 * (lo + hi);
            if let Some(&last) = zeros.last() {
                step = ((z - last).abs() / 8.0).max(1e-9 * (1.0 + z.abs()));
            }
            zeros.push(z);
        }
        (x, fx) = (nx, fn_);
    }
    if zeros.is_empty() {
        return one_signed(f, base, dir, &touches, tol, budget);
    }
    // 部分和 S_k = ∫_base^{z_k} f
    let inner = Tol { panels: 200, ..tol };
    let mut sums = Vec::with_capacity(ZEROS);
    let mut acc = 0.0;
    let mut from = base;
    for &z in &zeros {
        let (a, b) = if dir > 0.0 { (from, z) } else { (z, from) };
        let piece = dir * finite(f, a, b, inner, budget);
        if !piece.is_finite() {
            return None;
        }
        acc += if dir > 0.0 { piece } else { -piece };
        sums.push(acc);
        from = z;
    }
    // 零点の間の積分 p_k が 0 に近づいていくか（計画 stage2b の 2.3）。加速は、収束しない振動（sin t の部分和 0, 2, 0, 2, …）にも
    // 平均の値を返してしまうので、元の積分が収束することを先に確かめる
    let pieces: Vec<f64> = sums.iter().scan(0.0, |prev, &s| {
        let p = s - *prev;
        *prev = s;
        Some(p.abs())
    }).collect();
    // 大きさが t の何乗で小さくなるか（p_k ∝ |t|^(−q)）で決める。始まりが遠い（Σ の残りの ∫_1024^∞ sin x / x² dx）と、
    // 零点 48 個の間では比が 1 に近いが、q は場所によらない。q ≤ 0.05: 小さくならない（sin t・t sin t）、
    // q < 0.3: 小さくなり方が遅すぎて確かめられない（sin t / t^0.1）
    let mean = |r: std::ops::Range<usize>| r.clone().map(|k| pieces[k]).sum::<f64>() / r.len() as f64;
    let at = |r: std::ops::Range<usize>| r.clone().map(|k| zeros[k].abs()).sum::<f64>() / r.len() as f64;
    let (early, late) = (mean(8..16), mean(ZEROS - 8..ZEROS));
    let (x_early, x_late) = (at(8..16), at(ZEROS - 8..ZEROS));
    if early > 0.0 && x_late > x_early {
        let q = (early / late.max(f64::MIN_POSITIVE)).ln() / (x_late / x_early).ln();
        if q <= 0.05 {
            // 「収束しない」と言い切れるのは、零点の間隔が縮まないか、間ごとの積分の大きさがそろっている（x sin x²）ときだけ。
            // 速さの違う振動の積（sin x · sin x²）は、間隔が縮んで 1 つずつの積分は 0 に近づくのに、遅い方の振幅の波に乗った
            // 並びを見て「小さくならない」としていた（正しい値は 0.4917 で、収束する）
            let gap = |k: usize| (zeros[k] - zeros[k - 1]).abs();
            let width = |r: std::ops::Range<usize>| r.clone().map(gap).sum::<f64>() / r.len() as f64;
            let (low, high) = pieces[ZEROS - 16..].iter().fold((f64::INFINITY, 0.0f64), |(l, h), &p| (l.min(p), h.max(p)));
            if width(ZEROS - 8..ZEROS) >= 0.9 * width(8..16) || high <= 1.5 * low {
                budget.nondecay.set(true);
            } else {
                budget.slowdecay.set(true);
            }
            return None;
        }
        if q < 0.3 {
            budget.slowdecay.set(true);
            return None;
        }
    }
    let (e1, e2) = (wynn(&sums[..33]), wynn(&sums));
    ((e1 - e2).abs() <= 1e-10 * e2.abs().max(1e-300) || (e1 - e2).abs() <= 1e-14).then_some(e2)
}

/// [a, b] の中の |f| の最小の点と値（黄金分割。|f| は a と b の間で 1 つの谷と見る）
fn smallest_abs(at: &mut impl FnMut(f64) -> Option<f64>, a: f64, b: f64) -> Option<(f64, f64)> {
    let g = 0.5 * (5f64.sqrt() - 1.0);
    let (mut a, mut b) = (a.min(b), a.max(b));
    let (mut c, mut d) = (b - g * (b - a), a + g * (b - a));
    let (mut fc, mut fd) = (at(c)?.abs(), at(d)?.abs());
    for _ in 0..48 {
        if fc < fd {
            (b, d, fd) = (d, c, fc);
            c = b - g * (b - a);
            fc = at(c)?.abs();
        } else {
            (a, c, fc) = (c, d, fd);
            d = a + g * (b - a);
            fd = at(d)?.abs();
        }
        if b - a <= 1e-15 * (1.0 + a.abs()) {
            break;
        }
    }
    Some(if fc < fd { (c, fc) } else { (d, fd) })
}

/// 符号の変わらない振動（|f| が 0 に触れる。$\int_0^\infty \frac{\sin^2 t}{t^2}dt$。文書 8 の LM4・#258）の、base から dir の向きの無限の区間の積分。
/// 触れる点 $z_m$ の間ごとの積分 $a_m$ の部分和 $S_m$ を、残りの形 $S - S_m = z_m a_m \sum_{i<k} c_i z_m^{-i}$（u 型の Levin 変換を、
/// 点の位置で書いた形）に最小二乗で合わせて $S$ を外挿する。次数 $k$ を変えた隣どうしの差のいちばん小さい所を採り、目標の誤差に届かなければ None。
/// 区間の積分の小さくなり方が $\lvert z\rvert^{-1.3}$ より遅ければ（$\frac{\sin^2 t}{t}$ は発散する）None
fn one_signed(f: &mut dyn FnMut(&[f64], &mut [f64]), base: f64, dir: f64, touches: &[f64], tol: Tol, budget: &Budget) -> Option<f64> {
    let n = touches.len();
    if n < 24 {
        return None;
    }
    let inner = Tol { panels: 200, rel: tol.rel.min(1e-12), ..tol };
    let mut sums = Vec::with_capacity(n);
    let mut pieces = Vec::with_capacity(n);
    let mut acc = 0.0;
    let mut from = base;
    for &z in touches {
        let (a, b) = if dir > 0.0 { (from, z) } else { (z, from) };
        let piece = finite(f, a, b, inner, budget);
        if !piece.is_finite() || budget.exhausted() {
            return None;
        }
        acc += piece;
        sums.push(acc);
        pieces.push(piece);
        from = z;
    }
    let pos: Vec<f64> = touches.iter().map(|z| z.abs()).collect();
    // 小さくなり方（区間の積分 ∝ |z|^(−q)）
    let mean = |r: std::ops::Range<usize>, v: &[f64]| r.clone().map(|k| v[k].abs()).sum::<f64>() / r.len() as f64;
    let (early, late) = (mean(8..16, &pieces), mean(n - 8..n, &pieces));
    let (x_early, x_late) = (mean(8..16, &pos), mean(n - 8..n, &pos));
    if !(early > 0.0 && late > 0.0 && x_late > x_early) {
        return None;
    }
    let q = (early / late).ln() / (x_late / x_early).ln();
    if q.is_nan() || q < 1.3 {
        return None;
    }
    let zr = pos[n - 1];
    let fit = |k: usize, n0: usize| -> Option<f64> {
        let rows: Vec<Vec<f64>> = (n0..n)
            .map(|m| {
                let w = pos[m] * pieces[m];
                let mut row = vec![1.0];
                row.extend((0..k).map(|i| w * (zr / pos[m]).powi(i as i32)));
                row
            })
            .collect();
        least_squares_first(rows, sums[n0..].to_vec())
    };
    let mut best: Option<(f64, f64)> = None;
    for n0 in [4, 8] {
        let mut prev: Option<f64> = None;
        for k in 2..12 {
            let Some(v) = fit(k, n0) else { break };
            if let Some(p) = prev {
                let d = (v - p).abs();
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, v));
                }
            }
            prev = Some(v);
        }
    }
    let (d, v) = best?;
    (v.is_finite() && d <= tol.rel * v.abs().max(f64::MIN_POSITIVE)).then_some(v)
}

/// 最小二乗 $\min\lVert A c - b\rVert$ の解の最初の成分（ハウスホルダーの QR。列の数 ≤ 行の数）
pub(crate) fn least_squares_first(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<f64> {
    let (rows, cols) = (a.len(), a.first()?.len());
    if rows < cols {
        return None;
    }
    // 列の大きさをそろえる（解の成分は戻すときに割る）
    let scale: Vec<f64> = (0..cols).map(|j| a.iter().map(|r| r[j].abs()).fold(0.0, f64::max)).collect();
    if scale.iter().any(|s| *s == 0.0 || !s.is_finite()) {
        return None;
    }
    for r in a.iter_mut() {
        for (x, s) in r.iter_mut().zip(&scale) {
            *x /= s;
        }
    }
    for j in 0..cols {
        let norm = (j..rows).map(|i| a[i][j] * a[i][j]).sum::<f64>().sqrt();
        if norm == 0.0 {
            return None;
        }
        let alpha = if a[j][j] > 0.0 { -norm } else { norm };
        let mut v: Vec<f64> = (j..rows).map(|i| a[i][j]).collect();
        v[0] -= alpha;
        let vv = v.iter().map(|x| x * x).sum::<f64>();
        if vv == 0.0 {
            continue;
        }
        for c in j..cols {
            let s = (j..rows).map(|i| v[i - j] * a[i][c]).sum::<f64>() * 2.0 / vv;
            for i in j..rows {
                a[i][c] -= s * v[i - j];
            }
        }
        let s = (j..rows).map(|i| v[i - j] * b[i]).sum::<f64>() * 2.0 / vv;
        for i in j..rows {
            b[i] -= s * v[i - j];
        }
    }
    // 後退代入
    let mut x = vec![0.0; cols];
    for j in (0..cols).rev() {
        let s = b[j] - (j + 1..cols).map(|c| a[j][c] * x[c]).sum::<f64>();
        if a[j][j] == 0.0 {
            return None;
        }
        x[j] = s / a[j][j];
    }
    Some(x[0] / scale[0])
}

/// Wynn の ε 算法（数列の極限を加速する）。ε_{k+1}^{(j)} = ε_{k−1}^{(j+1)} + 1 / (ε_k^{(j+1)} − ε_k^{(j)}) の偶数の列の最後の値
fn wynn(s: &[f64]) -> f64 {
    let mut prev = vec![0.0; s.len() + 1];
    let mut cur = s.to_vec();
    let mut best = *s.last().unwrap_or(&f64::NAN);
    let mut k = 0;
    while cur.len() >= 2 {
        let mut next = Vec::with_capacity(cur.len() - 1);
        for j in 0..cur.len() - 1 {
            let d = cur[j + 1] - cur[j];
            if d == 0.0 {
                return if k % 2 == 0 { cur[j + 1] } else { best };
            }
            next.push(prev[j + 1] + 1.0 / d);
        }
        k += 1;
        if k % 2 == 0 {
            best = *next.last().unwrap_or(&best);
        }
        prev = cur;
        cur = next;
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn int1(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
        let budget = Budget::new(10_000_000);
        let mut g = |xs: &[f64], out: &mut [f64]| {
            for (o, &x) in out.iter_mut().zip(xs) {
                *o = f(x);
            }
        };
        integrate(&mut g, a, b, Tol { rel: 1e-12, panels: 2000, ends: false }, &budget)
    }

    #[test]
    fn smooth_singular_and_infinite() {
        use std::f64::consts::PI;
        let close = |got: f64, want: f64, tol: f64| assert!((got - want).abs() <= tol * want.abs().max(1.0), "{got} vs {want}");
        close(int1(|x| x * x, 0.0, 1.0), 1.0 / 3.0, 1e-15);
        close(int1(|x| x.sqrt(), 0.0, 1.0), 2.0 / 3.0, 1e-12);
        close(int1(|x| 1.0 / x.sqrt(), 0.0, 1.0), 2.0, 1e-10);
        close(int1(|x| x.ln(), 0.0, 1.0), -1.0, 1e-11);
        close(int1(|x| x.sin(), 0.0, 100.0), 1.0 - 100f64.cos(), 1e-12);
        close(int1(|x| (x - 0.3).abs(), 0.0, 1.0), 0.29, 1e-13);
        close(int1(|x| x.min(1.0 - x * x), 0.0, 1.0), 0.5 * 0.618_033_988_749_895f64.powi(2) + (1.0 - 1.0 / 3.0) - (0.618_033_988_749_895 - 0.618_033_988_749_895f64.powi(3) / 3.0), 1e-12);
        close(int1(|x| (-x * x).exp(), f64::NEG_INFINITY, f64::INFINITY), PI.sqrt(), 1e-12);
        close(int1(|x| 1.0 / (1.0 + x * x), 0.0, f64::INFINITY), PI / 2.0, 1e-12);
        close(int1(|x| x.powf(-1.5), 1.0, f64::INFINITY), 2.0, 1e-11);
        close(int1(|x| if x == 0.0 { 1.0 } else { x.sin() / x }, 0.0, f64::INFINITY), PI / 2.0, 1e-9);
        close(int1(|x| (x * x).sin(), 0.0, f64::INFINITY), (PI / 8.0).sqrt(), 1e-9);
        close(int1(|x| x, 1.0, 0.0), -0.5, 1e-15);
    }

    /// 符号の変わらない振動（|f| が 0 に触れる）の ∞ までの積分（文書 8 の LM4・#258）。発散するもの・遅すぎるものは目標に届かない（rough）
    #[test]
    fn one_signed_oscillation() {
        use std::f64::consts::PI;
        let run = |f: fn(f64) -> f64, a: f64, b: f64| {
            let budget = Budget::new(6_000_000);
            let mut g = |xs: &[f64], out: &mut [f64]| {
                for (o, &x) in out.iter_mut().zip(xs) {
                    *o = f(x);
                }
            };
            let v = integrate_split(&mut g, a, b, &[], false, Tol { rel: 1e-10, panels: 20_000, ends: false }, &budget).unwrap();
            (v, budget.rough.get())
        };
        let near = |(v, rough): (f64, bool), want: f64| assert!(!rough && (v - want).abs() <= 1e-9 * want.abs(), "{v} ≠ {want}（rough {rough}）");
        near(run(|x| if x == 0.0 { 1.0 } else { (x.sin() / x).powi(2) }, 0.0, f64::INFINITY), PI / 2.0);
        // ∫_1^∞ cos⁴x/(1 + x²)（mpmath で cos に開いて求めた値）、負の向き ∫_{−∞}^{−1}
        near(run(|x| x.cos().powi(4) / (1.0 + x * x), 1.0, f64::INFINITY), 0.195_178_035_699_066_2);
        near(run(|x| x.cos().powi(4) / (1.0 + x * x), f64::NEG_INFINITY, -1.0), 0.195_178_035_699_066_2);
        // ∫_1^∞ sin²x / x³ = 1/4 − ½∫_1^∞ cos 2x / x³
        near(run(|x| x.sin().powi(2) / (x * x * x), 1.0, f64::INFINITY), 0.385_704_593_774_761_46);
        // 発散する（sin²x / x）・遅すぎる（sin²x / x^1.1）ものは値を出さない
        for f in [(|x: f64| x.sin().powi(2) / x) as fn(f64) -> f64, |x: f64| x.sin().powi(2) / x.powf(1.1)] {
            let (v, rough) = run(f, 1.0, f64::INFINITY);
            assert!(rough || !v.is_finite(), "{v}");
        }
    }
}
