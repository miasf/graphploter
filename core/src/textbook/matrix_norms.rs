//! 決めていない行列のノルムと条件数: $\|AB\|\le\|A\|\|B\|$・$\|A+B\|\le\|A\|+\|B\|$・$\|A\|\|A^{-1}\|\ge1$・$\|Ax\|\le\|A\|\|x\|$・
//! $\kappa(A)=\|A\|\|A^{-1}\|$ の下の $\kappa(cA)=\kappa(A)$。
//!
//! ノルムは、ベクトルのノルムから決まる作用素ノルム（$\|I\|=1$、$\|AB\|\le\|A\|\|B\|$）。
//! 真: 小さい側の上からの見積もり（三角不等式・劣乗法性）が、$\|A\|,\|A^{-1}\|,\|x\|,|c|$ の式として大きい側を越えないとき。
//! 偽: 2 次の行列を入れた反例（ユークリッドのノルム）があるとき

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::open_letters::inlined;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::textbook::chance::poly::{Frac, Poly};
use crate::views::set_of_sets::outside;

#[derive(Clone, Copy, Debug)]
enum Value {
    Number(f64),
    Vector([f64; 2]),
    Matrix([f64; 4]),
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Number,
    Vector,
    Matrix,
}

/// 文字の種類
fn kind(n: &str) -> Option<Kind> {
    if n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) {
        return Some(Kind::Matrix);
    }
    match n {
        "x" | "y" | "z" | "u" | "v" | "w" | "b" => Some(Kind::Vector),
        "a" | "c" | "k" | "t" | "s" | "lambda" | "mu" | "alpha" | "beta" => Some(Kind::Number),
        _ => n.starts_with("vec_").then_some(Kind::Vector),
    }
}

fn norm(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Op { op, args } if op == "norm" => args.first().filter(|_| args.len() == 1),
        _ => None,
    }
}

/// 転置の印の付いた累乗か、整数の肩
enum Power {
    Turned,
    Whole(i64),
}

fn power(k: &Expr) -> Option<Power> {
    Some(match k {
        Expr::Var(t) if t == "T" => Power::Turned,
        Expr::Num(v) if v.fract() == 0.0 && v.abs() <= 6.0 => Power::Whole(*v as i64),
        Expr::Neg(k) => if let Power::Whole(k) = power(k)? { Power::Whole(-k) } else { return None },
        _ => return None,
    })
}

fn kind_of(e: &Expr) -> Option<Kind> {
    if norm(e).is_some() {
        return Some(Kind::Number);
    }
    match e {
        Expr::Num(_) | Expr::Call(Func::Abs, _) => Some(Kind::Number),
        Expr::Var(n) => kind(n),
        Expr::Neg(a) => kind_of(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => kind_of(a).filter(|k| Some(*k) == kind_of(b)),
        Expr::Bin(BinOp::Mul, a, b) => match (kind_of(a)?, kind_of(b)?) {
            (Kind::Number, k) | (k, Kind::Number) => Some(k),
            (Kind::Matrix, k) => Some(k),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => kind_of(a).filter(|_| kind_of(b) == Some(Kind::Number)),
        Expr::Bin(BinOp::Pow, a, k) => match (kind_of(a)?, power(k)?) {
            (Kind::Matrix, _) => Some(Kind::Matrix),
            (Kind::Number, Power::Whole(_)) => Some(Kind::Number),
            _ => None,
        },
        _ => None,
    }
}

fn mat(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [a[0] * b[0] + a[1] * b[2], a[0] * b[1] + a[1] * b[3], a[2] * b[0] + a[3] * b[2], a[2] * b[1] + a[3] * b[3]]
}

fn size(v: Value) -> f64 {
    match v {
        Value::Number(x) => x.abs(),
        Value::Vector([x, y]) => x.hypot(y),
        // 最大の特異値
        Value::Matrix([a, b, c, d]) => {
            let (s, t) = (a * a + b * b + c * c + d * d, a * d - b * c);
            (f64::midpoint(s, (s * s - 4.0 * t * t).max(0.0).sqrt())).sqrt()
        }
    }
}

fn value(e: &Expr, at: &dyn Fn(&str) -> Option<Value>) -> Option<Value> {
    use Value::{Matrix, Number, Vector};
    if let Some(a) = norm(e) {
        return Some(Number(size(value(a, at)?)));
    }
    Some(match e {
        Expr::Num(v) => Number(*v),
        Expr::Call(Func::Abs, v) => if let Number(x) = value(v.first()?, at)? { Number(x.abs()) } else { return None },
        Expr::Var(n) => at(n)?,
        Expr::Neg(a) => value(&Expr::Bin(BinOp::Mul, Box::new(Expr::Num(-1.0)), a.clone()), at)?,
        Expr::Bin(BinOp::Pow, a, k) => match (value(a, at)?, power(k)?) {
            (Matrix([a, b, c, d]), Power::Turned) => Matrix([a, c, b, d]),
            (Matrix(m), Power::Whole(k)) => {
                let [a, b, c, d] = m;
                let det = a * d - b * c;
                let base = if k < 0 {
                    (det.abs() > 1e-9).then_some([d / det, -b / det, -c / det, a / det])?
                } else {
                    m
                };
                Matrix((0..k.abs()).fold([1.0, 0.0, 0.0, 1.0], |s, _| mat(s, base)))
            }
            (Number(x), Power::Whole(k)) => Number(x.powi(k as i32)),
            _ => return None,
        },
        Expr::Bin(op, a, b) => match (op, value(a, at)?, value(b, at)?) {
            (BinOp::Add, Number(x), Number(y)) => Number(x + y),
            (BinOp::Sub, Number(x), Number(y)) => Number(x - y),
            (BinOp::Div, Number(x), Number(y)) => Number(x / y),
            (BinOp::Add, Vector(x), Vector(y)) => Vector([x[0] + y[0], x[1] + y[1]]),
            (BinOp::Sub, Vector(x), Vector(y)) => Vector([x[0] - y[0], x[1] - y[1]]),
            (BinOp::Add, Matrix(x), Matrix(y)) => Matrix(std::array::from_fn(|k| x[k] + y[k])),
            (BinOp::Sub, Matrix(x), Matrix(y)) => Matrix(std::array::from_fn(|k| x[k] - y[k])),
            (BinOp::Mul, Number(x), Number(y)) => Number(x * y),
            (BinOp::Mul, Number(k), Vector(x)) | (BinOp::Mul, Vector(x), Number(k)) => Vector(x.map(|v| v * k)),
            (BinOp::Mul, Number(k), Matrix(x)) | (BinOp::Mul, Matrix(x), Number(k)) => Matrix(x.map(|v| v * k)),
            (BinOp::Div, Vector(x), Number(k)) => Vector(x.map(|v| v / k)),
            (BinOp::Div, Matrix(x), Number(k)) => Matrix(x.map(|v| v / k)),
            (BinOp::Mul, Matrix(m), Matrix(n)) => Matrix(mat(m, n)),
            (BinOp::Mul, Matrix(m), Vector(x)) => Vector([m[0] * x[0] + m[1] * x[1], m[2] * x[0] + m[3] * x[1]]),
            _ => return None,
        },
        _ => return None,
    })
}

/// 積・逆・数の倍を開いた、ノルムの上からの見積もり。`exact` なら、等しいと分かるときだけ
fn bound(e: &Expr, exact: bool) -> Option<Frac> {
    let one = || Frac::of(Poly::num(Rat::ONE));
    let go = |e: &Expr| bound(e, exact);
    Some(match e {
        Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(v.abs())?)),
        Expr::Var(n) if n == "I" => one(),
        Expr::Var(n) => Frac::of(Poly::var(&format!("|{n}|"))),
        Expr::Neg(a) => go(a)?,
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            (!exact).then_some(())?;
            go(a)?.add(&go(b)?)?
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let numbers = [a, b].iter().any(|x| kind_of(x) == Some(Kind::Number));
            (!exact || numbers).then_some(())?;
            go(a)?.mul(&go(b)?)?
        }
        Expr::Bin(BinOp::Div, a, b) => go(a)?.div(&bound(b, true)?)?,
        Expr::Bin(BinOp::Pow, a, k) => match power(k)? {
            // ユークリッドのノルムに限らない行は、転置を別の文字に
            Power::Turned => if let Expr::Var(n) = &**a { Frac::of(Poly::var(&format!("|{n}ᵀ|"))) } else { return None },
            Power::Whole(k) if kind_of(a) == Some(Kind::Number) => {
                let p = bound(a, true)?.pow(u32::try_from(k.unsigned_abs()).ok()?)?;
                if k < 0 { one().div(&p)? } else { p }
            }
            Power::Whole(0) => one(),
            Power::Whole(1) => go(a)?,
            Power::Whole(k) if k > 1 => {
                (!exact).then_some(())?;
                go(a)?.pow(u32::try_from(k).ok()?)?
            }
            Power::Whole(-1) => inverse(a, exact)?,
            _ => return None,
        },
        e => number(e, exact)?,
    })
}

fn inverse(a: &Expr, exact: bool) -> Option<Frac> {
    Some(match a {
        Expr::Var(n) if n == "I" => Frac::of(Poly::num(Rat::ONE)),
        Expr::Var(n) => Frac::of(Poly::var(&format!("|{n}⁻¹|"))),
        Expr::Neg(a) => inverse(a, exact)?,
        Expr::Bin(BinOp::Pow, a, k) if matches!(power(k), Some(Power::Whole(-1))) => bound(a, exact)?,
        Expr::Bin(BinOp::Mul, a, b) => match (kind_of(a)?, kind_of(b)?) {
            (Kind::Number, _) => inverse(b, exact)?.div(&bound(a, true)?)?,
            (_, Kind::Number) => inverse(a, exact)?.div(&bound(b, true)?)?,
            _ => {
                (!exact).then_some(())?;
                inverse(a, exact)?.mul(&inverse(b, exact)?)?
            }
        },
        _ => return None,
    })
}

/// 数の式（ノルムの四則）の上からの見積もり
fn number(e: &Expr, exact: bool) -> Option<Frac> {
    if let Some(a) = norm(e) {
        return bound(a, exact);
    }
    let go = |e: &Expr| number(e, exact);
    Some(match e {
        Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(*v)?)),
        Expr::Call(Func::Abs, v) => bound(v.first()?, true)?,
        Expr::Bin(BinOp::Add, a, b) => go(a)?.add(&go(b)?)?,
        Expr::Bin(BinOp::Sub, a, b) => {
            exact.then_some(())?;
            go(a)?.sub(&go(b)?)?
        }
        Expr::Bin(BinOp::Mul, a, b) => go(a)?.mul(&go(b)?)?,
        Expr::Bin(BinOp::Div, a, b) => go(a)?.div(&number(b, true)?)?,
        Expr::Bin(BinOp::Pow, a, k) => {
            let Power::Whole(k) = power(k)? else { return None };
            (k >= 0).then_some(())?;
            go(a)?.pow(u32::try_from(k).ok()?)?
        }
        _ => return None,
    })
}

/// 分母の 1 つの項を払って、係数がどれも 0 以上か。$\|A\|\|A^{-1}\|\ge1$ も使う
fn not_less(big: &Frac, small: &Frac) -> bool {
    let Some(gap) = big.sub(small) else { return false };
    if gap.1 .0.len() != 1 || gap.1 .0.values().any(|c| *c < Rat::ZERO) {
        return false;
    }
    if gap.0 .0.values().all(|c| *c >= Rat::ZERO) {
        return true;
    }
    // $\|A\|\|A^{-1}\|$ を $1+s$（$s\ge0$）に
    let names = gap.0.letters();
    names.iter().filter_map(|n| n.strip_suffix("⁻¹|").map(|m| (n.clone(), format!("{m}|")))).any(|(inv, own)| {
        let mut out = Poly::num(Rat::ZERO);
        for (key, c) in &gap.0 .0 {
            let (i, j) = (key.get(&inv).copied().unwrap_or(0), key.get(&own).copied().unwrap_or(0));
            if i != j {
                return false;
            }
            let rest: BTreeMap<String, u32> = key.iter().filter(|(n, _)| **n != inv && **n != own).map(|(n, k)| (n.clone(), *k)).collect_tree();
            let grown = (0..i).try_fold(Poly([(rest, c.clone())].into()), |p, _| p.mul(&Poly::var("s").add(&Poly::num(Rat::ONE))));
            let Some(grown) = grown else { return false };
            out = out.add(&grown);
        }
        out.0.values().all(|c| *c >= Rat::ZERO)
    })
}

/// 三角不等式 $\|P\|\le\sum\|Q_j\|$（$P=\sum\pm Q_j$）。引いた項は移す
fn triangle(big: &Expr, small: &Expr, test: &[BTreeMap<String, Value>]) -> bool {
    fn terms<'a>(e: &'a Expr, minus: bool, out: &mut Vec<(&'a Expr, bool)>) -> Option<()> {
        match e {
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                terms(a, minus, out)?;
                terms(b, minus != (*op == BinOp::Sub), out)
            }
            e => {
                out.push((norm(e)?, minus));
                Some(())
            }
        }
    }
    let (mut p, mut q) = (Vec::new(), Vec::new());
    if terms(big, false, &mut q).is_none() || terms(small, false, &mut p).is_none() {
        return false;
    }
    let left: Vec<&Expr> = p.iter().filter(|x| !x.1).chain(q.iter().filter(|x| x.1)).map(|x| x.0).collect();
    let right: Vec<&Expr> = q.iter().filter(|x| !x.1).chain(p.iter().filter(|x| x.1)).map(|x| x.0).collect();
    let [one] = left.as_slice() else { return false };
    if right.len() > 5 {
        return false;
    }
    let list = |v: Value| match v {
        Value::Number(x) => vec![x],
        Value::Vector(x) => x.to_vec(),
        Value::Matrix(x) => x.to_vec(),
    };
    // 1 次式の等式なので、ばらばらの値 4 組で合えば等しい
    (0..1u32 << right.len()).any(|signs| {
        test.iter().take(6).all(|at| {
            let read = |e: &Expr| value(e, &|n| at.get(n).copied()).map(list);
            let Some(mut rest) = read(one) else { return false };
            for (k, e) in right.iter().enumerate() {
                let Some(v) = read(e).filter(|v| v.len() == rest.len()) else { return false };
                rest.iter_mut().zip(v).for_each(|(a, b)| *a -= if signs >> k & 1 == 1 { -b } else { b });
            }
            rest.iter().all(|x| x.abs() < 1e-9)
        })
    })
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("@norm(") && !sheet.others.iter().any(|l| l.contains("@norm(")) || t.contains(['⦃', '⟦', '[', ';', '⇒', '⇔', '∈', '∧', '∨', '_']) || ["@forall", "@exists", "diff(", "@grad"].iter().any(|w| t.contains(w)) {
        return None;
    }
    let cuts = outside(t, |c| "=<>≤≥≠≈∼,".contains(c));
    let (at, end, sign) = match cuts.as_slice() {
        [(k, c @ ('=' | '<' | '>' | '≤' | '≥'))] => (*k, k + c.len_utf8(), *c),
        [(k, c @ ('<' | '>')), (j, '=')] if *j == k + 1 => (*k, k + 2, if *c == '<' { '≤' } else { '≥' }),
        _ => return None,
    };
    let names: Vec<String> = sheet.functions().keys().cloned().collect();
    let side = |x: &str| inlined(&crate::parser::parse_with(x, &names).ok()?, sheet, None);
    // $\kappa(A)=\|A\|\|A^{-1}\|$ の行は定義
    if crate::parser::definition_head(t).is_some_and(|(n, args)| sheet.functions().get(&n).is_some_and(|f| f.0 == args)) {
        return None;
    }
    let (mut l, mut r) = (side(t[..at].trim())?, side(t[end..].trim())?);
    // $Ax=b$ の行の b は Ax
    let mut read = Vec::new();
    for row in sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t && crate::parser::definition_head(l).is_none()) {
        let Some((a, b)) = row.split_once('=').filter(|(_, b)| !b.contains(['=', '⟦', '@', '⦃'])) else { continue };
        let (Ok(a), Ok(b)) = (crate::parser::parse(a), crate::parser::parse(b)) else { continue };
        let (n, by) = match (&a, &b) {
            (e, Expr::Var(n)) | (Expr::Var(n), e) if kind(n) == Some(Kind::Vector) && !e.uses_var(n) && kind_of(e) == Some(Kind::Vector) => (n.clone(), e.clone()),
            _ => continue,
        };
        let put = |e: &Expr| e.substitute(&|v| (v == n).then(|| by.clone()));
        (l, r) = (put(&l), put(&r));
        read.push(row.to_string());
    }
    let mut free = Vec::new();
    l.collect_vars(&mut free);
    r.collect_vars(&mut free);
    free.retain(|n| n != "T");
    // 行列の文字が 1 つはあり、どれも決めていない
    let settled = |n: &String| n != "I" && (sheet.params.contains_key(n) || sheet.others.iter().any(|l| l.trim() != t && !read.iter().any(|r| r == l.trim()) && crate::derivatives::decides(l, n)) || sheet.others.iter().any(|l| l.split_once('∈').is_some_and(|(h, _)| h.split(',').any(|m| m.trim() == n))));
    if !free.iter().any(|n| kind(n) == Some(Kind::Matrix)) || free.len() > 5 || free.iter().any(|n| settled(n) || kind(n).is_none()) {
        return None;
    }
    (kind_of(&l)? == Kind::Number && kind_of(&r)? == Kind::Number).then_some(())?;
    // 小さい整数の成分
    const SETS: [[f64; 4]; 7] = [[1.0, 2.0, 0.0, 1.0], [2.0, 0.0, 0.0, 1.0], [0.0, 1.0, -1.0, 1.0], [1.0, 1.0, 1.0, 2.0], [3.0, 1.0, 1.0, 1.0], [1.0, -1.0, 2.0, 1.0], [0.0, 2.0, 1.0, 0.0]];
    let tests: Vec<BTreeMap<String, Value>> = (0..28usize)
        .map(|turn| {
            free.iter()
                .enumerate()
                .filter_map(|(k, n)| {
                    let row = SETS[(turn + k * (1 + turn / 7)) % 7];
                    Some((n.clone(), match kind(n)? {
                        Kind::Matrix if n == "I" => Value::Matrix([1.0, 0.0, 0.0, 1.0]),
                        Kind::Matrix => Value::Matrix(row),
                        Kind::Vector => Value::Vector([[1.0, 0.0], [0.0, 1.0], [1.0, 1.0], [2.0, -1.0]][(turn + k) % 4]),
                        Kind::Number => Value::Number([2.0, -1.0, 0.5, -3.0][(turn + k) % 4]),
                    }))
                })
                .collect_tree()
        })
        .collect();
    let (small, big) = if matches!(sign, '≥' | '>') { (&r, &l) } else { (&l, &r) };
    let strict = matches!(sign, '<' | '>');
    let shown: Vec<String> = free.iter().filter(|n| *n != "I").map(|n| crate::expand::screen_name(n)).collect();
    notes.push(format!("{} は、大きさの合うどの行列（小文字はベクトルか数）でもと読みました。‖・‖ は作用素ノルムです", shown.join("・")));
    let done = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    // $\|A\|<1$・$\|A\|=1$ は条件なので、偽と言わない
    let bare = |e: &Expr| { let mut v = Vec::new(); e.collect_vars(&mut v); v.is_empty() };
    // $Ax=b$ のように、同じ文字の条件の行があるときも（読んでいないので、反例は条件を満たすとは限らない）
    let about = |l: &str| !outside(l, |c| "=<>≤≥≠".contains(c)).is_empty() && crate::parser::definition_head(l).is_none() && crate::generic::Scan::new(l).is_some_and(|s| s.names().iter().any(|n| free.contains(n)));
    // $\|P-A\|=\|P-B\|$ のように、片側に無い文字のある等式も条件
    let letters = |e: &Expr| { let mut v = Vec::new(); e.collect_vars(&mut v); v.retain(|n| n != "T" && n != "I"); v.sort(); v.dedup(); v };
    let condition = bare(&l) || bare(&r) || sign == '=' && letters(&l) != letters(&r) || sheet.others.iter().map(|l| l.trim()).any(|l| l != t && !read.iter().any(|r| r == l) && about(l));
    for at in &tests {
        let read = |e: &Expr| match value(e, &|n| at.get(n).copied()) {
            Some(Value::Number(v)) if v.is_finite() => Some(v),
            _ => None,
        };
        let (Some(a), Some(b)) = (read(small), read(big)) else { continue };
        let gap = 1e-7 * (1.0 + a.abs() + b.abs());
        if if sign == '=' { (a - b).abs() > gap } else { a - b > gap || strict && (a - b).abs() < 1e-12 } {
            if condition {
                return None;
            }
            let with: Vec<String> = free
                .iter()
                .filter(|n| *n != "I")
                .map(|n| {
                    let v = match at[n] {
                        Value::Number(x) => format!("{x}"),
                        Value::Vector([x, y]) => format!("({x}, {y})"),
                        Value::Matrix([a, b, c, d]) => format!("({a}, {b}; {c}, {d})"),
                    };
                    format!("{} = {v}", crate::expand::screen_name(n))
                })
                .collect();
            let (l, r) = if matches!(sign, '≥' | '>') { (b, a) } else { (a, b) };
            return done(format!("成り立たない（偽）。反例: {} のとき、左辺 {:.3}・右辺 {:.3}（ユークリッドのノルムから決まる作用素ノルム）", with.join("、"), l, r));
        }
    }
    let proved = if sign == '=' {
        (|| number(&l, true)?.same(&number(&r, true)?))() == Some(true)
    } else {
        !strict && ((|| Some(not_less(&number(big, true)?, &number(small, false)?)))() == Some(true) || triangle(big, small, &tests))
    };
    done(if proved { format!("成り立つ（真）。どの {} でも（三角不等式と ‖AB‖ ≤ ‖A‖‖B‖、‖cA‖ = |c|‖A‖ から）", shown.join("、")) } else { "真か偽か、この方法では決められません".into() })
}
