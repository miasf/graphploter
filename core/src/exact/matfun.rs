//! 行列の関数 $f(A)$（文書 37 の LN4）: $e^{sA}$・$\sin(sA)$・$\cos(sA)$・$\sqrt A$・$\ln A$・$A^k$（k は文字）。
//!
//! $f(A)=\sum_\alpha\sum_{j<m_\alpha}\frac{f^{(j)}(\alpha)}{j!}(A-\alpha I)^jZ_\alpha$（$m_\alpha$ は最小多項式での重複度、$Z_\alpha$ は一般固有空間への射影）。
//! 射影は、最小多項式を $(x-\alpha)^m h(x)$ と分け、$h$ の逆を $(x-\alpha)^m$ を法として求めた多項式に A を入れる。成分は体 $\mathbb Q(\alpha)$ の元のまま
//! 計算するので、固有値が重なっていても近くても、どの細胞があるかはちょうど決まる（[`split`]）。
//!
//! - [`exact`]: 根号・三角関数の式。実の行列の共役な固有値は 1 つにまとめ、$i$ の無い式にする（3 次以上の既約因数の根は、式が大きいので出さない）
//! - [`Part::value`]: 小数の値（どの次数の因数でも）。画面の式（`crate::views::matrix_functions`）が使う

use super::eigen::{Eigen, Field};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{add, call, mul, neg, pow, Atom, Term};
use super::{ball, Budget, Stop};
use crate::functions::Func;
use fieldnum::canonical::{self as canon, Mat};

/// 体 $\mathbb Q(\alpha)$ の計算の規則（仕事の量を数える）
struct Over<'a>(&'a Field, &'a Budget);

impl canon::Ring for Over<'_> {
    type E = Poly;
    fn zero(&self) -> Poly {
        Poly::zero()
    }
    fn one(&self) -> Poly {
        Poly::constant(Rat::ONE)
    }
    fn add(&self, a: &Poly, b: &Poly) -> Poly {
        a.add(b)
    }
    fn neg(&self, a: &Poly) -> Poly {
        a.scale(&-Rat::ONE)
    }
    fn mul(&self, a: &Poly, b: &Poly) -> Poly {
        // 仕事の量を使い切ったら、答えは [`split`] の終わりで捨てる
        self.0.mul(a, b, self.1).unwrap_or_else(|_| Poly::zero())
    }
    fn stopped(&self) -> bool {
        self.1.remaining() == 0
    }
}
impl canon::Field for Over<'_> {
    fn inv(&self, a: &Poly) -> Poly {
        self.0.inv(a)
    }
}

/// 既約因数 1 つぶんの、射影とべき零の部分
pub struct Part {
    /// [`Eigen::groups`] の番号
    pub group: usize,
    /// $(A-\alpha I)^jZ_\alpha$（j = 0, 1, …。0 でないものだけ。成分は α の多項式、行の順）
    pub powers: Vec<Vec<Poly>>,
}

impl Part {
    /// 根 α の値を入れた成分（小数）
    pub fn value(&self, j: usize, alpha: (f64, f64)) -> Vec<(f64, f64)> {
        self.powers[j]
            .iter()
            .map(|p| p.0.iter().rev().fold((0.0, 0.0), |s, c| (s.0 * alpha.0 - s.1 * alpha.1 + c.to_f64().value(), s.0 * alpha.1 + s.1 * alpha.0)))
            .collect()
    }
}

/// 射影とべき零の部分に分ける
pub fn split(e: &Eigen, budget: &Budget) -> Result<Vec<Part>, Stop> {
    let n = e.n;
    let flat: Vec<Rat> = e.a.iter().flatten().cloned().collect();
    let minimal = Poly(canon::minpoly(&super::canonical::Ratios(budget), &Mat::new(n, n, flat)));
    let mut out = Vec::new();
    for (group, g) in e.groups.iter().enumerate() {
        let f = Over(&g.field, budget);
        let mut m = 0;
        let mut rest = minimal.clone();
        loop {
            let (q, r) = rest.divrem(&g.factor);
            if !r.is_zero() {
                break;
            }
            rest = q;
            m += 1;
        }
        // h(x) = 最小多項式 / (x − α)^m（係数は体の元）
        let linear = [canon::Ring::neg(&f, &g.field.alpha()), canon::Ring::one(&f)];
        let mut h: Vec<Poly> = minimal.0.iter().map(|c| Poly::constant(c.clone())).collect();
        for _ in 0..m {
            h = canon::divrem(&f, &h, &linear).0;
        }
        // α のまわりの展開 h = Σ c_j (x − α)^j と、その逆 Σ d_j (x − α)^j（m 項まで）
        let mut c = Vec::new();
        let mut left = h.clone();
        for _ in 0..m {
            let (q, r) = canon::divrem(&f, &left, &linear);
            c.push(r.into_iter().next().unwrap_or_else(Poly::zero));
            left = q;
        }
        let first = g.field.inv(&c[0]);
        let mut d = vec![first.clone()];
        for j in 1..m {
            let s = (1..=j).fold(Poly::zero(), |s, i| s.add(&canon::Ring::mul(&f, &c[i], &d[j - i])));
            d.push(canon::Ring::mul(&f, &canon::Ring::neg(&f, &s), &first));
        }
        let a = Mat::new(n, n, e.a.iter().flatten().map(|q| Poly::constant(q.clone())).collect());
        let nil = Mat::new(n, n, g.shifted.iter().flatten().cloned().collect());
        let mut z = canon::mul(&f, &canon::at_matrix(&f, &d, &nil), &canon::at_matrix(&f, &h, &a));
        let mut powers = Vec::new();
        for _ in 0..m {
            powers.push(z.a.clone());
            z = canon::mul(&f, &nil, &z);
        }
        if canon::Ring::stopped(&f) {
            return Err(Stop::TimeUp);
        }
        out.push(Part { group, powers });
    }
    Ok(out)
}

/// 関数の種類
#[derive(Clone, Debug, PartialEq)]
pub enum MatFn {
    Exp,
    Sin,
    Cos,
    Sinh,
    Cosh,
    Sqrt,
    Ln,
    /// $A^k$（k は文字の式）
    Power(Term),
}

impl MatFn {
    pub fn of(f: Func) -> Option<MatFn> {
        Some(match f {
            Func::Exp => MatFn::Exp,
            Func::Sin => MatFn::Sin,
            Func::Cos => MatFn::Cos,
            Func::Sinh => MatFn::Sinh,
            Func::Cosh => MatFn::Cosh,
            Func::Sqrt => MatFn::Sqrt,
            Func::Ln => MatFn::Ln,
            _ => return None,
        })
    }
}

/// 実部と虚部
type Pair = (Term, Term);

fn times(a: &Pair, b: &Pair) -> Pair {
    let m = |x: &Term, y: &Term| mul(vec![x.clone(), y.clone()]);
    (add(vec![m(&a.0, &b.0), neg(m(&a.1, &b.1))]), add(vec![m(&a.0, &b.1), m(&a.1, &b.0)]))
}

fn scaled(a: &Pair, c: &Term) -> Pair {
    (mul(vec![a.0.clone(), c.clone()]), mul(vec![a.1.clone(), c.clone()]))
}

/// $\alpha^{-j}$
fn inverse_power(a: &Pair, j: usize) -> Pair {
    let r2 = add(vec![pow(a.0.clone(), Term::int(2)), pow(a.1.clone(), Term::int(2))]);
    let inv = if a.1.is_zero() { (pow(a.0.clone(), Term::int(-1)), Term::zero()) } else { scaled(&(a.0.clone(), neg(a.1.clone())), &pow(r2, Term::int(-1))) };
    (0..j).fold((Term::one(), Term::zero()), |s, _| times(&s, &inv))
}

/// 偏角（−π より大きく π 以下。a ≠ 0）
fn angle(a: &Pair, v: (f64, f64)) -> Term {
    let pi = Term::Atom(Atom::Pi);
    if a.1.is_zero() {
        return if v.0 > 0.0 { Term::zero() } else { pi };
    }
    let side = if v.1 > 0.0 { Term::one() } else { Term::int(-1) };
    if a.0.is_zero() {
        return mul(vec![side, Term::rat(1, 2), pi]);
    }
    let t = call(Func::Atan, vec![mul(vec![a.1.clone(), pow(a.0.clone(), Term::int(-1))])]);
    if v.0 > 0.0 { t } else { add(vec![t, mul(vec![side, pi])]) }
}

fn rat_i(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

/// $\frac{1}{j!}\frac{d^j}{dx^j}f(sx)$ の $x=\alpha$ での値。`v` は α の小数の値
fn taylor(f: &MatFn, s: &Term, alpha: &Pair, v: (f64, f64), j: usize) -> Result<Pair, Stop> {
    let factorial = Term::Num(Rat::ONE / (1..=j as i64).fold(Rat::ONE, |p, k| p * rat_i(k)));
    let scale = mul(vec![factorial, pow(s.clone(), Term::int(j as i64))]);
    let at = |x: &Term| mul(vec![s.clone(), x.clone()]);
    let (p, q) = (at(&alpha.0), at(&alpha.1));
    let one = |f: Func, x: &Term| call(f, vec![x.clone()]);
    let real = alpha.1.is_zero();
    Ok(match f {
        MatFn::Exp => {
            let size = call(Func::Exp, vec![p]);
            let size = mul(vec![size, scale]);
            if real { (size, Term::zero()) } else { (mul(vec![size.clone(), one(Func::Cos, &q)]), mul(vec![size, one(Func::Sin, &q)])) }
        }
        MatFn::Sin | MatFn::Cos => {
            // sin の j 回微分は、sin, cos, −sin, −cos。cos は 1 つ先から
            let turn = (j + usize::from(*f == MatFn::Cos)) % 4;
            let sign = if turn >= 2 { neg(scale) } else { scale };
            let (sin, cos) = (one(Func::Sin, &p), one(Func::Cos, &p));
            let value = if real {
                (if turn % 2 == 0 { sin } else { cos }, Term::zero())
            } else {
                let (sh, ch) = (one(Func::Sinh, &q), one(Func::Cosh, &q));
                if turn % 2 == 0 { (mul(vec![sin, ch]), mul(vec![cos, sh])) } else { (mul(vec![cos, ch]), neg(mul(vec![sin, sh]))) }
            };
            scaled(&value, &sign)
        }
        MatFn::Sinh | MatFn::Cosh => {
            let even = (j + usize::from(*f == MatFn::Cosh)) % 2 == 0;
            let (sh, ch) = (one(Func::Sinh, &p), one(Func::Cosh, &p));
            let value = if real {
                (if even { sh } else { ch }, Term::zero())
            } else {
                let (sin, cos) = (one(Func::Sin, &q), one(Func::Cos, &q));
                if even { (mul(vec![sh, cos]), mul(vec![ch, sin])) } else { (mul(vec![ch, cos]), mul(vec![sh, sin])) }
            };
            scaled(&value, &scale)
        }
        MatFn::Sqrt | MatFn::Ln | MatFn::Power(_) if alpha.0.is_zero() && real => match f {
            // 0 の固有値: √0 = 0（細胞があるときは、使う側が先に断る）、0^k は k = j の所だけ 1（k ≥ m の条件で 0）
            MatFn::Sqrt if j == 0 => (Term::zero(), Term::zero()),
            MatFn::Power(_) => (Term::zero(), Term::zero()),
            _ => return Err(Stop::NotExist("固有値 0 で定義されない関数です".into())),
        },
        MatFn::Sqrt => {
            // binom(1/2, j) √α α^{−j}
            let c = (0..j as i64).fold(Rat::ONE, |c, i| c * (Rat::ONE / rat_i(2) - rat_i(i)) / rat_i(i + 1));
            let half = Term::rat(1, 2);
            let root = if real {
                let size = pow(if v.0 > 0.0 { alpha.0.clone() } else { neg(alpha.0.clone()) }, half);
                if v.0 > 0.0 { (size, Term::zero()) } else { (Term::zero(), size) }
            } else {
                let r = pow(add(vec![pow(alpha.0.clone(), Term::int(2)), pow(alpha.1.clone(), Term::int(2))]), half.clone());
                let part = |sign: i64| pow(mul(vec![half.clone(), add(vec![r.clone(), mul(vec![Term::int(sign), alpha.0.clone()])])]), half.clone());
                (part(1), if v.1 > 0.0 { part(-1) } else { neg(part(-1)) })
            };
            scaled(&times(&root, &inverse_power(alpha, j)), &Term::Num(c))
        }
        MatFn::Ln if j == 0 => {
            let r2 = add(vec![pow(alpha.0.clone(), Term::int(2)), pow(alpha.1.clone(), Term::int(2))]);
            let size = if real { call(Func::Ln, vec![if v.0 > 0.0 { alpha.0.clone() } else { neg(alpha.0.clone()) }]) } else { mul(vec![Term::rat(1, 2), call(Func::Ln, vec![r2])]) };
            (size, angle(alpha, v))
        }
        MatFn::Ln => scaled(&inverse_power(alpha, j), &Term::rat(if j % 2 == 1 { 1 } else { -1 }, j as u64)),
        MatFn::Power(k) => {
            // binom(k, j) α^{k−j}
            let c = (0..j as i64).fold(Term::one(), |c, i| mul(vec![c, add(vec![k.clone(), Term::int(-i)])]));
            let c = mul(vec![c, Term::Num(Rat::ONE / (1..=j as i64).fold(Rat::ONE, |p, i| p * rat_i(i)))]);
            let whole = if real {
                (pow(alpha.0.clone(), k.clone()), Term::zero())
            } else {
                let r2 = add(vec![pow(alpha.0.clone(), Term::int(2)), pow(alpha.1.clone(), Term::int(2))]);
                let size = pow(r2, mul(vec![Term::rat(1, 2), k.clone()]));
                let t = mul(vec![k.clone(), angle(alpha, v)]);
                (mul(vec![size.clone(), call(Func::Cos, vec![t.clone()])]), mul(vec![size, call(Func::Sin, vec![t])]))
            };
            scaled(&times(&whole, &inverse_power(alpha, j)), &c)
        }
    })
}

/// 実部と虚部（2 次までの因数の根）。$p\pm qi$ の形
fn pair_of(root: &Term) -> Result<Pair, Stop> {
    if ball::value(root, 64).is_ok_and(|b| b.is_real()) {
        return Ok((root.clone(), Term::zero()));
    }
    super::term::re_im(root).ok_or_else(|| Stop::NotFound("固有値の実部と虚部を分けられません".into()))
}

/// 答え: 成分（行の順）と、成り立つ条件・読み方の文（LaTeX）
pub struct Answer {
    pub items: Vec<Term>,
    pub notes: Vec<String>,
}

/// $f(sA)$ の厳密な形。`s` は文字を含んでよい（$\sqrt{\ }$・$\ln$・$A^k$ では 1）
pub fn exact(f: &MatFn, s: &Term, e: &Eigen, budget: &Budget) -> Result<Answer, Stop> {
    let n = e.n;
    exists(f, e, budget)?;
    if let Some(g) = e.groups.iter().find(|g| g.factor.deg() > 2) {
        let st = super::latex::Style::default();
        return Err(Stop::NotFound(format!("固有値が {} = 0 の根なので、式が大きくなります（値は小数で出します）", super::commands::poly_text(&g.factor, "λ", &st).1)));
    }
    let mut sums: Vec<Vec<Term>> = vec![Vec::new(); n * n];
    let mut notes = Vec::new();
    for part in split(e, budget)? {
        let g = &e.groups[part.group];
        let roots = g.roots.as_ref().ok_or_else(|| Stop::NotFound("固有値を根号で表せません".into()))?;
        for root in roots {
            let v = ball::value(root, 64).map_err(|_| Stop::NotFound("固有値の値を計算できません".into()))?.to_f64();
            let alpha = pair_of(root)?;
            let single = alpha.1.is_zero();
            // 共役な組は、虚部が正のものだけを取って、実部の 2 倍
            if !single && v.1 < 0.0 {
                continue;
            }
            if single && v.0 == 0.0 {
                if let MatFn::Power(k) = f {
                    notes.push(format!("{}\\ge {}\\ \\text{{のとき}}", super::latex::to_latex(k, &Default::default()), part.powers.len()));
                }
            }
            for (j, z) in part.powers.iter().enumerate() {
                let value = taylor(f, s, &alpha, v, j)?;
                for (k, c) in z.iter().enumerate().filter(|(_, c)| !c.is_zero()) {
                    // c(α) = c₀ + c₁α（因数は 2 次まで）
                    let num = |k: usize| Term::Num(c.0.get(k).cloned().unwrap_or(Rat::ZERO));
                    let re = add(vec![num(0), mul(vec![num(1), alpha.0.clone()])]);
                    let im = mul(vec![num(1), alpha.1.clone()]);
                    let (x, y) = times(&value, &(re, im));
                    sums[k].push(match (single, matches!(f, MatFn::Sqrt | MatFn::Ln)) {
                        (true, true) if !y.is_zero() => add(vec![x, mul(vec![Term::Atom(Atom::I), y])]),
                        (true, _) => x,
                        (false, _) => mul(vec![Term::int(2), x]),
                    });
                }
            }
        }
    }
    let items: Vec<Term> = sums.into_iter().map(add).collect();
    // 別の道で確かめる: s = 3/10 の値を、べき級数・X² = A・e^X = A と比べる（A^k は、使う側がくり返しの積と比べる）
    if !matches!(f, MatFn::Power(_)) {
        if !s.is_number() {
            exact(f, &Term::rat(3, 10), e, budget)?;
        } else if !agrees(f, s, e, &items)? {
            return Err(Stop::NotFound("照らし合わせで食い違いました（行列の関数）".into()));
        }
    }
    Ok(Answer { items, notes })
}

/// 小数で、定義の式を満たすか
fn agrees(f: &MatFn, s: &Term, e: &Eigen, items: &[Term]) -> Result<bool, Stop> {
    let n = e.n;
    let unknown = || Stop::NotFound("値を計算できません".into());
    let x = items.iter().map(|t| ball::value(t, 64).map(|b| b.to_f64()).map_err(|_| unknown())).collect::<Result<Vec<_>, _>>()?;
    let s = ball::value(s, 64).map_err(|_| unknown())?.to_f64().0;
    let a: Vec<(f64, f64)> = e.a.iter().flatten().map(|q| (q.to_f64().value() * s, 0.0)).collect();
    let times = |p: &[(f64, f64)], q: &[(f64, f64)]| -> Vec<(f64, f64)> {
        (0..n * n).map(|k| (0..n).fold((0.0, 0.0), |s: (f64, f64), l| { let (x, y) = (p[k / n * n + l], q[l * n + k % n]); (s.0 + x.0 * y.0 - x.1 * y.1, s.1 + x.0 * y.1 + x.1 * y.0) })).collect()
    };
    let size = |m: &[(f64, f64)]| m.iter().fold(0.0f64, |s, z| s.max(z.0.hypot(z.1)));
    // 倍精度に収まらない成分のある行列（係数 10³⁰⁸ のスライダー）は、比べられない
    if [&a, &x].iter().any(|m| !(size(m) * n as f64 <= 1e290)) || a.iter().chain(&x).any(|z| z.0.is_nan() || z.1.is_nan()) {
        return Ok(true);
    }
    // e^{cM}（c = 1 か i）を、2^k で割ってべき級数・2 乗
    let exp = |m: &[(f64, f64)]| {
        let halves = (size(m) * n as f64 * 4.0).max(1.0).log2().ceil() as i32;
        let small: Vec<(f64, f64)> = m.iter().map(|z| (z.0 / 2f64.powi(halves), z.1 / 2f64.powi(halves))).collect();
        let mut term: Vec<(f64, f64)> = (0..n * n).map(|k| (f64::from(u8::from(k / n == k % n)), 0.0)).collect();
        let mut sum = term.clone();
        for k in 1..=18 {
            term = times(&term, &small).into_iter().map(|z| (z.0 / f64::from(k), z.1 / f64::from(k))).collect();
            sum.iter_mut().zip(&term).for_each(|(s, t)| *s = (s.0 + t.0, s.1 + t.1));
        }
        (0..halves).fold(sum, |s, _| times(&s, &s))
    };
    let turned: Vec<(f64, f64)> = a.iter().map(|z| (0.0, z.0)).collect();
    let minus: Vec<(f64, f64)> = a.iter().map(|z| (-z.0, 0.0)).collect();
    let half = |p: Vec<(f64, f64)>, q: Vec<(f64, f64)>, sign: f64| -> Vec<(f64, f64)> { p.iter().zip(&q).map(|(x, y)| ((x.0 + sign * y.0) / 2.0, (x.1 + sign * y.1) / 2.0)).collect() };
    let (left, right) = match f {
        MatFn::Exp => (x, exp(&a)),
        MatFn::Cos => (x, exp(&turned).iter().map(|z| (z.0, 0.0)).collect()),
        MatFn::Sin => (x, exp(&turned).iter().map(|z| (z.1, 0.0)).collect()),
        MatFn::Cosh => (x, half(exp(&a), exp(&minus), 1.0)),
        MatFn::Sinh => (x, half(exp(&a), exp(&minus), -1.0)),
        MatFn::Sqrt => (times(&x, &x), a),
        MatFn::Ln => (exp(&x), a),
        MatFn::Power(_) => return Ok(true),
    };
    let scale = size(&right).max(1.0);
    // 大きすぎて小数で比べられないものは、比べない
    if !scale.is_finite() || scale > 1e12 {
        return Ok(true);
    }
    Ok(left.iter().zip(&right).all(|(p, q)| (p.0 - q.0).hypot(p.1 - q.1) <= 1e-7 * scale))
}

/// 主値が決まるか: $\ln$ は正則なとき、$\sqrt{\ }$ は固有値 0 に細胞が無いとき
pub fn exists(f: &MatFn, e: &Eigen, budget: &Budget) -> Result<(), Stop> {
    let Some(g) = e.groups.iter().find(|g| g.factor == Poly::x()).filter(|_| matches!(f, MatFn::Ln | MatFn::Sqrt)) else { return Ok(()) };
    if *f == MatFn::Ln {
        return Err(Stop::NotExist("ln A はありません（固有値 0 があり、e^X はいつも正則なため）".into()));
    }
    if g.vectors.len() == g.mult {
        return Ok(());
    }
    // 平方根があるかは、核の次元の増え方で決まる: 同じ奇数が 2 回続かない（クロス・ランカスター）
    let flat = Mat::new(e.n, e.n, e.a.iter().flatten().cloned().collect());
    let dims = canon::nullities(&super::canonical::Ratios(budget), &flat);
    let steps: Vec<usize> = dims.iter().enumerate().map(|(k, d)| d - if k > 0 { dims[k - 1] } else { 0 }).collect();
    let text = dims.iter().map(usize::to_string).collect::<Vec<_>>().join(", ");
    Err(Stop::NotExist(if steps.windows(2).any(|w| w[0] == w[1] && w[0] % 2 == 1) {
        format!("X² = A となる行列 X はありません（dim ker A, dim ker A², … = {text} の増え方に、同じ奇数が続く）")
    } else {
        format!("√A の主値はありません（固有値 0 に大きさ 2 以上のジョルダン細胞がある。X² = A となる X はあるが、A の多項式では書けない。dim ker A, dim ker A², … = {text}）")
    }))
}

/// 負の固有値があるか（主値が実数の行列にならない）
pub fn has_negative(e: &Eigen) -> bool {
    e.groups.iter().any(|g| super::canonical::real_roots(&g.factor, Some(true)) > 0)
}

/// 和 `t` が和 `s` の有理数倍なら、その数（$-t-u=-(t+u)$）
fn multiple_of(t: &Term, s: &Term) -> Option<Rat> {
    let (Term::Add(p), Term::Add(q)) = (t, s) else { return None };
    let (a, first) = super::term::split_coeff(p.first()?);
    let b = q.iter().map(super::term::split_coeff).find(|x| x.1 == first)?.0;
    let c = a / b;
    let left = super::commands::expand(&add(vec![t.clone(), mul(vec![Term::Num(-c.clone()), s.clone()])]));
    left.is_zero().then_some(c)
}

/// $M=sA$（A は有理数の行列）と分ける: (s, A)。零行列は s = 1
pub fn factor(m: &super::matrix::EMat) -> Option<(Term, super::matrix::EMat)> {
    let Some(first) = m.a.iter().find(|t| !t.is_zero()) else { return Some((Term::one(), m.clone())) };
    let s = super::term::split_coeff(first).1;
    if s.is_one() {
        return m.a.iter().all(|t| t.as_rat().is_some()).then(|| (s, m.clone()));
    }
    let inv = pow(s.clone(), Term::int(-1));
    let a: Option<Vec<Term>> = m
        .a
        .iter()
        .map(|t| {
            let (c, rest) = super::term::split_coeff(t);
            let q = if t.is_zero() {
                Term::zero()
            } else if rest == s {
                Term::Num(c)
            } else if let Some(c) = multiple_of(t, &s) {
                Term::Num(c)
            } else {
                mul(vec![t.clone(), inv.clone()])
            };
            q.as_rat().is_some().then_some(q)
        })
        .collect();
    Some((s, super::matrix::EMat { rows: m.rows, cols: m.cols, a: a? }))
}

/// 行列 m の関数。文字の入った行列は、$\lambda I+N$（N は対角の 0 の三角）の指数関数と、2 次の指数関数だけ
pub fn apply(f: &MatFn, m: &super::matrix::EMat, budget: &Budget) -> Result<Answer, Stop> {
    if m.rows != m.cols {
        return Err(Stop::NotFound(format!("行列の関数は正方行列で使います（{}×{}）", m.rows, m.cols)));
    }
    let scaled = matches!(f, MatFn::Exp | MatFn::Sin | MatFn::Cos | MatFn::Sinh | MatFn::Cosh);
    match factor(m).filter(|(s, _)| scaled || s.is_one()) {
        Some((s, a)) => {
            let e = super::eigen::eigen(&a, super::eigen::MAX_EIG, budget)?;
            let mut out = exact(f, &s, &e, budget)?;
            if matches!(f, MatFn::Sqrt | MatFn::Ln) && has_negative(&e) {
                out.notes.push("\\text{主値（負の固有値があるので、実数の行列にはならない）}".into());
            }
            Ok(out)
        }
        None if *f == MatFn::Exp => letters(m),
        None => Err(Stop::NotFound("この関数は、成分が有理数の行列だけ厳密に計算します".into())),
    }
}

/// 文字の入った行列の指数関数
fn letters(m: &super::matrix::EMat) -> Result<Answer, Stop> {
    use super::matrix::{add_m, mul_m, scale, EMat};
    let n = m.rows;
    let lower = (0..n * n).all(|k| k / n >= k % n || m.a[k].is_zero());
    let upper = (0..n * n).all(|k| k / n <= k % n || m.a[k].is_zero());
    let one = |e: &Term| call(Func::Exp, vec![e.clone()]);
    if lower && upper {
        return Ok(Answer { items: (0..n * n).map(|k| if k / n == k % n { one(&m.a[k]) } else { Term::zero() }).collect(), notes: Vec::new() });
    }
    if (lower || upper) && (1..n).all(|i| m.at(i, i) == m.at(0, 0)) {
        let mut nil = m.clone();
        (0..n).for_each(|i| nil.a[i * n + i] = Term::zero());
        let (mut sum, mut term) = (EMat::identity(n), EMat::identity(n));
        for k in 1..n {
            term = scale(&Term::rat(1, k as u64), &mul_m(&term, &nil)?);
            sum = add_m(&sum, &term)?;
        }
        return Ok(Answer { items: scale(&one(m.at(0, 0)), &sum).a, notes: Vec::new() });
    }
    if n != 2 {
        return Err(Stop::NotFound("文字の入った行列の指数関数は、2 次か、対角の等しい三角行列だけ厳密に計算します".into()));
    }
    let (a, b, c, d) = (m.at(0, 0), m.at(0, 1), m.at(1, 0), m.at(1, 1));
    let half = Term::rat(1, 2);
    let gap = add(vec![a.clone(), neg(d.clone())]);
    let differ = |x: &Term, y: &Term| format!("{}\\ne {}\\ \\text{{のとき}}", super::latex::to_latex(x, &Default::default()), super::latex::to_latex(y, &Default::default()));
    if lower || upper {
        // 対角の違う三角: 角の成分は (e^a − e^d)/(a − d) の倍
        let slope = mul(vec![add(vec![one(a), neg(one(d))]), pow(gap, Term::int(-1))]);
        let off = |x: &Term| mul(vec![x.clone(), slope.clone()]);
        return Ok(Answer { items: vec![one(a), off(b), off(c), one(d)], notes: vec![differ(a, d)] });
    }
    // e^M = e^τ (cosh w I + (sinh w / w)(M − τI))、τ = (a + d)/2、w² = ((a − d)/2)² + bc
    let mid = mul(vec![half.clone(), add(vec![a.clone(), d.clone()])]);
    let w2 = super::commands::expand(&add(vec![mul(vec![Term::rat(1, 4), pow(gap.clone(), Term::int(2))]), mul(vec![b.clone(), c.clone()])]));
    let w = pow(w2.clone(), half.clone());
    let (ch, sh) = (call(Func::Cosh, vec![w.clone()]), mul(vec![call(Func::Sinh, vec![w.clone()]), pow(w, Term::int(-1))]));
    let size = one(&mid);
    let on = |sign: i64| mul(vec![size.clone(), add(vec![ch.clone(), mul(vec![Term::int(sign), half.clone(), gap.clone(), sh.clone()])])]);
    let off = |x: &Term| mul(vec![size.clone(), x.clone(), sh.clone()]);
    Ok(Answer { items: vec![on(1), off(b), off(c), on(-1)], notes: vec![differ(&w2, &Term::zero())] })
}

/// 有理数の行列の固有値の値（重複度つき）: (因数の番号, 値)。根号で表せない根も小数で
pub fn eigenvalues(e: &Eigen) -> Option<Vec<(usize, (f64, f64))>> {
    let mut out = Vec::new();
    for (k, g) in e.groups.iter().enumerate() {
        out.extend(roots(&g.factor)?.into_iter().map(|z| (k, z)));
    }
    Some(out)
}

/// 既約な（重なりの無い）多項式の根の小数の値。同伴行列の固有値から、ニュートン法で詰める
pub fn roots(f: &Poly) -> Option<Vec<(f64, f64)>> {
    let n = f.deg() as usize;
    if n == 1 {
        return Some(vec![(-(f.0[0].clone() / f.0[1].clone()).to_f64().value() + 0.0, 0.0)]);
    }
    let c: Vec<f64> = f.monic().0.iter().map(|q| q.to_f64().value()).collect();
    let items: Vec<(f64, f64)> = (0..n * n).map(|k| if k % n == n - 1 { (-c[k / n], 0.0) } else { (f64::from(u8::from(k / n == k % n + 1)), 0.0) }).collect();
    let reals = super::canonical::real_roots(f, None);
    let mut out = fieldnum::matrices::eigenvalues(n, &items)?;
    // 実数の根の数は正確に分かるので、虚部の小さい方から、その数だけ実数にする
    out.sort_by(|a, b| a.1.abs().total_cmp(&b.1.abs()));
    for (k, z) in out.iter_mut().enumerate() {
        if k < reals {
            z.1 = 0.0;
        }
        for _ in 0..3 {
            let (mut p, mut d) = ((0.0, 0.0), (0.0, 0.0));
            for x in c.iter().rev() {
                d = (d.0 * z.0 - d.1 * z.1 + p.0, d.0 * z.1 + d.1 * z.0 + p.1);
                p = (p.0 * z.0 - p.1 * z.1 + x, p.0 * z.1 + p.1 * z.0);
            }
            let s = d.0 * d.0 + d.1 * d.1;
            let step = ((p.0 * d.0 + p.1 * d.1) / s, (p.1 * d.0 - p.0 * d.1) / s);
            if step.0.is_finite() && step.1.is_finite() {
                *z = (z.0 - step.0, z.1 - step.1);
            }
        }
    }
    // 共役な組をちょうど共役に
    let mut kept: Vec<(f64, f64)> = out.iter().copied().filter(|z| z.1 == 0.0).collect();
    kept.extend(out.iter().filter(|z| z.1 > 0.0).flat_map(|z| [*z, (z.0, -z.1)]));
    (kept.len() == n).then_some(kept)
}

/// $A^k$ の、固有値 0 の細胞の大きさ（k がこれ以上のとき、文字 k の式が成り立つ）
pub fn nilpotent_size(e: &Eigen, budget: &Budget) -> usize {
    if e.groups.iter().all(|g| g.factor != Poly::x()) {
        return 0;
    }
    canon::nullities(&super::canonical::Ratios(budget), &Mat::new(e.n, e.n, e.a.iter().flatten().cloned().collect())).len()
}

/// 係数の符号が全部そろった 1 次式の並び $c_{m-1}A^{m-1}+\dots+c_0I$ の LaTeX（`name` は行列の名前）
pub fn in_matrix(p: &[Rat], name: &str) -> String {
    let mut out = String::new();
    for (k, c) in p.iter().enumerate().rev().filter(|(_, c)| !c.is_zero()) {
        let sign = num::sign(c) < 0;
        out.push_str(if sign { "-" } else if out.is_empty() { "" } else { "+" });
        let size = if sign { -c.clone() } else { c.clone() };
        if size != Rat::ONE {
            out.push_str(&super::latex::to_latex(&Term::Num(size), &Default::default()));
        }
        out.push_str(&match k {
            0 => "I".into(),
            1 => name.to_string(),
            _ => format!("{name}^{{{k}}}"),
        });
    }
    if out.is_empty() { "O".into() } else { out }
}

/// 最小多項式（低い次数から）
pub fn minimal(a: &[Vec<Rat>], budget: &Budget) -> Poly {
    let n = a.len();
    Poly(canon::minpoly(&super::canonical::Ratios(budget), &Mat::new(n, n, a.iter().flatten().cloned().collect())))
}

/// 重なりの無い因数だけか
pub fn squarefree(p: &Poly) -> bool {
    poly::gcd(p, &p.deriv()).deg() == 0
}
