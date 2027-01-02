//! 数を掛けた行列・作用素の随伴 $(\lambda A)^*=\overline\lambda A^*$・$(iA)^*=-iA^*$・$(AB)^*=B^*A^*$。
//!
//! 大文字（行で決めていないか、$M_n(\mathbb C)$・$M_n(\mathbb R)$ と宣言したもの）は行列、小文字は複素数（宣言が実数なら実数）。
//! 両辺を「数 × 行列の語」の和に開いて比べる。違えば、2 次の行列を実際に入れて、両辺の違う組を反例にする（見つからなければ答えない）

use std::collections::BTreeMap;

use num_complex::Complex64;

use super::{Kind, Page};
use crate::functions::Func;
use crate::parser::{parse, BinOp, Constant, Expr};

/// 行列の語: 名前と随伴か
type Word = Vec<(String, bool)>;
/// 数の文字の単項式: 名前と共役か（並べ替えたもの）
type Mono = Vec<(String, bool)>;
/// 係数は複素数の整数 $a+bi$
type Sum = BTreeMap<(Mono, Word), (i64, i64)>;
type M = [Complex64; 4];

struct Names<'a> {
    page: &'a Page<'a>,
}

impl Names<'_> {
    fn matrix(&self, n: &str) -> bool {
        n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && matches!(self.page.kind(n), None | Some(Kind::Matrix)) && self.page.value(n).is_none()
    }

    /// 数の文字なら、実数か
    fn scalar(&self, n: &str) -> Option<bool> {
        let small = n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "x" | "y" | "u" | "v" | "n" | "m" | "d") || ["lambda", "mu", "alpha", "beta", "gamma", "c"].contains(&n);
        match self.page.kind(n) {
            Some(Kind::Real | Kind::Whole) => Some(true),
            Some(Kind::Complex) => Some(false),
            None if small && self.page.value(n).is_none() => Some(false),
            _ => None,
        }
    }

    fn sum(&self, e: &Expr) -> Option<Sum> {
        let one = |c: (i64, i64)| Sum::from([((Vec::new(), Vec::new()), c)]);
        Some(match e {
            Expr::Num(v) if *v == 0.0 => Sum::new(),
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => one((*v as i64, 0)),
            Expr::Const(Constant::I) => one((0, 1)),
            Expr::Var(n) if n == "O" && self.page.kind(n).is_none() => Sum::new(),
            Expr::Var(n) if self.matrix(n) => Sum::from([((Vec::new(), if matches!(n.as_str(), "I" | "E") && self.page.kind(n).is_none() { Vec::new() } else { vec![(n.clone(), false)] }), (1, 0))]),
            Expr::Var(n) => {
                self.scalar(n)?;
                Sum::from([((vec![(n.clone(), false)], Vec::new()), (1, 0))])
            }
            Expr::Neg(a) => times(&one((-1, 0)), &self.sum(a)?),
            Expr::Bin(BinOp::Add, a, b) => plus(self.sum(a)?, &self.sum(b)?, 1),
            Expr::Bin(BinOp::Sub, a, b) => plus(self.sum(a)?, &self.sum(b)?, -1),
            Expr::Bin(BinOp::Mul, a, b) => times(&self.sum(a)?, &self.sum(b)?),
            Expr::Bin(BinOp::Pow, a, k) => match &**k {
                Expr::Var(s) if s == "∗" || s == "†" => self.star(&self.sum(a)?)?,
                Expr::Num(k) if (1.0..=5.0).contains(k) && k.fract() == 0.0 => {
                    let w = self.sum(a)?;
                    (1..*k as usize).fold(w.clone(), |s, _| times(&s, &w))
                }
                _ => return None,
            },
            // 数の上線
            Expr::Call(Func::Conj, v) => {
                let s = self.sum(v.first()?)?;
                if s.keys().any(|k| !k.1.is_empty()) {
                    return None;
                }
                self.star(&s)?
            }
            _ => return None,
        })
    }

    fn star(&self, s: &Sum) -> Option<Sum> {
        let mut out = Sum::new();
        for ((m, w), c) in s {
            let mut m: Mono = m.iter().map(|(n, b)| Some((n.clone(), !b && !self.scalar(n)?))).collect::<Option<_>>()?;
            m.sort();
            let w: Word = w.iter().rev().map(|(n, b)| (n.clone(), !b)).collect();
            let e = out.entry((m, w)).or_insert((0, 0));
            *e = (e.0 + c.0, e.1 - c.1);
        }
        Some(out)
    }
}

fn plus(mut a: Sum, b: &Sum, s: i64) -> Sum {
    for (k, c) in b {
        let e = a.entry(k.clone()).or_insert((0, 0));
        *e = (e.0 + s * c.0, e.1 + s * c.1);
    }
    a.retain(|_, c| *c != (0, 0));
    a
}

fn times(a: &Sum, b: &Sum) -> Sum {
    let mut out = Sum::new();
    for ((m, w), c) in a {
        for ((n, v), d) in b {
            let mut mono: Mono = m.iter().chain(n).cloned().collect();
            mono.sort();
            let e = out.entry((mono, w.iter().chain(v).cloned().collect())).or_insert((0, 0));
            *e = (e.0 + c.0 * d.0 - c.1 * d.1, e.1 + c.0 * d.1 + c.1 * d.0);
        }
    }
    out.retain(|_, c| *c != (0, 0));
    out
}

fn product(a: &M, b: &M) -> M {
    [a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3], a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3]]
}

/// 和の値（文字ごとの行列・数を入れる）
fn value(s: &Sum, matrices: &BTreeMap<String, M>, scalars: &BTreeMap<String, Complex64>) -> M {
    let mut out = [Complex64::new(0.0, 0.0); 4];
    for ((m, w), c) in s {
        let mut k = Complex64::new(c.0 as f64, c.1 as f64);
        for (n, bar) in m {
            k *= if *bar { scalars[n].conj() } else { scalars[n] };
        }
        let mut x = [k, Complex64::new(0.0, 0.0), Complex64::new(0.0, 0.0), k];
        for (n, star) in w {
            let a = matrices[n];
            x = product(&x, &if *star { [a[0].conj(), a[2].conj(), a[1].conj(), a[3].conj()] } else { a });
        }
        out.iter_mut().zip(x).for_each(|(o, x)| *o += x);
    }
    out
}

fn shown(c: Complex64) -> String {
    match (c.re, c.im) {
        (a, 0.0) => format!("{a}"),
        (0.0, 1.0) => "i".into(),
        (0.0, -1.0) => "−i".into(),
        (0.0, b) => format!("{b}i"),
        (a, b) => format!("{a} {} {}i", if b < 0.0 { "−" } else { "+" }, if b.abs() == 1.0 { String::new() } else { format!("{}", b.abs()) }),
    }
}

pub(super) fn read(p: &mut Page) {
    if !p.row.contains(['∗', '†']) || p.row.contains(['@', '⟦', '∘', '⇒', '⇔', '∈', '[', ',', '<', '>']) || p.row.contains("abs") {
        return;
    }
    let Some((l, r)) = p.row.split_once('=').filter(|(_, r)| !r.contains('=')) else { return };
    let (Ok(l), Ok(r)) = (parse(l), parse(r)) else { return };
    let names = Names { page: p };
    let (Some(a), Some(b)) = (names.sum(&l), names.sum(&r)) else { return };
    let words = |s: &Sum, k: usize| -> Vec<String> { s.keys().flat_map(|x| if k == 0 { x.0.clone() } else { x.1.clone() }).map(|x| x.0).collect() };
    let collect = |k: usize| -> std::collections::BTreeSet<String> { words(&a, k).into_iter().chain(words(&b, k)).collect() };
    let (scalars, matrices) = (collect(0), collect(1));
    // 数の付かない、宣言も無い等式は、作用素の段（textbook/operator_norms.rs）が答える
    let plain = scalars.is_empty() && !a.values().chain(b.values()).any(|c| c.1 != 0) && matrices.iter().all(|n| p.kind(n).is_none());
    if matrices.is_empty() || plain || l == r {
        return;
    }
    // X^* = X・X^*X = XX^* のような、行列 1 つの等式は、行列を決める条件の行
    let plain = |s: &Sum| s.keys().all(|k| k.0.is_empty() && k.1.len() <= 2) && s.values().all(|c| c.1 == 0);
    if plain(&a) && plain(&b) && matrices.len() == 1 && a != b {
        return;
    }
    let real = |n: &String| p.others().any(|l| l.contains('∈') && l.contains("(ℝ)") && crate::generic::uses(l, n));
    let list = matrices.iter().cloned().collect::<Vec<_>>().join("・");
    let more = if scalars.is_empty() { String::new() } else { format!("、どの数 {} でも", scalars.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")) };
    let note = "* は随伴（共役転置）と読みました（別の名前なら、A^* = … の行を足してください）";
    if a == b {
        p.answer(format!("成り立つ（真）。どの行列 {list}{more}（随伴は、積の順を逆にし、数を共役にする、で両辺をそろえました）"));
        p.note(note);
        return;
    }
    let c = |a: f64, b: f64| Complex64::new(a, b);
    let pool: [M; 5] = [[c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(1.0, 0.0)], [c(0.0, 0.0), c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0)], [c(1.0, 0.0), c(0.0, 0.0), c(0.0, 0.0), c(2.0, 0.0)], [c(0.0, 1.0), c(0.0, 0.0), c(0.0, 0.0), c(1.0, 0.0)], [c(0.0, 0.0), c(0.0, 0.0), c(1.0, 0.0), c(0.0, 0.0)]];
    let values = [c(0.0, 1.0), c(1.0, 1.0), c(2.0, 0.0)];
    for step in 0..pool.len().pow(matrices.len().min(3) as u32) * values.len() {
        let mut k = step / values.len();
        let mut given = BTreeMap::new();
        for n in &matrices {
            given.insert(n.clone(), pool[k % pool.len()]);
            k /= pool.len();
        }
        if matrices.iter().any(|n| real(n) && given[n].iter().any(|x| x.im != 0.0)) {
            continue;
        }
        let numbers: BTreeMap<String, Complex64> = scalars.iter().enumerate().map(|(j, n)| (n.clone(), if names.scalar(n) == Some(true) { c(2.0 + j as f64, 0.0) } else { values[(step + j) % values.len()] })).collect();
        let (x, y) = (value(&a, &given, &numbers), value(&b, &given, &numbers));
        if x.iter().zip(y).any(|(x, y)| (x - y).norm() > 1e-9) {
            let mut with: Vec<String> = given.iter().map(|(n, m)| format!("{n} = ({} {}; {} {})", shown(m[0]), shown(m[1]), shown(m[2]), shown(m[3]))).collect();
            with.extend(numbers.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), shown(*v))));
            p.answer(format!("成り立たない（偽）。反例（2 次の行列）: {}", with.join("、")));
            p.note(note);
            return;
        }
    }
}
