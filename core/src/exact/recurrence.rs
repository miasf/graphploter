//! 定数係数の線形漸化式の一般項（計画 `docs/plan-exact-areas.md` の DM2）。
//!
//! 行 `a_(n+d) = c_1 a_(n+d-1) + … + c_d a_(n) + g(n)` と、初項の行 `a_0 = …`（スライダーの `a0` など）から、$a_n$ の式を出す。
//!
//! 1. 右辺の $a$ の項を文字にして変換し、係数 $c_j$（有理数）と残り $g$ に分ける（$g$ は「多項式 × 有理数の等比」の和だけ）
//! 2. 特性多項式 $\chi(r) = r^d - c_1 r^{d-1} - \cdots - c_d$ に、$g$ を消す因数 $(r - b)^{k+1}$（$g$ の項 $n^k b^n$ ごと）を掛けた
//!    多項式 $P$ を、有理数の上で因数分解し、根を根号で出す（[`solve::irreducible_roots`]。4 次まで。複素数も）
//! 3. 一般項は $\sum c_{ij}\, n^j r_i^n$（$r_i$ は $P$ の根、$j$ は重なりまで）。係数は、漸化式から厳密に計算した最初の $\deg P$ 項に合わせる
//!    （特殊解を別に探さない: 特性方程式と未定係数法をまとめて 1 つの連立 1 次方程式にする）
//! 4. 共役な複素数の根の組は、$\rho^n(\alpha\cos n\theta + \beta\sin n\theta)$ の実数の形にする（初項と $g$ が実数のとき）
//! 5. 照らし合わせ: 漸化式から厳密に計算した項と、一般項の値を、初項から 30 項先まで比べる（高い精度のボールに 0 が入るか）

use super::latex;
use super::matrix::{self, EMat};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{add, call, mul, neg, pow, Term};
use super::{ball, solve, Budget, Outcome, Report, Stop};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};

/// 一般項の階数（特性多項式に $g$ の分を足した次数）の上限
const MAX_DEGREE: usize = 8;
/// 照らし合わせる項の数（初項から先）
const CHECK_TERMS: i64 = 30;
/// 一般項の中の文字の名前（変換の間だけ。答えでは添字の文字 `n` にする）
const M: &str = "#m";

fn nf(s: &str) -> Stop {
    Stop::NotFound(s.into())
}

/// 添字の式 `step·var + shift`（`expand.rs` の数列の添字と同じ読み方）
fn index_form(e: &Expr, var: &str) -> Option<(i64, i64)> {
    match e {
        Expr::Var(v) if v == var => Some((1, 0)),
        Expr::Num(n) if n.fract() == 0.0 && n.abs() <= 1e9 => Some((0, *n as i64)),
        Expr::Neg(a) => index_form(a, var).map(|(m, b)| (-m, -b)),
        Expr::Bin(op, a, b) => {
            let (am, ab) = index_form(a, var)?;
            let (bm, bb) = index_form(b, var)?;
            match op {
                BinOp::Add => Some((am + bm, ab + bb)),
                BinOp::Sub => Some((am - bm, ab - bb)),
                BinOp::Mul if am == 0 => Some((ab * bm, ab * bb)),
                BinOp::Mul if bm == 0 => Some((bb * am, bb * ab)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// 漸化式の行の形: 名前・添字の文字・左辺の添字のずれ（`a_(n+2)` なら 2）・右辺（$a$ の項を `#a1`・`#a2`… に置き換えたもの。`#aj` は $a_{m-j}$）・階数
struct Shape {
    name: String,
    var: String,
    shift: i64,
    rhs: Expr,
    order: usize,
}

fn shape(source: &str) -> Option<Shape> {
    if !source.contains('=') {
        return None;
    }
    let names = crate::expand::current_defs().names();
    let chains = crate::parser::parse_system_with(source, &names).ok()?;
    let [ch] = chains.as_slice() else { return None };
    if ch.exprs.len() != 2 || ch.rels != [Rel::Eq] {
        return None;
    }
    let Expr::Index { name, index } = &ch.exprs[0] else { return None };
    let mut vars = Vec::new();
    index.collect_vars(&mut vars);
    vars.dedup();
    let [var] = vars.as_slice() else { return None };
    if crate::equation::coord_index(var).is_some() {
        return None;
    }
    let (step, shift) = index_form(index, var)?;
    if step != 1 {
        return None;
    }
    // 右辺の a の項: 添字は var + s（s < shift）。ほかの数列・添字が式でないものは扱わない
    let mut bad = false;
    let mut order = 0usize;
    let mut check = |e: &Expr| {
        if let Expr::Index { name: n2, index: i2 } = e {
            match (n2 == name).then(|| index_form(i2, var)).flatten() {
                Some((1, s)) if s < shift => order = order.max((shift - s) as usize),
                _ => bad = true,
            }
        }
    };
    visit(&ch.exprs[1], &mut check);
    if bad || order == 0 {
        return None;
    }
    let rhs = ch.exprs[1].rewrite(&|e: &Expr| match e {
        Expr::Index { name: n2, index: i2 } if n2 == name => index_form(i2, var).map(|(_, s)| Expr::Var(format!("#a{}", shift - s))),
        _ => None,
    });
    Some(Shape { name: name.clone(), var: var.clone(), shift, rhs, order })
}

/// 式の木の節を全部たどる
fn visit(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    f(e);
    let mut kids: Vec<&Expr> = Vec::new();
    match e {
        Expr::Neg(a) => kids.push(a),
        Expr::Bin(_, a, b) => {
            kids.push(a);
            kids.push(b);
        }
        Expr::Call(_, args) | Expr::Tuple(args) | Expr::List(args, ..) => kids.extend(args.iter()),
        Expr::Index { index, .. } => kids.push(index),
        _ => {}
    }
    for k in kids {
        visit(k, f);
    }
}

/// $g(m)$ の項ごとの (等比の比 $b$, $m$ のべき $k$)。「多項式 × 有理数の等比」の和でなければ None
fn forcing_kinds(g: &Term) -> Option<Vec<(Rat, u32)>> {
    let terms = match g {
        Term::Add(v) => v.clone(),
        t if t.is_zero() => return Some(Vec::new()),
        t => vec![t.clone()],
    };
    let mut out = Vec::new();
    for t in terms {
        let factors = match &t {
            Term::Mul(v) => v.clone(),
            x => vec![x.clone()],
        };
        let mut b = Rat::ONE;
        let mut k = 0u32;
        for f in factors {
            if !contains_m(&f) {
                if !f.is_number() {
                    return None;
                }
                continue;
            }
            match &f {
                Term::Sym(s) if s == M => k += 1,
                Term::Pow(base, e) if **base == Term::Sym(M.into()) => {
                    let p = e.as_rat().and_then(num::as_int)?;
                    if p < Int::ZERO {
                        return None;
                    }
                    k += u32::try_from(&p).ok()?;
                }
                Term::Pow(base, e) => {
                    // 底は有理数、指数は m の 1 次式（係数は整数）
                    let q = base.as_rat()?.clone();
                    let ep = poly::to_poly(e, M)?;
                    if ep.deg() != 1 {
                        return None;
                    }
                    let step = num::as_int(&ep.0[1])?;
                    let s = i64::try_from(&step).ok()?;
                    if s.unsigned_abs() > 64 {
                        return None;
                    }
                    let mut r = Rat::ONE;
                    for _ in 0..s.unsigned_abs() {
                        r *= &q;
                    }
                    if s < 0 {
                        r = Rat::ONE / r;
                    }
                    b *= r;
                }
                _ => return None,
            }
        }
        if b.is_zero() {
            return None;
        }
        out.push((b, k));
    }
    Some(out)
}

fn contains_m(t: &Term) -> bool {
    match t {
        Term::Sym(s) => s == M,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(contains_m),
        Term::Pow(a, b) => contains_m(a) || contains_m(b),
        _ => false,
    }
}

/// 漸化式の行なら、一般項の答え（漸化式の行でなければ None）
pub fn report(source: &str, params: &Params, work: u64) -> Option<Report> {
    let sh = shape(source)?;
    let (r, used) = super::with_work_limit(work, || general_term(&sh, params, work));
    let mut rep = match r {
        Ok(rep) => rep,
        Err(Stop::NotFound(s)) => Report { equation: true, ..Report::new(Outcome::NotFound(s)) },
        Err(Stop::NotExist(s)) => Report { equation: true, ..Report::new(Outcome::NotExist(s)) },
        Err(Stop::TimeUp) => Report { equation: true, ..Report::new(Outcome::NotFound("時間切れ".into())) },
    };
    rep.work = used;
    Some(rep)
}

fn general_term(sh: &Shape, params: &Params, work: u64) -> Result<Report, Stop> {
    let defs = crate::expand::current_defs();
    let mut c = super::convert::Converter::new(&defs, params);
    let budget = Budget::new(work);
    let d = sh.order;
    // 右辺: a_(m−j) を文字 #aj、添字の文字 n を m − shift にして変換する
    let mut binds: Vec<(String, Term)> = (1..=d).map(|j| (format!("#a{j}"), Term::Sym(format!("#a{j}")))).collect();
    binds.push((sh.var.clone(), add(vec![Term::Sym(M.into()), Term::int(-sh.shift)])));
    let rhs = c.term_with(binds, &sh.rhs)?;
    // 係数 c_j（有理数）と残り g(m)
    let mut coeffs = Vec::new();
    let mut g = rhs.clone();
    for j in 1..=d {
        let s = format!("#a{j}");
        let cj = super::diff::diff(&rhs, &s)?;
        let q = cj.as_rat().ok_or_else(|| nf("係数が定数の線形の漸化式ではありません"))?.clone();
        coeffs.push(q);
        g = super::diff::subst(&g, &s, &Term::zero());
    }
    if coeffs[d - 1].is_zero() {
        return Err(nf("最も番号の小さい項の係数が 0 の漸化式はまだ扱いません"));
    }
    let kinds = forcing_kinds(&g).ok_or_else(|| nf("右辺の a 以外の部分が「多項式 × 等比」の和ではありません"))?;
    // 特性多項式 χ(r) = r^d − c_1 r^{d−1} − … − c_d と、g を消す因数
    let mut chi = vec![Rat::ZERO; d + 1];
    chi[d] = Rat::ONE;
    for (j, cj) in coeffs.iter().enumerate() {
        chi[d - 1 - j] = -cj.clone();
    }
    let mut p = Poly::new(chi);
    let mut extra: Vec<(Rat, u32)> = Vec::new();
    for (b, k) in kinds {
        match extra.iter_mut().find(|(x, _)| *x == b) {
            Some(e) => e.1 = e.1.max(k),
            None => extra.push((b, k)),
        }
    }
    for (b, k) in &extra {
        p = p.mul(&Poly::new(vec![-b.clone(), Rat::ONE]).pow(k + 1));
    }
    let big_d = p.deg() as usize;
    if big_d > MAX_DEGREE {
        return Err(nf("漸化式の階数が大きすぎます"));
    }
    // 初項: スライダーの a0, a1, …（いちばん小さい k から d 個続くもの）
    let k0 = (-20..=50)
        .find(|k| (0..d as i64).all(|j| params.contains_key(&format!("{}{}", sh.name, k + j))))
        .ok_or_else(|| nf("初項（a_0 = … の行）が足りません"))?;
    for k in k0 + d as i64..k0 + d as i64 + big_d as i64 + CHECK_TERMS {
        if params.contains_key(&format!("{}{k}", sh.name)) {
            return Err(nf("漸化式の途中の項が別の行で決められています"));
        }
    }
    let mut a: Vec<Term> = Vec::new();
    for j in 0..d as i64 {
        a.push(c.term(&Expr::Var(format!("{}{}", sh.name, k0 + j)))?);
    }
    // 漸化式から厳密に項を計算する（係数を決める分と、照らし合わせの分）
    let total = big_d.max(d) + CHECK_TERMS as usize;
    while a.len() < total {
        let m = k0 + a.len() as i64;
        let mut v = super::diff::subst(&g, M, &Term::int(m));
        for (j, cj) in coeffs.iter().enumerate() {
            v = add(vec![v, mul(vec![Term::Num(cj.clone()), a[a.len() - 1 - j].clone()])]);
        }
        if !v.is_number() || super::exhausted() {
            return Err(Stop::TimeUp);
        }
        a.push(v);
    }
    // P の根（重なりつき）
    let fac = poly::factor(&p, &budget);
    if !fac.complete {
        return Err(Stop::TimeUp);
    }
    let mut roots: Vec<(Term, u32)> = Vec::new();
    for (f, k) in &fac.factors {
        let rs = solve::irreducible_roots(f, &budget)?.ok_or_else(|| nf("特性方程式の根を根号で表せません"))?;
        for r in rs {
            roots.push((r, *k));
        }
    }
    // 基底 n^j r^n と、最初の big_d 項に合わせた係数
    let basis: Vec<(Term, u32)> = roots.iter().flat_map(|(r, k)| (0..*k).map(move |j| (r.clone(), j))).collect();
    if basis.len() != big_d {
        return Err(nf("内部エラー: 根の数が次数と合いません"));
    }
    let at = |r: &Term, j: u32, m: i64| mul(vec![pow(Term::int(m), Term::int(j as i64)), pow(r.clone(), Term::int(m))]);
    let mut entries = Vec::new();
    for i in 0..big_d {
        for (r, j) in &basis {
            entries.push(at(r, *j, k0 + i as i64));
        }
    }
    let inv = matrix::inverse(&EMat { rows: big_d, cols: big_d, a: entries })?;
    let rhs_vec = EMat { rows: big_d, cols: 1, a: a[..big_d].to_vec() };
    let sol = matrix::mul_m(&inv, &rhs_vec)?;
    // 一般項（共役な複素数の根の組は実数の形に）
    let n = Term::Sym(sh.var.clone());
    let real_data = a.iter().all(|t| ball::value(t, 64).is_ok_and(|b| b.is_real()));
    let mut parts = Vec::new();
    for ((r, j), cf) in basis.iter().zip(&sol.a) {
        if cf.is_zero() {
            continue;
        }
        let nj = pow(n.clone(), Term::int(*j as i64));
        let rb = ball::value(r, 64).map_err(|_| nf("根の値を計算できません"))?;
        let im = rb.to_f64().1;
        if real_data && im.abs() > 1e-12 {
            if im < 0.0 {
                continue; // 共役の相手（虚部が正の根）の側でまとめる
            }
            let (cre, cim) = super::term::re_im(cf).ok_or_else(|| nf("係数の実部と虚部に分けられません"))?;
            let rho = call(Func::Abs, vec![r.clone()]);
            let theta = call(Func::Arg, vec![r.clone()]);
            let nt = mul(vec![n.clone(), theta]);
            let osc = add(vec![mul(vec![Term::int(2), cre, call(Func::Cos, vec![nt.clone()])]), mul(vec![Term::int(-2), cim, call(Func::Sin, vec![nt])])]);
            parts.push(mul(vec![nj, pow(rho, n.clone()), osc]));
        } else {
            parts.push(mul(vec![cf.clone(), nj, pow(r.clone(), n.clone())]));
        }
    }
    let formula = add(parts);
    // 照らし合わせ: 漸化式の項と一般項の値（初項から 30 項先まで）
    for (i, v) in a.iter().enumerate() {
        let m = k0 + i as i64;
        let f = super::diff::subst(&formula, &sh.var, &Term::int(m));
        let diff = add(vec![f, neg(v.clone())]);
        let b = ball::value(&diff, 256).map_err(|_| nf("一般項の値を確かめられません"))?;
        let scale = ball::value(v, 64).map(|x| x.to_f64()).unwrap_or((1.0, 0.0));
        let tol = 1e-30 * (1.0 + scale.0.hypot(scale.1));
        let (re, imv) = b.to_f64();
        if !b.contains_zero() && re.hypot(imv) > tol {
            let mut rep = Report { equation: true, ..Report::new(Outcome::Rejected(format!("一般項が {} 項目で漸化式と合いません", m))) };
            rep.rules.push("照らし合わせで食い違った");
            return Ok(rep);
        }
    }
    let st = latex::Style { decimal: c.decimal, input: false };
    let head = format!("{}_{{{}}}", sh.name, sh.var);
    let mut rep = Report { decimal: c.decimal, uses_ln: c.uses_ln, equation: true, ..Report::new(Outcome::NotFound(String::new())) };
    rep.latex = format!("{head}={}", latex::to_latex(&formula, &st));
    rep.input_latex = rep.latex.clone();
    rep.engine = latex::to_engine(&formula);
    rep.rules.push("特性方程式の根と、初項から計算した項で係数を決めた（未定係数法をまとめて）");
    rep.rules.push("漸化式から計算した 30 項と一般項の値を照らし合わせた");
    rep.outcome = Outcome::Found(formula);
    Ok(rep)
}
