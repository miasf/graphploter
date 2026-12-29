//! 0・1 の表の 4 つの展開（1 つの変数で割る・⊕ の多項式・実数の多項式・±1 の波）を、同じ番号の係数の表にそろえる。
//!
//! 係数の計算は [`crate::cube::anf`]・[`crate::walsh`] のもの。ここにあるのは、並べ方・項 1 つずつの足し方・決めていない行の扱いだけ。
//!
//! - 番号は `cube.rs` と同じ（先頭の変数が最上位のビット）。頂点 x の番号と、変数の組 S の番号を同じ順に使う
//! - **決めていない値は `None`**（0 と見ない）。その値が要る係数も `None`。⊕ と実数の多項式の係数 S は、S の中の頂点だけで決まる
//! - 項は有限個（割る展開は 2 個、ほかは 2ⁿ 個）で、全部足すとちょうど元に戻る

use crate::cube::{anf, bit};
use crate::walsh::{coefficients as wave, multilinear, odd};

/// 展開のしかた
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Form {
    /// 変数 k で 2 つに割る $(\neg x_k\land F_0)\lor(x_k\land F_1)$。係数の表は F の値そのもの
    Split(usize),
    /// 排他的論理和の多項式 $\bigoplus_S a_S\prod_{i\in S}x_i$
    Xor,
    /// 0・1 の頂点で一致する実数の多項式 $\sum_S c_S\prod_{i\in S}x_i$
    Real,
    /// 波 $(-1)^{S\cdot x}$ の和。`signs` なら $(-1)^F$、そうでなければ値 0・1 の F を展開する
    Wave { signs: bool },
}

/// 表の変数の数
fn size(values: &[Option<bool>]) -> usize {
    values.len().trailing_zeros() as usize
}

impl Form {
    /// 項の数
    pub fn terms(self, n: usize) -> usize {
        if matches!(self, Form::Split(_)) { 2 } else { 1 << n }
    }

    /// 係数の表の番号 `s` が入る項
    pub fn term_of(self, n: usize, s: usize) -> usize {
        match self {
            Form::Split(k) => usize::from(s & bit(n, k) != 0),
            _ => s,
        }
    }

    /// 足し算が ⊕（0・1 の値）か、実数の和か
    pub fn is_bits(self) -> bool {
        matches!(self, Form::Split(_) | Form::Xor)
    }

    /// この展開が表す関数の値（波で符号を見るなら ±1、ほかは 0・1）
    pub fn target(self, value: Option<bool>) -> Option<f64> {
        value.map(|v| if self == (Form::Wave { signs: true }) { if v { -1.0 } else { 1.0 } } else { f64::from(u8::from(v)) })
    }

    /// 係数の表（番号 S の順の 2ⁿ 個）
    pub fn coefficients(self, values: &[Option<bool>]) -> Vec<Option<f64>> {
        let filled: Vec<bool> = values.iter().map(|v| *v == Some(true)).collect();
        match self {
            Form::Split(_) => values.iter().map(|v| self.target(*v)).collect(),
            Form::Xor => below(values, anf(&filled).into_iter().map(|a| f64::from(u8::from(a))).collect()),
            Form::Real => below(values, multilinear(&filled)),
            // どの係数も、全部の頂点の値を使う
            Form::Wave { .. } if values.contains(&None) => vec![None; values.len()],
            Form::Wave { signs } => wave(&filled).into_iter().enumerate().map(|(s, c)| Some(if signs { c } else { (f64::from(u8::from(s == 0)) - c) / 2.0 })).collect(),
        }
    }

    /// 項 `t` の、頂点 `x` での値。`c` は [`Form::coefficients`] の表
    pub fn term(self, n: usize, c: &[Option<f64>], t: usize, x: usize) -> Option<f64> {
        match self {
            Form::Split(_) => if self.term_of(n, x) == t { c[x] } else { Some(0.0) },
            Form::Xor | Form::Real => if t & !x == 0 { c[t] } else { Some(0.0) },
            Form::Wave { .. } => c[t].map(|v| if odd(t, x) { -v } else { v }),
        }
    }

    /// 選んだ項だけを足した値（⊕ の多項式は ⊕ で、割る展開は ∨ で、ほかは和で）
    pub fn sum(self, n: usize, c: &[Option<f64>], keep: &dyn Fn(usize) -> bool, x: usize) -> Option<f64> {
        let total = (0..self.terms(n)).filter(|t| keep(*t)).try_fold(0.0, |a, t| Some(a + self.term(n, c, t, x)?))?;
        Some(if self == Form::Xor { total % 2.0 } else { total })
    }

    /// 元 − 足した分（0・1 の足し算の展開では ⊕）
    pub fn rest(self, whole: Option<f64>, part: Option<f64>) -> Option<f64> {
        let d = whole? - part?;
        Some(if self.is_bits() { d.abs() } else { d })
    }
}

/// S の中に決めていない頂点があれば、係数 S も決まらない
fn below(values: &[Option<bool>], c: Vec<f64>) -> Vec<Option<f64>> {
    let mut open: Vec<bool> = values.iter().map(Option::is_none).collect();
    let mut half = 1;
    while half < open.len() {
        for i in (0..open.len()).filter(|i| i & half != 0) {
            open[i] |= open[i ^ half];
        }
        half *= 2;
    }
    c.into_iter().zip(open).map(|(c, o)| (!o).then_some(c)).collect()
}

/// 変数 k を `one` に止めた関数（変数の数は同じまま。k にはよらない）
pub fn fixed(values: &[Option<bool>], k: usize, one: bool) -> Vec<Option<bool>> {
    let b = bit(size(values), k);
    (0..values.len()).map(|x| values[if one { x | b } else { x & !b }]).collect()
}

/// 変数 k を 0 から 1 にしたときの変わり方 $F_1-F_0$（1: 0 → 1、−1: 1 → 0、0: 変わらない）。ブール微分は、この絶対値
pub fn slope(values: &[Option<bool>], k: usize) -> Vec<Option<f64>> {
    let (low, high) = (fixed(values, k, false), fixed(values, k, true));
    low.iter().zip(high).map(|(a, b)| Some(f64::from(u8::from(b?)) - f64::from(u8::from((*a)?)))).collect()
}

/// 各変数を 1/2 にした所での、実数の多項式の偏微分 $\partial p/\partial x_k$ と、ブール微分 $F_0\oplus F_1$ の実数の多項式の値。
/// 前は符号つきの平均、後は大きさの平均なので、上がる所と下がる所の両方があると違う
pub fn middle(values: &[Option<bool>], k: usize) -> Option<(f64, f64)> {
    let d = slope(values, k).into_iter().collect::<Option<Vec<f64>>>()?;
    let n = d.len() as f64;
    Some((d.iter().sum::<f64>() / n, d.iter().map(|v| v.abs()).sum::<f64>() / n))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(bits: &str) -> Vec<Option<bool>> {
        bits.chars().map(|c| match c {
            '0' => Some(false),
            '1' => Some(true),
            _ => None,
        }).collect()
    }

    const X: Option<f64> = None;
    fn known(v: &[f64]) -> Vec<Option<f64>> {
        v.iter().map(|v| Some(*v)).collect()
    }

    const PM: Form = Form::Wave { signs: true };
    const ZERO_ONE: Form = Form::Wave { signs: false };

    /// x∨y: x⊕y⊕xy、x+y−xy、(−1)^F = (−1 + …)/2、F = 3/4 − (…)/4。並びは 1, y, x, xy
    #[test]
    fn four_forms_of_or() {
        let f = table("0111");
        assert_eq!(Form::Split(0).coefficients(&f), known(&[0.0, 1.0, 1.0, 1.0]));
        assert_eq!(Form::Xor.coefficients(&f), known(&[0.0, 1.0, 1.0, 1.0]));
        assert_eq!(Form::Real.coefficients(&f), known(&[0.0, 1.0, 1.0, -1.0]));
        assert_eq!(PM.coefficients(&f), known(&[-0.5, 0.5, 0.5, 0.5]));
        assert_eq!(ZERO_ONE.coefficients(&f), known(&[0.75, -0.25, -0.25, -0.25]));
    }

    /// 4 変数までの全部の表で、どの展開も全部の項を足すと元に戻る。途中までの和と残りを合わせても元に戻る
    #[test]
    fn every_table_comes_back() {
        for n in 0..=4usize {
            for code in 0..1u32 << (1 << n) {
                let f: Vec<Option<bool>> = (0..1 << n).map(|k| Some(code >> k & 1 == 1)).collect();
                let forms = (0..n).map(Form::Split).chain([Form::Xor, Form::Real, PM, ZERO_ONE]);
                for form in forms {
                    let c = form.coefficients(&f);
                    // 途中の区切りは、表ごとに 1 つ（全部の表では、どの区切りも通る）
                    let cut = code as usize % form.terms(n);
                    for x in 0..1 << n {
                        let whole = form.target(f[x]);
                        assert_eq!(form.sum(n, &c, &|_| true, x), whole, "n = {n} 表 {code:b} {form:?}");
                        let (a, b) = (form.sum(n, &c, &|t| t <= cut, x), form.sum(n, &c, &|t| t > cut, x));
                        assert_eq!(form.rest(whole, a), b, "n = {n} 表 {code:b} {form:?} {cut}");
                    }
                }
            }
        }
    }

    /// $F_0\oplus x(F_0\oplus F_1)$ と $F_1\oplus\bar x(F_0\oplus F_1)$ は F。$\bar x$ を x に替えると、微分が 0 でない限り違う
    #[test]
    fn forms_around_the_derivative() {
        for code in 0..256u32 {
            let f: Vec<Option<bool>> = (0..8).map(|k| Some(code >> k & 1 == 1)).collect();
            for k in 0..3 {
                let (low, high, d) = (fixed(&f, k, false), fixed(&f, k, true), slope(&f, k));
                let mut same = true;
                for x in 0..8 {
                    let (on, change) = (x & bit(3, k) != 0, d[x] != Some(0.0));
                    assert_eq!(f[x], low[x].map(|v| v ^ (on & change)));
                    assert_eq!(f[x], high[x].map(|v| v ^ (!on & change)));
                    same &= f[x] == high[x].map(|v| v ^ (on & change));
                }
                assert_eq!(same, d.iter().all(|v| *v == Some(0.0)));
            }
        }
    }

    /// 頂点では |∂p/∂x| = F₀⊕F₁（3 変数の全部）。∂p/∂x は x を含む項から計算する
    #[test]
    fn slopes_at_the_corners() {
        for code in 0..256u32 {
            let f: Vec<Option<bool>> = (0..8).map(|k| Some(code >> k & 1 == 1)).collect();
            let c = Form::Real.coefficients(&f);
            for k in 0..3 {
                let b = bit(3, k);
                for x in 0..8 {
                    let by_terms: f64 = (0..8).filter(|s| s & b != 0 && (s ^ b) & !x == 0).map(|s| c[s].unwrap()).sum();
                    assert_eq!(slope(&f, k)[x], Some(by_terms));
                    assert_eq!(by_terms.abs() == 1.0, f[x] != f[x ^ b]);
                }
            }
        }
    }

    /// 中の点では違う: x⊕y の真ん中は 0 と 1、x∨y は変わり方が 1 通りなのでどちらも 1/2
    #[test]
    fn slopes_in_the_middle() {
        assert_eq!(middle(&table("0110"), 0), Some((0.0, 1.0)));
        assert_eq!(middle(&table("0111"), 0), Some((0.5, 0.5)));
        // x⇒y は x で下がるだけ
        assert_eq!(middle(&table("1101"), 0), Some((-0.5, 0.5)));
        assert_eq!(middle(&table("1x01"), 0), None);
    }

    /// 決めていない行は 0 と違う。要る係数だけが決まらない
    #[test]
    fn open_rows_stay_open() {
        // 11 だけ決めていない: 1・y・x の係数は決まり、xy だけ決まらない
        let f = table("011x");
        assert_eq!(Form::Xor.coefficients(&f), [Some(0.0), Some(1.0), Some(1.0), X]);
        assert_eq!(Form::Real.coefficients(&f), [Some(0.0), Some(1.0), Some(1.0), X]);
        assert_eq!(Form::Split(0).coefficients(&f), [Some(0.0), Some(1.0), Some(1.0), X]);
        assert_eq!(PM.coefficients(&f), [X; 4]);
        // 01 が決まらないと、y と xy が決まらない（x は決まる）
        assert_eq!(Form::Xor.coefficients(&table("0x11")), [Some(0.0), X, Some(1.0), X]);
        // 足した値は、決まる頂点では決まる
        let c = Form::Xor.coefficients(&f);
        assert_eq!((0..4).map(|x| Form::Xor.sum(2, &c, &|_| true, x)).collect::<Vec<_>>(), [Some(0.0), Some(1.0), Some(1.0), X]);
        // 割る展開: x = 1 の側が決まらなくても、¬x∧F₀ は x = 1 で 0
        let s = Form::Split(0);
        assert_eq!(s.term(2, &s.coefficients(&f), 0, 0b11), Some(0.0));
        assert_eq!(s.term(2, &s.coefficients(&f), 1, 0b11), X);
        // 0 と見た表とは違う
        assert_ne!(Form::Xor.coefficients(&f), Form::Xor.coefficients(&table("0110")));
        // 決めていない行を含まない側へ止めると、決まる
        assert_eq!(fixed(&f, 0, false), table("0101"));
        assert_eq!(slope(&f, 0), [Some(1.0), X, Some(1.0), X]);
    }

    /// 止めた変数を含む組の係数は、どの展開でも 0
    #[test]
    fn fixed_variables_leave_the_terms() {
        for code in 0..256u32 {
            let f: Vec<Option<bool>> = (0..8).map(|k| Some(code >> k & 1 == 1)).collect();
            for k in 0..3 {
                for one in [false, true] {
                    let g = fixed(&f, k, one);
                    for form in [Form::Xor, Form::Real, PM, ZERO_ONE] {
                        let c = form.coefficients(&g);
                        assert!((0..8).filter(|s| s & bit(3, k) != 0).all(|s| c[s] == Some(0.0)), "{code:b} {form:?}");
                    }
                    // ⊕ の多項式: x = c を入れた a_S ⊕ c·a_{S∪x}
                    let (a, b) = (Form::Xor.coefficients(&f), Form::Xor.coefficients(&g));
                    for s in (0..8).filter(|s| s & bit(3, k) == 0) {
                        let more = if one { a[s | bit(3, k)].unwrap() } else { 0.0 };
                        assert_eq!(b[s], Some((a[s].unwrap() + more) % 2.0));
                    }
                }
            }
        }
    }
}
