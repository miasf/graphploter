//! 二次形式の、制約つきの最大・最小（文書 37 の LN6）: レイリー商 $\sup_{x\ne0}\frac{x^{\mathsf T}Ax}{x^{\mathsf T}Bx}$・
//! $\max_{x^{\mathsf T}Bx=c}x^{\mathsf T}Ax$（$B$ は正定値。$\lVert x\rVert=1$ は $B=I$、$c=1$）・$x^{\mathsf T}Bx\le c$。
//!
//! 書き方は見ない。式を成分まで開いて、中身と条件が 2 次式だけでできているかを係数で決める。答えは $\det(A-\lambda B)=0$ の
//! いちばん大きい（小さい）根なので、向きを探さない。係数が有理数なら、根号の式も出す（[`exact`]）

use fieldnum::decompose::{self as core, Scalar, C};

use super::{kind_sizes, number, parts_of, put, Best, Conditions};
use crate::eval::Params;
use crate::exact::matrix::{inverse, mul_m, EMat};
use crate::exact::term::Term;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::relation::judge::Tri;
use crate::views::setmath::quadratic::form;
use crate::views::SetNum as Num;

/// 読めた形: $x^{\mathsf T}Ax+k$ を、$x^{\mathsf T}Bx=c$（か $\le c$）の上で
struct Form {
    n: usize,
    a: Vec<Num>,
    b: Vec<Num>,
    c: Num,
    k: Num,
    /// $\le c$（真なら端を含まない）
    solid: Option<bool>,
}

/// $a^{\mathsf T}$ の T（決めていないとき）を、転置の節に。T を動く文字と読まないように、条件と中身に先に使う
pub(super) fn turned(e: &Expr, params: &Params) -> Expr {
    if !e.uses_var("T") || params.contains_key("T") || crate::expand::is_defined("T") {
        return e.clone();
    }
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Pow, a, t) if matches!(&**t, Expr::Var(t) if t == "T") => Some(Expr::Op { op: "transpose".into(), args: vec![turned(a, params)] }),
        _ => None,
    })
}

/// 1 と比べる長さ $\lVert x\rVert-1$ は、2 乗して $x\cdot x-1$ に。(2 次の係数, 比べる数)
fn boundary(e: &Expr, names: &[String]) -> Option<(Vec<Num>, Num)> {
    let (left, right) = match e {
        Expr::Bin(BinOp::Sub, a, b) => (&**a, Some(&**b)),
        e => (e, None),
    };
    if let (Expr::Call(Func::Sqrt, v), Some(b)) = (left, right) {
        let ((q, k), (zero, r)) = (form(&v[0], names)?, form(b, names)?);
        return (zero.iter().all(Num::is_zero) && r.v > 0.0).then(|| (q, r.mul(&r).sub(&k)));
    }
    let (q, k) = form(e, names)?;
    Some((q, k.neg()))
}

fn read(point: &Expr, cond: &Formula, names: &[String], sizes: &[usize], params: &Params) -> Option<Form> {
    let parts = parts_of(names, sizes);
    let all = parts.concat();
    let n = all.len();
    if n < 2 {
        return None;
    }
    let mut c = Conditions::default();
    if !c.add(&cond.rewrite_exprs(&|e| Some(put(e, names, &parts))), params, 0).ok()? || !c.apart.is_empty() {
        return None;
    }
    let goal = number(&put(point, names, &parts), params).ok()?;
    let moves = |e: &Expr| all.iter().any(|v| e.uses_var(v));
    let some = |a: &[Num]| a.iter().any(|x| !x.is_zero());
    let out = match (&goal, c.zero.as_slice(), c.least.as_slice()) {
        (Expr::Bin(BinOp::Div, p, q), [], []) if moves(q) => {
            let ((a, s), (b, t)) = (form(p, &all)?, form(q, &all)?);
            if !s.is_zero() || !t.is_zero() {
                return None;
            }
            Form { n, a, b, c: Num::whole(1), k: Num::whole(0), solid: None }
        }
        (_, [edge], []) => {
            let (a, k) = form(&goal, &all)?;
            // 1 − ‖x‖ = 0 の向きでも
            let (b, r) = boundary(edge, &all).filter(|(b, _)| b[0].v > 0.0).or_else(|| boundary(&crate::diff::sub(Expr::Num(0.0), edge.clone()), &all)).or_else(|| flipped(edge, &all))?;
            Form { n, a, b, c: r, k, solid: None }
        }
        (_, [], [(edge, strict)]) => {
            // c − x·x ≥ 0
            let (a, k) = form(&goal, &all)?;
            let (b, r) = flipped(edge, &all)?;
            Form { n, a, b, c: r, k, solid: Some(*strict) }
        }
        _ => return None,
    };
    let positive = core::ldl(n, &out.b.iter().map(|x| C(x.v, 0.0)).collect::<Vec<_>>(), 1e-12).is_ok_and(|(_, d)| d.iter().all(|d| d.0 > 0.0));
    (some(&out.a) && positive && out.c.v > 0.0).then_some(out)
}

/// $c-x\cdot x$・$1-\lVert x\rVert$ の向きで書いた境目
fn flipped(e: &Expr, names: &[String]) -> Option<(Vec<Num>, Num)> {
    if let Expr::Bin(BinOp::Sub, a, b) = e {
        return boundary(&Expr::Bin(BinOp::Sub, b.clone(), a.clone()), names);
    }
    let (q, k) = form(e, names)?;
    Some((q.iter().map(Num::neg).collect(), k))
}

/// 上限（`up` でなければ下限）と、取る点
pub(super) fn best(point: &Expr, cond: &Formula, names: &[String], sizes: &[usize], params: &Params, up: bool) -> Option<Best> {
    let f = read(point, cond, names, sizes, params)?;
    let n = f.n;
    let real = |a: &[Num]| a.iter().map(|x| C(x.v, 0.0)).collect::<Vec<_>>();
    // B = LLᵀ、x = L⁻ᵀy と置くと、|y|² = c の上の yᵀ(L⁻¹AL⁻ᵀ)y
    let l = core::cholesky(n, &real(&f.b), 1e-12).ok()?;
    let lower = |v: &mut Vec<C>, back: bool| {
        for s in 0..n {
            let i = if back { n - 1 - s } else { s };
            let mut x = v[i];
            for j in if back { i + 1..n } else { 0..i } {
                x = x.sub(&(if back { l[j * n + i] } else { l[i * n + j] }).mul(&v[j]));
            }
            v[i] = x.div(&l[i * n + i]);
        }
    };
    let mut m = real(&f.a);
    for _ in 0..2 {
        let mut columns = core::columns(n, n, &m);
        columns.iter_mut().for_each(|c| lower(c, false));
        // 列の並びを行に置き直す（対称なので、2 回で両側から掛かる）
        m = columns.concat();
    }
    let (values, vectors) = core::hermitian_eigen(n, &m)?;
    let k = if up { 0 } else { n - 1 };
    let (lead, rest) = (values[k], if up { values[k] <= 0.0 } else { values[k] >= 0.0 });
    if f.solid.is_some() && rest {
        // 球の中では、原点がいちばん良い
        return Some(Best { value: f.k.v, attained: Tri::In, open: false, at: vec![0.0; n], exact: true });
    }
    let mut at: Vec<C> = (0..n).map(|i| vectors[i * n + k]).collect();
    lower(&mut at, true);
    let size = f.c.v.sqrt();
    let sign = if at.iter().find(|x| x.0.abs() > 1e-9).is_some_and(|x| x.0 < 0.0) { -size } else { size };
    let value = f.k.v + f.c.v * lead;
    Some(Best { value: super::snap(value), attained: if f.solid == Some(true) { Tri::Out } else { Tri::In }, open: false, at: at.iter().map(|x| x.0 * sign).collect(), exact: true })
}

/// 厳密値の道に渡す式: 係数が有理数で、固有値が 2 次までの方程式の根のとき。この形でなければ None
pub(crate) fn exact(op: &str, s: &SetE, params: &Params) -> Option<Expr> {
    let mut s = s.clone();
    for _ in 0..8 {
        match s {
            SetE::Named(n) => s = crate::expand::set_def(&n)?,
            SetE::Builder { point, cond } if !matches!(point, Expr::Tuple(_)) => {
                let point = turned(&point, params);
                let cond = cond.rewrite_exprs(&|e| Some(turned(e, params)));
                let f = kind_sizes(&point, &cond, params)?.into_iter().find_map(|(names, sizes)| read(&point, &cond, &names, &sizes, params))?;
                return f.exact(op);
            }
            _ => return None,
        }
    }
    None
}

impl Form {
    fn exact(&self, op: &str) -> Option<Expr> {
        let up = matches!(op, "supof" | "maxof");
        let term = |x: &Num| x.q.as_ref().map(|q| Term::Num(q.0.clone()));
        let grid = |a: &[Num]| a.iter().map(term).collect::<Option<Vec<_>>>().map(|a| EMat { rows: self.n, cols: self.n, a });
        let (a, b, c, k) = (grid(&self.a)?, grid(&self.b)?, term(&self.c)?, term(&self.k)?);
        // det(A − λB) = 0 の根は、B⁻¹A の固有値
        let m = mul_m(&inverse(&b).ok()?, &a).ok()?;
        let e = crate::exact::eigen::eigen(&m, self.n, &crate::exact::Budget::new(200_000)).ok()?;
        let near = |t: &Term| crate::exact::ball::value(t, 64).map_or(f64::NAN, |b| b.to_f64().0);
        let roots: Vec<Term> = crate::exact::eigen::spaces(&e)?.into_iter().map(|r| r.0).collect();
        let lead = roots.into_iter().max_by(|x, y| if up { near(x).total_cmp(&near(y)) } else { near(y).total_cmp(&near(x)) })?;
        let v = near(&lead);
        let value = if self.solid.is_some() && (if up { v <= 0.0 } else { v >= 0.0 }) {
            k
        } else {
            // 端を含まない球では、最大・最小は無い
            if self.solid == Some(true) && matches!(op, "maxof" | "minof") {
                return None;
            }
            k.add(&c.mul(&lead))
        };
        crate::parser::parse(&crate::exact::latex::to_engine(&value)).ok()
    }
}
