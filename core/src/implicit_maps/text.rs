//! 式・条件を、計算エンジンの文と LaTeX にする

use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::latex;
use crate::exact::term::Term;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 式を整理するときの仕事の量
const WORK: u64 = 200_000;

pub(super) fn num(v: f64) -> Expr {
    Expr::Num(v)
}

pub(super) fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

pub(super) fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

pub(super) fn chain(a: Expr, r: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { pos: vec![0; 2], exprs: vec![a, b], rels: vec![r] })
}

/// 厳密値の道で整理した式。`names` の文字は、`put` で書いた名前の文字のまま残す（スライダーも）
fn term(e: &Expr, names: &[String], params: &Params, put: &dyn Fn(&str) -> String) -> Option<Term> {
    let defs = crate::expand::current_defs();
    let e = rooted(e);
    let mut all = Vec::new();
    e.collect_vars(&mut all);
    let vars = all.into_iter().filter(|n| names.contains(n) || params.contains_key(n)).map(|n| (n.clone(), Term::Sym(put(&n)))).collect();
    crate::exact::with_work_limit(WORK, || {
        let t = Converter::new(&defs, params).term_with(vars, &e).ok()?;
        (!crate::exact::exhausted()).then_some(t)
    })
    .0
}

/// $\operatorname{sgn}(r)\lvert r\rvert^{1/k}$（`solve::isolate` の奇数乗の根）を、実数の k 乗根に
fn rooted(e: &Expr) -> Expr {
    e.rewrite(&|e| {
        let Expr::Bin(BinOp::Mul, a, b) = e else { return None };
        let (Expr::Call(Func::Sign, r), Expr::Bin(BinOp::Pow, c, k)) = (&**a, &**b) else { return None };
        let (Expr::Call(Func::Abs, s), Expr::Num(k)) = (&**c, &**k) else { return None };
        let n = (1.0 / k).round();
        (r == s && (n * k - 1.0).abs() < 1e-14 && n.rem_euclid(2.0) == 1.0).then(|| Expr::Call(Func::Surd, vec![rooted(&r[0]), num(n)]))
    })
}

/// 計算エンジンの文。整理できなければ、書いてあるまま
pub(super) fn engine(e: &Expr, names: &[String], params: &Params) -> Option<String> {
    term(e, names, params, &crate::views::written).map(|t| latex::to_engine(&t)).filter(|t| !t.contains('?')).or_else(|| plain(&rooted(e)))
}

/// 数どうしの計算を丸めずに（√20 を小数にしないで）展開した式
pub(super) fn open(e: &Expr, params: &Params) -> Result<Expr, String> {
    crate::diff::exactly(|| crate::expand::expand(e, params))
}

/// 数に決まる式の、画面の字（整数と小数はそのまま、ほかは LaTeX）
pub(super) fn shown(e: &Expr, params: &Params) -> String {
    let Some(t) = tex(e, &[], params) else { return crate::judge::text(e) };
    let plain = t.trim_start_matches('-').chars().all(|c| c.is_ascii_digit() || c == '.');
    if plain { t.replace('-', "−") } else { format!("${t}$") }
}

/// 画面に出す LaTeX
pub(super) fn tex(e: &Expr, names: &[String], params: &Params) -> Option<String> {
    term(e, names, params, &|n| n.to_string()).map(|t| latex::to_latex(&t, &latex::Style::default()))
}

/// どこでも値のある f の $\int_a^{u}f(t)\,dt$ を、原始関数の差 $P(u)-P(a)$ に（端が動く積分は、展開の段では近似の和になるため）
pub(super) fn integrated(e: &Expr, params: &Params) -> Expr {
    e.rewrite(&|e| {
        let Expr::Binder { op, var, args, body } = e else { return None };
        let ([lo, hi], true) = (args.as_slice(), op == "int") else { return None };
        let mut holes = Vec::new();
        let body = open(body, params).ok()?;
        super::real::domain(&body, params, &mut holes)?;
        if !holes.is_empty() {
            return None;
        }
        let mut names = Vec::new();
        body.collect_vars(&mut names);
        let f = term(&body, &names, params, &|n| n.to_string())?;
        let p = crate::exact::with_work_limit(WORK, || crate::exact::integrate::antiderivative(&f, var).ok().flatten()).0?;
        let p = crate::parser::parse(&latex::to_engine(&p)).ok()?;
        // 原始関数にも、値の無い所・跳びが無いこと
        let mut holes = Vec::new();
        super::real::domain(&p, params, &mut holes)?;
        let jumps = std::cell::Cell::new(false);
        let _ = p.rewrite(&|e| {
            if matches!(e, Expr::Call(Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Tan, _)) {
                jumps.set(true);
            }
            None
        });
        let at = |x: &Expr| p.substitute(&|n| (n == var).then(|| x.clone()));
        (holes.is_empty() && !jumps.get()).then(|| bin(BinOp::Sub, at(hi), at(lo)))
    })
}

/// 書いてあるままの、計算エンジンの文
pub(super) fn plain(e: &Expr) -> Option<String> {
    let list = |v: &[Expr]| v.iter().map(plain).collect::<Option<Vec<_>>>().map(|v| v.join(","));
    Some(match e {
        Expr::Num(v) if v.is_infinite() => if *v > 0.0 { "∞" } else { "-∞" }.into(),
        Expr::Num(v) if v.is_nan() => return None,
        Expr::Num(v) => format!("({v})"),
        Expr::Const(Constant::Pi) => "π".into(),
        Expr::Const(Constant::E) => "exp(1)".into(),
        Expr::Const(_) => return None,
        Expr::Var(v) => crate::views::written(v),
        Expr::Neg(a) => format!("(-{})", plain(a)?),
        Expr::Bin(op, a, b) => {
            let sign = match op {
                BinOp::Add => '+',
                BinOp::Sub => '-',
                BinOp::Mul => '*',
                BinOp::Div => '/',
                // 文字のすぐ後ろの `^(3)` は、3 階の導関数とも読める
                BinOp::Pow => {
                    let power = plain(b)?;
                    return Some(format!("(({})^{})", plain(a)?, if power.starts_with('(') { power } else { format!("({power})") }));
                }
            };
            format!("({}{sign}{})", plain(a)?, plain(b)?)
        }
        Expr::Call(f, args) => format!("{}({})", f.names().first()?, list(args)?),
        Expr::Apply { name, primes: 0, args } => format!("{}({})", crate::views::written(name), list(args)?),
        Expr::Tuple(v) => format!("({})", list(v)?),
        _ => return None,
    })
}

/// 条件の、計算エンジンの文（大小・等しい・かつ・または・区間と数の集合）
pub(super) fn formula(f: &Formula) -> Option<String> {
    let all = |v: &[Formula], by: &str| v.iter().map(|g| Some(format!("({})", formula(g)?))).collect::<Option<Vec<_>>>().map(|v| v.join(by));
    Some(match f {
        Formula::True => "0=0".into(),
        Formula::False => "0=1".into(),
        Formula::Chain(c) => {
            let mut out = plain(&c.exprs[0])?;
            for (r, e) in c.rels.iter().zip(&c.exprs[1..]) {
                out.push(match r {
                    Rel::Eq => '=',
                    Rel::Lt => '<',
                    Rel::Le => '≤',
                    Rel::Gt => '>',
                    Rel::Ge => '≥',
                });
                out.push_str(&plain(e)?);
            }
            out
        }
        Formula::Ne(a, b) => format!("{}≠{}", plain(a)?, plain(b)?),
        Formula::Not(a) => format!("¬({})", formula(a)?),
        Formula::And(v) => all(v, "∧")?,
        Formula::Or(v) => all(v, "∨")?,
        Formula::In(e, SetE::Numbers(c)) => format!("{}∈{c}", plain(e)?),
        _ => return None,
    })
}
