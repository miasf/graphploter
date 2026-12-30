//! 複素数の座標の、多項式の等式と ≠ だけで決まる集合の包含 $\{z^2+w^2=1,\ w\ne0\}\subseteq\{z\ne1\}$ を、イデアルの計算で。
//!
//! 左にあって右に無い点の条件を「等式 $p_i=0$ と $q_j\ne0$ の組」に分ける。$t$ を新しい文字として、$p_i$ と $1-t\prod_jq_j$ の作るイデアルが 1 を含めば、
//! その組を満たす複素数の点は無い（ヒルベルトの零点定理。1 が入ることからは、係数の体によらず、共通の零点が無いことが出る）。
//! 全部の組に点が無ければ、包含は真。多項式でない条件は、外して（点を増やして）調べるので、真と言うのは変わらず正しい

use crate::eval::Params;
use crate::expand::set_def_written;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};

/// 条件 1 つ（式, 0 に等しいか）
type Literal = (Expr, bool);

/// 分ける組の数の目安
const MOST: usize = 64;

/// 「または」でつないだ、条件の組の並び。読めない条件は外す
fn cases(f: &Formula, negated: bool, depth: usize) -> Option<Vec<Vec<Literal>>> {
    if depth > 24 {
        return None;
    }
    let go = |f: &Formula, n: bool| cases(f, n, depth + 1);
    let both = |a: Vec<Vec<Literal>>, b: Vec<Vec<Literal>>| -> Option<Vec<Vec<Literal>>> {
        let out: Vec<Vec<Literal>> = a.iter().flat_map(|x| b.iter().map(move |y| [x.clone(), y.clone()].concat())).collect();
        (out.len() <= MOST).then_some(out)
    };
    let every = |v: &[Formula], n: bool| v.iter().try_fold(vec![Vec::new()], |a, f| both(a, go(f, n)?));
    let some = |v: &[Formula], n: bool| Some(v.iter().map(|f| go(f, n)).collect::<Option<Vec<_>>>()?.concat());
    let minus = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    let unread = || Some(vec![Vec::new()]);
    match f {
        Formula::True | Formula::False => Some(if (*f == Formula::True) != negated { vec![Vec::new()] } else { Vec::new() }),
        Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => {
            let own: Vec<Literal> = c.exprs.windows(2).map(|w| (minus(&w[0], &w[1]), !negated)).collect();
            Some(if negated { own.into_iter().map(|l| vec![l]).collect() } else { vec![own] })
        }
        Formula::Ne(a, b) => Some(vec![vec![(minus(a, b), negated)]]),
        Formula::Not(a) => go(a, !negated),
        Formula::And(v) => if negated { some(v, true) } else { every(v, false) },
        Formula::Or(v) => if negated { every(v, true) } else { some(v, false) },
        Formula::Implies(a, b) => {
            let (a, b) = (go(a, !negated)?, go(b, negated)?);
            if negated { both(a, b) } else { Some([a, b].concat()) }
        }
        // どの点も入る集合
        Formula::In(_, SetE::Numbers('ℂ')) => Some(if negated { Vec::new() } else { vec![Vec::new()] }),
        Formula::In(p, SetE::Product(v)) if v.iter().all(|s| *s == SetE::Numbers('ℂ')) && matches!(p, Expr::Tuple(p) if p.len() == v.len()) => Some(if negated { Vec::new() } else { vec![Vec::new()] }),
        Formula::In(p, s) => match opened(p, s) {
            Some(g) if g != *f => go(&g, negated),
            _ => unread(),
        },
        _ => unread(),
    }
}

/// 所属の条件（複素数の点のまま。座標に分けない）
fn opened(p: &Expr, s: &SetE) -> Option<Formula> {
    let bx = |s: &SetE| Some(Box::new(Formula::In(p.clone(), s.clone())));
    Some(match s {
        SetE::Named(n) => Formula::In(p.clone(), set_def_written(n)?),
        SetE::Union(a, b) => Formula::Or(vec![*bx(a)?, *bx(b)?]),
        SetE::Inter(a, b) => Formula::And(vec![*bx(a)?, *bx(b)?]),
        SetE::Diff(a, b) => Formula::And(vec![*bx(a)?, Formula::Not(bx(b)?)]),
        SetE::Complement(a) => Formula::Not(bx(a)?),
        SetE::Finite(v) => Formula::Or(v.iter().map(|q| equal(p, q)).collect::<Option<_>>()?),
        SetE::Builder { point, cond } => {
            let names = |e: &Expr| -> Option<Vec<String>> {
                let v = if let Expr::Tuple(v) = e { v.as_slice() } else { std::slice::from_ref(e) };
                v.iter().map(|e| if let Expr::Var(n) = e { Some(n.clone()) } else { None }).collect()
            };
            let (own, to) = (names(point)?, if let Expr::Tuple(v) = p { v.clone() } else { vec![p.clone()] });
            (own.len() == to.len()).then_some(())?;
            crate::logic::substitute(cond, &|v| own.iter().position(|n| n == v).map(|k| to[k].clone()))
        }
        _ => return None,
    })
}

fn equal(p: &Expr, q: &Expr) -> Option<Formula> {
    let one = |a: &Expr, b: &Expr| Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![Rel::Eq], pos: vec![0; 2] });
    match (p, q) {
        (Expr::Tuple(a), Expr::Tuple(b)) => (a.len() == b.len()).then(|| Formula::And(a.iter().zip(b).map(|(a, b)| one(a, b)).collect())),
        (Expr::Tuple(_), _) | (_, Expr::Tuple(_)) => None,
        (a, b) => Some(one(a, b)),
    }
}

/// $a\subseteq b$ と示せたか（示せなければ偽。「含まれない」とは言わない）
pub(super) fn covers(a: &SetE, b: &SetE, n: usize, params: &Params) -> bool {
    if !(1..=4).contains(&n) {
        return false;
    }
    let names: Vec<String> = (1..=n).map(|k| format!("ω′{k}")).collect();
    let point = Expr::Tuple(names.iter().map(|n| Expr::Var(n.clone())).collect());
    let gap = Formula::And(vec![Formula::In(point.clone(), a.clone()), Formula::Not(Box::new(Formula::In(point, b.clone())))]);
    let Some(all) = cases(&gap, false, 0) else { return false };
    // 虚数単位は j² + 1 = 0 の文字
    let (i, t) = ("j′", "t′");
    let letters: Vec<&str> = names.iter().map(String::as_str).chain([i, t]).collect();
    let open = |e: &Expr| -> Option<Expr> {
        let e = crate::expand::expand(e, params).ok()?;
        let e = e.rewrite(&|x| matches!(x, Expr::Const(Constant::I)).then(|| Expr::Var(i.into())));
        // 共役・絶対値などの残る条件は外す
        crate::groebner::polynomial(&e, &letters, params).then_some(e)
    };
    let two = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let var = |n: &str| Expr::Var(n.into());
    all.iter().all(|own| {
        let mut zero = vec![two(BinOp::Add, two(BinOp::Mul, var(i), var(i)), Expr::Num(1.0))];
        let mut product = Expr::Num(1.0);
        for (e, equal) in own {
            let Some(e) = open(e) else { continue };
            if *equal { zero.push(e) } else { product = two(BinOp::Mul, product, e) }
        }
        zero.push(two(BinOp::Sub, Expr::Num(1.0), two(BinOp::Mul, var(t), product)));
        crate::groebner::follows(&zero, &Expr::Num(1.0), &letters, params)
    })
}
