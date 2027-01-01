//! 斉次多項式を、1 次式の累乗の和 $f=\sum_rc_r\ell_r^d$ で書く（対称なテンソル $\sum_rc_r\,a_r^{\otimes d}$ と同じもの）。
//!
//! - 2 変数: $(x+ky)^d$ と $y^d$ から $d+1$ 個を選べば、どの式も書ける（ファンデルモンドの行列が正則）。選び方を変えて、項の少ないものを出す
//! - 3 変数から: 積の分極 $d!\,x_1\cdots x_d=2^{1-d}\sum_{\varepsilon}\varepsilon_2\cdots\varepsilon_d(x_1+\varepsilon_2x_2+\dots+\varepsilon_dx_d)^d$ を、単項式ごとに
//! - 2 変数の 3 次は、要る個数の最小が分かる: $f=\alpha\ell_1^3+\beta\ell_2^3$（$\ell_1,\ell_2$ は 1 次独立）なら、ヘッセの式 $H=f_{xx}f_{yy}-f_{xy}^2$ は
//!   $\ell_1\ell_2$ の定数倍。だから $\ell_1,\ell_2$ は $H$ の因数で、$H$ が実数の違う 2 つの 1 次式に分かれるときだけ、実数の 2 個で書ける。
//! - 2 次は、係数の対称行列の階数が最小（階数 1 の行列 $r$ 個の和の階数は $r$ 以下）。[`squares`] が、ちょうどその個数の和を作る
//!
//!   ほかでは、個数が最小だとは言わない

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::{joined, tidy, Answer};
use crate::eval::Params;
use crate::exact::ball;
use crate::exact::matrix::{rref, EMat};
use crate::exact::num::as_int;
use crate::exact::term::{add, mul, neg, pow, sub, Term};
use crate::exact::vanish;

/// 1 次式の係数（変数の順）
type Form = Vec<Term>;
/// 累乗の和
type Sum = Vec<(Term, Form)>;

/// 変数ごとの指数 → 係数
fn monomials(f: &Term, vars: &[String]) -> Option<BTreeMap<Vec<u32>, Term>> {
    let mut out: BTreeMap<Vec<u32>, Vec<Term>> = BTreeMap::new();
    let list = if let Term::Add(v) = f { v.clone() } else { vec![f.clone()] };
    for t in list {
        let mut at = vec![0; vars.len()];
        let mut c = Vec::new();
        for x in if let Term::Mul(v) = &t { v.clone() } else { vec![t.clone()] } {
            let (b, e) = match &x {
                Term::Pow(b, e) => ((**b).clone(), e.as_rat().and_then(as_int).and_then(|n| u32::try_from(&n).ok())),
                _ => (x.clone(), Some(1)),
            };
            match (&b, e) {
                (Term::Sym(v), Some(e)) if vars.contains(v) => at[vars.iter().position(|w| w == v)?] += e,
                _ => {
                    let mut inside = Vec::new();
                    crate::exact::solve::collect_syms(&x, &mut inside);
                    if inside.iter().any(|v| vars.contains(v)) {
                        return None;
                    }
                    c.push(x);
                }
            }
        }
        out.entry(at).or_default().push(mul(c));
    }
    let out: BTreeMap<Vec<u32>, Term> = out.into_iter().map(|(k, v)| (k, tidy(add(v)))).filter(|x| !x.1.is_zero()).collect_tree();
    Some(out)
}

fn linear(l: &Form, vars: &[String]) -> Term {
    add(l.iter().zip(vars).map(|(c, v)| mul(vec![c.clone(), Term::Sym(v.clone())])).collect())
}

/// 1 次方程式（行ごとに、係数と右辺）の解。1 つに決まらなければ None
fn solved(rows: Vec<Vec<Term>>) -> Option<Vec<Term>> {
    let cols = rows.first()?.len();
    let (r, pivots) = rref(&EMat { rows: rows.len(), cols, a: rows.into_iter().flatten().collect() });
    (pivots == (0..cols - 1).collect::<Vec<_>>()).then(|| (0..cols - 1).map(|k| tidy(r.at(k, cols - 1).clone())).collect())
}

fn choose(n: u32, k: u32) -> i64 {
    (1..=i64::from(k)).fold(1, |s, j| s * (i64::from(n) - j + 1) / j)
}

/// 2 変数の式の係数 $f_m$（$x^{d-m}y^m$）
fn binary(f: &BTreeMap<Vec<u32>, Term>, d: u32) -> Vec<Term> {
    (0..=d).map(|m| f.get(&vec![d - m, m]).cloned().unwrap_or_else(Term::zero)).collect()
}

/// 選んだ 1 次式 `forms` の累乗の和にする
fn fitted(f: &[Term], d: u32, forms: &[Form]) -> Option<Sum> {
    let rows = (0..=d)
        .map(|m| {
            let power = |t: &Term, e: u32| if e == 0 { Term::one() } else { pow(t.clone(), Term::int(i64::from(e))) };
            let mut row: Vec<Term> = forms.iter().map(|l| tidy(mul(vec![Term::int(choose(d, m)), power(&l[0], d - m), power(&l[1], m)]))).collect();
            row.push(f[m as usize].clone());
            row
        })
        .collect();
    let c = solved(rows)?;
    Some(c.into_iter().zip(forms.iter().cloned()).filter(|x| !x.0.is_zero()).collect())
}

/// $(x+ky)^d$ と $y^d$ の中から選ぶ
fn nodes(f: &[Term], d: u32) -> Option<Sum> {
    let int = |a: i64, b: i64| vec![Term::int(a), Term::int(b)];
    // 1 次式の並び。前のものほど簡単
    let mut list = vec![int(1, 0), int(0, 1), int(1, 1), int(1, -1)];
    for k in 2..=(d as i64).max(3) {
        list.extend([int(1, k), int(1, -k), int(k, 1), int(k, -1)]);
    }
    let need = d as usize + 1;
    let mut best: Option<Sum> = None;
    let mut try_one = |at: &[usize]| {
        if let Some(s) = fitted(f, d, &at.iter().map(|k| list[*k].clone()).collect::<Vec<_>>()) {
            if best.as_ref().is_none_or(|b| s.len() < b.len()) {
                best = Some(s);
            }
        }
    };
    // 次数が低いうちは、簡単な 8 個からの選び方を全部。高ければ、前から順に 1 組
    let mut at: Vec<usize> = (0..need).collect();
    if d > 4 {
        try_one(&at);
        return best;
    }
    let most = 8.min(list.len());
    loop {
        try_one(&at);
        let Some(k) = (0..need).rev().find(|&k| at[k] < most - need + k) else { return best };
        at[k] += 1;
        (k + 1..need).for_each(|j| at[j] = at[j - 1] + 1);
    }
}

/// 単項式ごとの分極
fn polarized(f: &BTreeMap<Vec<u32>, Term>, d: u32) -> Result<Sum, String> {
    let mut out: Vec<(Vec<i64>, Vec<Term>)> = Vec::new();
    let factorial: i64 = (1..=i64::from(d)).product();
    let job = crate::timing::job();
    for (at, c) in f {
        let letters: Vec<usize> = at.iter().enumerate().flat_map(|(v, e)| std::iter::repeat_n(v, *e as usize)).collect();
        for signs in 0..1u64 << (d - 1) {
            if job.out_of_time() {
                return Err("時間の中で和を作り終わりませんでした".into());
            }
            let mut l = vec![0i64; at.len()];
            let mut odd = false;
            for (k, v) in letters.iter().enumerate() {
                let minus = k > 0 && (signs >> (k - 1)) & 1 == 1;
                l[*v] += if minus { -1 } else { 1 };
                odd ^= minus;
            }
            let Some(lead) = l.iter().find(|x| **x != 0).copied() else { continue };
            // 符号と公約数をくくり出す
            let g = l.iter().fold(0i64, |g, x| gcd(g, x.abs())) * lead.signum();
            let l: Vec<i64> = l.iter().map(|x| x / g).collect();
            let w = mul(vec![c.clone(), Term::int(if odd { -1 } else { 1 }), pow(Term::int(g), Term::int(i64::from(d))), Term::rat(1, factorial as u64), pow(Term::int(2), Term::int(1 - i64::from(d)))]);
            match out.iter_mut().find(|x| x.0 == l) {
                Some(x) => x.1.push(w),
                None => out.push((l, vec![w])),
            }
        }
    }
    Ok(out.into_iter().map(|(l, w)| (tidy(add(w)), l.into_iter().map(Term::int).collect::<Form>())).filter(|x| !x.0.is_zero()).collect())
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// 2 次形式の係数の対称行列
fn quadratic(f: &BTreeMap<Vec<u32>, Term>, n: usize) -> EMat {
    let mut m = EMat { rows: n, cols: n, a: vec![Term::zero(); n * n] };
    for (at, c) in f {
        let v: Vec<usize> = at.iter().enumerate().flat_map(|(v, e)| std::iter::repeat_n(v, *e as usize)).collect();
        let (i, j) = (v[0], v[1]);
        if i == j {
            m.a[i * n + i] = c.clone();
        } else {
            let half = mul(vec![Term::rat(1, 2), c.clone()]);
            m.a[i * n + j] = half.clone();
            m.a[j * n + i] = half;
        }
    }
    m
}

/// 2 次形式（係数は数）を、係数の行列の階数だけの 2 乗の和に: $c=v^\top Qv\ne0$ となる $v$（$e_i$ か $e_i+e_j$）で、
/// $Q-\frac1c(Qv)(Qv)^\top$ の階数は 1 つ下がる
fn squares(m: &EMat) -> Sum {
    let n = m.rows;
    let mut q: Vec<Term> = m.a.iter().cloned().map(tidy).collect();
    let mut out = Sum::new();
    while out.len() < n {
        let one = (0..n).find(|&i| !q[i * n + i].is_zero()).map(|i| vec![i]);
        let Some(v) = one.or_else(|| (0..n * n).find(|&p| !q[p].is_zero()).map(|p| vec![p / n, p % n])) else { break };
        let row: Form = (0..n).map(|k| tidy(add(v.iter().map(|i| q[i * n + k].clone()).collect()))).collect();
        let c = tidy(add(v.iter().map(|i| row[*i].clone()).collect()));
        for p in 0..n * n {
            q[p] = tidy(sub(q[p].clone(), crate::exact::term::div(mul(vec![row[p / n].clone(), row[p % n].clone()]), c.clone())));
        }
        // 1 次式の初めの係数を 1 に
        let lead = row.iter().find(|t| !t.is_zero()).cloned().unwrap_or_else(Term::one);
        let form = row.iter().map(|t| tidy(crate::exact::term::div(t.clone(), lead.clone()))).collect();
        out.push((tidy(crate::exact::term::div(pow(lead, Term::int(2)), c)), form));
    }
    out
}

/// 数の符号（決まらなければ None）
fn sign(t: &Term) -> Option<i32> {
    if vanish::vanishes(t) {
        return Some(0);
    }
    let b = ball::eval(t, 160).ok().filter(|b| !b.contains_zero())?;
    (b.to_f64().1.abs() < 1e-30).then(|| if b.to_f64().0 > 0.0 { 1 } else { -1 })
}

/// 2 変数の 3 次式の、最小の個数
struct Least {
    real: usize,
    complex: usize,
    /// 実数の最小の和（2 個までのとき）と、複素数の最小の和
    over_real: Option<Sum>,
    over_complex: Option<Sum>,
}

/// 係数が全部、実数の数の 3 次式
fn cubic(f: &[Term]) -> Option<Least> {
    if !f.iter().all(|t| t.is_number() && !crate::exact::term::has_i(t)) {
        return None;
    }
    let third = |t: &Term| mul(vec![Term::rat(1, 3), t.clone()]);
    let [a, b, c, e] = [f[0].clone(), third(&f[1]), third(&f[2]), f[3].clone()];
    let two = |p: &Term, q: &Term, r: &Term, s: &Term| tidy(sub(mul(vec![p.clone(), q.clone()]), mul(vec![r.clone(), s.clone()])));
    // ヘッセの式 H = h0 x² + h1 xy + h2 y²（定数倍を除く）
    let (h0, h1, h2) = (two(&a, &c, &b, &b), two(&a, &e, &b, &c), two(&b, &e, &c, &c));
    if f.iter().all(vanish::vanishes) {
        return Some(Least { real: 0, complex: 0, over_real: None, over_complex: None });
    }
    if [&h0, &h1, &h2].iter().all(|t| t.is_zero()) {
        // f = k(px + qy)³
        let l = if a.is_zero() { vec![Term::zero(), Term::one()] } else { vec![Term::one(), tidy(crate::exact::term::div(b, a.clone()))] };
        let s = fitted(f, 3, &[l]);
        return Some(Least { real: 1, complex: 1, over_complex: s.clone(), over_real: s });
    }
    let d = tidy(sub(pow(h1.clone(), Term::int(2)), mul(vec![Term::int(4), h0.clone(), h2.clone()])));
    let s = sign(&d)?;
    if s == 0 {
        return Some(Least { real: 3, complex: 3, over_real: None, over_complex: None });
    }
    let root = pow(d, Term::rat(1, 2));
    let forms: Vec<Form> = if h0.is_zero() {
        vec![vec![Term::zero(), Term::one()], vec![h1, h2]]
    } else {
        // H = h0 (x − r₁y)(x − r₂y)
        [root.clone(), neg(root)].into_iter().map(|r| vec![Term::one(), tidy(crate::exact::term::div(sub(h1.clone(), r), mul(vec![Term::int(2), h0.clone()])))]).collect()
    };
    let two = fitted(f, 3, &forms).filter(|s| s.len() == 2);
    Some(if s > 0 { Least { real: 2, complex: 2, over_real: two.clone(), over_complex: two } } else { Least { real: 3, complex: 2, over_real: None, over_complex: two } })
}

/// 和の文（`latex` が偽なら画面の文）
fn told(s: &Sum, vars: &[String], d: u32, latex: bool) -> String {
    let form = |l: &Form| {
        let list: Vec<(Term, String)> = l.iter().zip(vars).filter(|x| !x.0.is_zero()).map(|(c, v)| (c.clone(), v.clone())).collect();
        let one = list.len() == 1 && list[0].0.is_one();
        let t = joined(&list, latex);
        match (one, latex) {
            (true, _) => t,
            (false, true) => format!("\\left({t}\\right)"),
            (false, false) => format!("({t})"),
        }
    };
    let power = if latex { format!("^{{{d}}}") } else { crate::rings::ring::raised(d as usize) };
    let list: Vec<(Term, String)> = s.iter().map(|(c, l)| (c.clone(), format!("{}{power}", form(l)))).collect();
    joined(&list, latex)
}

pub(super) fn answer(text: &str, params: &Params) -> Result<Answer, String> {
    let free: Vec<String> = crate::generic::Scan::new(text).map(|s| s.names()).unwrap_or_default().into_iter().filter(|v| !params.contains_key(v) && !crate::expand::is_defined(v)).collect();
    let (f, _) = vanish::term_with(text, params, &free)?;
    let f = tidy(f);
    let mut vars: Vec<String> = Vec::new();
    crate::exact::solve::collect_syms(&f, &mut vars);
    vars.retain(|v| !params.contains_key(v));
    // 座標の文字があれば、それだけが変数
    if vars.iter().any(|v| crate::equation::coord_index(v).is_some()) {
        vars.retain(|v| crate::equation::coord_index(v).is_some());
    }
    vars.sort();
    if vars.is_empty() {
        return Err("powersum(f) には、x と y などの斉次多項式を書いてください（例 powersum(6x^2y)）".into());
    }
    let table = monomials(&f, &vars).ok_or("多項式ではないので、1 次式の累乗の和に書けません")?;
    let degrees: Vec<u32> = table.keys().map(|k| k.iter().sum()).collect();
    let d = degrees.first().copied().unwrap_or(0);
    if degrees.iter().any(|x| *x != d) {
        return Err("次数のそろった式（斉次多項式）ではないので、同じ累乗の和には書けません。次数ごとに分けてください".into());
    }
    if d < 2 {
        return Err("2 次からの斉次多項式を書いてください".into());
    }
    if d > 16 {
        return Err("16 次までの式で使えます（係数の階乗が大きくなりすぎるため）".into());
    }
    let two = vars.len() == 2;
    // 係数にスライダーがあれば、場合分けは今の値で
    let moving = table.values().any(|c| !c.is_number());
    let list = binary_or_empty(&table, d, two);
    let fixed: Option<Vec<Term>> = list.iter().map(|t| vanish::at_sliders(t, params)).collect();
    let least = if two && d == 3 { fixed.as_deref().and_then(cubic) } else { None };
    let mut sum = match vars.len() {
        1 => table.values().map(|c| (c.clone(), vec![Term::one()])).collect(),
        2 => nodes(&list, d).ok_or("内部エラー: 累乗の和が作れません")?,
        _ => polarized(&table, d)?,
    };
    // 2 次形式は、係数の行列の階数が最小の個数
    let rank = if d == 2 {
        let now: Option<BTreeMap<Vec<u32>, Term>> = table.iter().map(|(k, c)| vanish::at_sliders(c, params).filter(Term::is_number).map(|c| (k.clone(), c))).collect();
        now.map(|t| {
            let best = squares(&quadratic(&t, vars.len()));
            let rank = best.len();
            if !moving && rank < sum.len() {
                sum = best;
            }
            rank
        })
    } else {
        None
    };
    if let Some(s) = least.as_ref().and_then(|l| l.over_real.clone()).filter(|_| !moving) {
        sum = s;
    }
    // $x$ を含むものから
    sum.sort_by_key(|(_, l)| l.iter().position(|c| !c.is_zero()));
    // 作った和を展開して、もとの式に戻るか確かめる
    let back = add(sum.iter().map(|(c, l)| mul(vec![c.clone(), pow(linear(l, &vars), Term::int(i64::from(d)))])).collect());
    if !vanish::vanishes(&tidy(sub(back, f.clone()))) {
        return Err("作った和がもとの式に戻ることを確かめられませんでした".into());
    }
    let count = sum.len();
    let mut out = Answer { kind: format!("1 次式の {d} 乗の和（{count} 個）: {}", told(&sum, &vars, d, false)), latex: Some(told(&sum, &vars, d, true)), ..Default::default() };
    out.notes.push(format!("展開すると、もとの式に戻ることを確かめました。同じ係数の、番号が {d} つの対称なテンソルを、1 本のベクトルの {d} 個の積 {count} 個に分けたものと同じ"));
    match &least {
        Some(l) => {
            let place = if moving { "スライダーの今の値では、" } else { "" };
            out.notes.push(match (l.real, l.complex) {
                (0, _) => format!("{place}この式は 0 なので、0 個"),
                (1, _) => format!("{place}1 つの 1 次式の 3 乗だけで書けるので、1 個が最小"),
                (2, _) => format!("{place}実数でも複素数でも 2 個が最小（ヘッセの式が、実数の違う 2 つの 1 次式に分かれる）"),
                (_, 2) => format!("{place}実数では 3 個が最小、複素数なら 2 個で書ける{}", l.over_complex.as_ref().map_or(String::new(), |s| format!(": {}", told(s, &vars, d, false)))),
                _ => format!("{place}実数でも複素数でも 3 個が最小（ヘッセの式が 1 次式の 2 乗になり、違う 2 つに分かれない）"),
            });
            // スライダーで行の数が変わらないように、値によらず書く
            if moving {
                out.notes.push("上の和は、スライダーのどの値でも使える形なので、個数は最小とは限りません".into());
            }
        }
        None if rank.is_some() => {
            let k = rank.unwrap_or(0);
            out.notes.push(if moving { format!("スライダーの今の値では、最小の個数は {k}（係数の対称行列の階数）") } else { format!("{k} 個が最小（係数の対称行列の階数。2 乗の和は、階数 1 の行列の和）") });
        }
        None if count == 1 => out.notes.push("0 でないので、1 個が最小".into()),
        None => out.notes.push("個数が最小とは限りません（最小かは調べていません）".into()),
    }
    Ok(out)
}

fn binary_or_empty(table: &BTreeMap<Vec<u32>, Term>, d: u32, two: bool) -> Vec<Term> {
    if two { binary(table, d) } else { Vec::new() }
}
