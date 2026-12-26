//! 図形の関数（`docs/plan-locus-complex-integral.md` の L1）。作図の言葉（中点・垂線の足・対称点・回転・交点・三角形の中心）を、
//! 展開の段で成分の式の組に落とす。数値にはしない（媒介変数 t を含んだまま返す）ので、軌跡の点の定義に使える。
//!
//! 点は成分の式の列（2 次元か 3 次元）。回転と 2 直線の交点は 2 次元だけ。外心は 3 次元でも 3 点の平面の中で求める。

use crate::diff::{add, div, mul, neg, sub};
use crate::functions::Func;
use crate::parser::Expr;

/// 図形の関数の名前（`@mid(A, B)` など）。`angle` は 3 つの点の形 `@angle(A, P, B)`（∠APB）だけをここで扱う
pub const NAMES: &[&str] =
    &["mid", "divide", "centroid", "dist", "foot", "reflect", "rotate", "meet", "circumcenter", "incenter", "orthocenter"];

pub fn is_name(op: &str) -> bool {
    NAMES.contains(&op)
}

type P = Vec<Expr>;

fn n(v: f64) -> Expr {
    Expr::Num(v)
}

fn plus(a: &[Expr], b: &[Expr]) -> P {
    a.iter().zip(b).map(|(x, y)| add(x.clone(), y.clone())).collect()
}

fn minus(a: &[Expr], b: &[Expr]) -> P {
    a.iter().zip(b).map(|(x, y)| sub(x.clone(), y.clone())).collect()
}

fn scale(k: &Expr, a: &[Expr]) -> P {
    a.iter().map(|x| mul(k.clone(), x.clone())).collect()
}

fn over(a: &[Expr], k: &Expr) -> P {
    a.iter().map(|x| div(x.clone(), k.clone())).collect()
}

fn dot(a: &[Expr], b: &[Expr]) -> Expr {
    a.iter().zip(b).fold(n(0.0), |s, (x, y)| add(s, mul(x.clone(), y.clone())))
}

fn len(a: &[Expr]) -> Expr {
    Expr::Call(Func::Sqrt, vec![dot(a, a)])
}

/// 2 次元の外積（スカラー）u_x v_y − u_y v_x
fn cross2(u: &[Expr], v: &[Expr]) -> Expr {
    sub(mul(u[0].clone(), v[1].clone()), mul(u[1].clone(), v[0].clone()))
}

fn cross3(u: &[Expr], v: &[Expr]) -> P {
    let c = |i: usize, j: usize| sub(mul(u[i].clone(), v[j].clone()), mul(u[j].clone(), v[i].clone()));
    vec![c(1, 2), c(2, 0), c(0, 1)]
}

/// 引数の点の数・次元を確かめる
fn points(op: &str, args: &[P], want: usize) -> Result<usize, String> {
    if args.len() != want {
        return Err(format!("@{op} には点を {want} 個書いてください（{} 個あります）", args.len()));
    }
    let d = args[0].len();
    if !(2..=3).contains(&d) || args.iter().any(|p| p.len() != d) {
        return Err(format!("@{op} の点は、どれも 2 次元か 3 次元の同じ次元の組 (x, y) にしてください"));
    }
    Ok(d)
}

pub fn mid(a: &[Expr], b: &[Expr]) -> P {
    over(&plus(a, b), &n(2.0))
}

/// 内分 (n a + m b) / (m + n)（外分は n を負に）
pub fn divide(a: &[Expr], b: &[Expr], m: &Expr, k: &Expr) -> P {
    over(&plus(&scale(k, a), &scale(m, b)), &add(m.clone(), k.clone()))
}

pub fn centroid(a: &[Expr], b: &[Expr], c: &[Expr]) -> P {
    over(&plus(&plus(a, b), c), &n(3.0))
}

pub fn dist(a: &[Expr], b: &[Expr]) -> Expr {
    len(&minus(a, b))
}

/// 直線 AB への垂線の足 a + ((p − a)·(b − a) / |b − a|²)(b − a)
pub fn foot(p: &[Expr], a: &[Expr], b: &[Expr]) -> P {
    let ab = minus(b, a);
    let k = div(dot(&minus(p, a), &ab), dot(&ab, &ab));
    plus(a, &scale(&k, &ab))
}

/// 直線 AB についての対称点 2 foot − p
pub fn reflect_line(p: &[Expr], a: &[Expr], b: &[Expr]) -> P {
    minus(&scale(&n(2.0), &foot(p, a, b)), p)
}

/// 点 A についての対称点 2a − p
pub fn reflect_point(p: &[Expr], a: &[Expr]) -> P {
    minus(&scale(&n(2.0), a), p)
}

/// A の周りに θ 回す（2 次元）
pub fn rotate(p: &[Expr], a: &[Expr], th: &Expr) -> Result<P, String> {
    if p.len() != 2 {
        return Err("@rotate（回転）は 2 次元の点だけです".into());
    }
    let (c, s) = (Expr::Call(Func::Cos, vec![th.clone()]), Expr::Call(Func::Sin, vec![th.clone()]));
    let d = minus(p, a);
    let x = sub(mul(c.clone(), d[0].clone()), mul(s.clone(), d[1].clone()));
    let y = add(mul(s, d[0].clone()), mul(c, d[1].clone()));
    Ok(plus(a, &[x, y]))
}

/// 直線 AB と CD の交点（2 次元）。a + s(b − a)、s = ((c − a) × (d − c)) / ((b − a) × (d − c))。
/// 平行なら分母が 0 になり、値は NaN（点が無い）
pub fn meet(a: &[Expr], b: &[Expr], c: &[Expr], d: &[Expr]) -> Result<P, String> {
    if a.len() != 2 {
        return Err("@meet（2 直線の交点）は 2 次元の点だけです".into());
    }
    let (ab, cd) = (minus(b, a), minus(d, c));
    let s = div(cross2(&minus(c, a), &cd), cross2(&ab, &cd));
    Ok(plus(a, &scale(&s, &ab)))
}

// ---- 円・2 次曲線との交点（文書 6 の L7） ----

/// 交点の選び方を決めた `@meet`（軌跡の行が、交点が 2 つある `@meet` を置き換える。[`crate::locus`]）。
/// 2 次方程式の根 $(-B + \sigma\sqrt{D})/(2A)$ の $\sigma = +1$ が `meet+`、$-1$ が `meet-`
pub const MEET_PLUS: &str = "meet+";
pub const MEET_MINUS: &str = "meet-";

/// `meet+`・`meet-` なら根の符号 σ（`@meet` そのものは None）
pub fn meet_sign(op: &str) -> Option<f64> {
    match op {
        MEET_PLUS => Some(1.0),
        MEET_MINUS => Some(-1.0),
        _ => None,
    }
}

/// `@meet` の曲線
enum Curve {
    /// 点 p を通り向き v の直線（p + s v）
    Line { p: P, v: P },
    /// 2 次曲線 F(x, y) = 0。`q` は 2 次の係数 (a, b, c)（F = a x² + b xy + c y² + …）、`grad` は (∂F/∂x, ∂F/∂y)
    Conic { f: Expr, q: [Expr; 3], grad: [Expr; 2] },
}

const MEET_USAGE: &str = "@meet には曲線を 2 つ書いてください（直線は 2 点 A, B か等式 y = 2x + t、円・2 次曲線は x^2 + y^2 = 1 のような等式）";

/// 自由な文字（x, y・媒介変数・パラメータ）に決まった列の値を入れて、式の値を計算する（恒等的に 0 か・2 次式かを確かめる）。
/// 全部の式が有限な実数になった組だけを返す（組ごとに `exprs` の値を並べたもの）
fn samples(exprs: &[&Expr]) -> Result<Vec<Vec<f64>>, String> {
    let mut names = Vec::new();
    for e in exprs {
        e.collect_vars(&mut names);
    }
    names.sort();
    names.dedup();
    let vars: Vec<&str> = names.iter().map(String::as_str).collect();
    let progs = exprs
        .iter()
        .map(|e| crate::eval::Program::compile_with(e, &vars, &crate::eval::Params::new()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "@meet の曲線の式を、x, y の式として読めません".to_string())?;
    let mut out = Vec::new();
    for k in 0..16 {
        // 0・1 や対称な値を避けた、文字ごとにずれた値（−1.5〜1.5）
        let vals: Vec<f64> = (0..vars.len()).map(|j| ((k as f64 + 1.0) * 0.754_877_666_2 + (j as f64 + 1.0) * 0.569_840_291).fract() * 3.0 - 1.5).collect();
        let inputs: Vec<&[f64]> = vals.iter().map(std::slice::from_ref).collect();
        let row: Vec<f64> = progs
            .iter()
            .map(|p| {
                let mut o = [num_complex::Complex64::new(0.0, 0.0)];
                p.eval_batch(&inputs, &mut o);
                if o[0].re.is_finite() && o[0].im.abs() <= 1e-9 * (1.0 + o[0].re.abs()) { o[0].re } else { f64::NAN }
            })
            .collect();
        if row.iter().all(|v| v.is_finite()) {
            out.push(row);
        }
    }
    if out.len() < 4 {
        return Err("@meet の曲線の式の値を確かめられません（多くの所で定義されない式です）".into());
    }
    Ok(out)
}

/// 式が恒等的に 0 か（`scale` の値の大きさに比べて。決まった列の値で確かめる）
fn vanishes(e: &Expr, scale: &[&Expr]) -> Result<bool, String> {
    let mut all = vec![e];
    all.extend_from_slice(scale);
    Ok(samples(&all)?.iter().all(|r| r[0].abs() <= 1e-10 * (1.0 + r[1..].iter().map(|v| v.abs()).sum::<f64>())))
}

/// x, y への代入
fn at(e: &Expr, p: &[Expr]) -> Expr {
    e.substitute(&|n| match n {
        "x" => Some(p[0].clone()),
        "y" => Some(p[1].clone()),
        _ => None,
    })
}

/// 等式の曲線 F(x, y) = 0（F は展開した後の左辺 − 右辺）を、直線か 2 次曲線にする
fn equation_curve(f: &Expr) -> Result<Curve, String> {
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    if vars.iter().any(|v| crate::equation::coord_index(v).is_some_and(|k| k >= 2)) {
        return Err("@meet の曲線は x, y の等式にしてください（交点は 2 次元だけです）".into());
    }
    if !f.uses_var("x") && !f.uses_var("y") {
        return Err("@meet の等式が x, y を使っていません".into());
    }
    let zero = [Expr::Num(0.0), Expr::Num(0.0)];
    let fx = crate::diff::diff(f, "x")?;
    let fy = crate::diff::diff(f, "y")?;
    let a = div(crate::diff::diff(&fx, "x")?, n(2.0));
    let b = crate::diff::diff(&fx, "y")?;
    let c = div(crate::diff::diff(&fy, "y")?, n(2.0));
    let (d, e, f0) = (at(&fx, &zero), at(&fy, &zero), at(f, &zero));
    // 2 次式か: F = a x² + b xy + c y² + d x + e y + f₀ が、決まった列の値で成り立つ
    let (x, y) = (Expr::Var("x".into()), Expr::Var("y".into()));
    let s = samples(&[f, &a, &b, &c, &d, &e, &f0, &x, &y])?;
    for r in &s {
        let (xv, yv) = (r[7], r[8]);
        let terms = [r[1] * xv * xv, r[2] * xv * yv, r[3] * yv * yv, r[4] * xv, r[5] * yv, r[6]];
        let size: f64 = terms.iter().map(|v| v.abs()).sum::<f64>() + r[0].abs();
        if (r[0] - terms.iter().sum::<f64>()).abs() > 1e-9 * (1.0 + size) {
            return Err("@meet の曲線は、x, y の 1 次式（直線）か 2 次式（円・放物線・楕円・双曲線）の等式にしてください".into());
        }
    }
    // 点での値だけでは決めない（y = x + e^{−10⁶(x − 0.2)²} の細い山は、どの点でも 0）: 次数は式の形で
    let names: Vec<&str> = vars.iter().map(String::as_str).collect();
    let Some(degree) = crate::solve::form::degree(f, &["x", "y"], &names, &crate::eval::Params::new()).filter(|d| *d <= 2) else {
        return Err("@meet の曲線は、x, y の 1 次式（直線）か 2 次式（円・放物線・楕円・双曲線）の等式にしてください".into());
    };
    if degree <= 1 {
        // x, y を書いても打ち消し合う式（同心円の差）は曲線でない
        if degree == 0 {
            return Err("@meet の等式が x, y を使っていません".into());
        }
        // 直線 d x + e y + f₀ = 0: 向き (e, −d)、原点からの垂線の足 −f₀ (d, e) / (d² + e²)
        let nn = add(mul(d.clone(), d.clone()), mul(e.clone(), e.clone()));
        let p = vec![div(mul(neg(f0.clone()), d.clone()), nn.clone()), div(mul(neg(f0), e.clone()), nn)];
        return Ok(Curve::Line { p, v: vec![e, neg(d)] });
    }
    Ok(Curve::Conic { f: f.clone(), q: [a, b, c], grad: [fx, fy] })
}

/// 引数（展開した後。点は組、等式の曲線は左辺 − 右辺の式）を、曲線 2 つにする
fn curves(args: &[Expr]) -> Result<[Curve; 2], String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match &args[i] {
            Expr::Tuple(a) => {
                let Some(Expr::Tuple(b)) = args.get(i + 1) else {
                    return Err("@meet の直線は、点を 2 つ続けて（A, B）書いてください".into());
                };
                if a.len() != 2 || b.len() != 2 {
                    return Err("@meet（交点）は 2 次元の点だけです".into());
                }
                out.push(Curve::Line { p: a.clone(), v: minus(b, a) });
                i += 2;
            }
            Expr::List(..) | Expr::Matrix { .. } => return Err(MEET_USAGE.into()),
            f => {
                out.push(equation_curve(f)?);
                i += 1;
            }
        }
    }
    out.try_into().map_err(|_| MEET_USAGE.to_string())
}

/// 直線 p + s v と直線 q + s u の交点（平行なら NaN）
fn line_line(p: &[Expr], v: &[Expr], q: &[Expr], u: &[Expr]) -> P {
    let s = div(cross2(&minus(q, p), u), cross2(v, u));
    plus(p, &scale(&s, v))
}

/// 直線 p + s v と 2 次曲線の交点。F(p + s v) = A s² + B s + C の根 s = (−B ± √(B² − 4AC)) / (2A)。
/// `sign` が Some(σ) ならその根の点、None なら 2 つの点のリスト。A が恒等的に 0（放物線の軸に平行な直線など）なら根は 1 つ
fn line_conic(p: &[Expr], v: &[Expr], f: &Expr, q: &[Expr; 3], grad: &[Expr; 2], sign: Option<f64>) -> Result<Expr, String> {
    let [a, b, c] = q;
    let big_a = add(add(mul(a.clone(), mul(v[0].clone(), v[0].clone())), mul(b.clone(), mul(v[0].clone(), v[1].clone()))), mul(c.clone(), mul(v[1].clone(), v[1].clone())));
    let big_b = add(mul(at(&grad[0], p), v[0].clone()), mul(at(&grad[1], p), v[1].clone()));
    let big_c = at(f, p);
    let point = |s: Expr| Expr::Tuple(plus(p, &scale(&s, v)));
    let size = [mul(a.clone(), mul(v[0].clone(), v[0].clone())), mul(b.clone(), mul(v[0].clone(), v[1].clone())), mul(c.clone(), mul(v[1].clone(), v[1].clone()))];
    if vanishes(&big_a, &[&size[0], &size[1], &size[2], &big_b])? {
        return Ok(point(div(neg(big_c), big_b)));
    }
    let disc = sub(mul(big_b.clone(), big_b.clone()), mul(n(4.0), mul(big_a.clone(), big_c)));
    let root = Expr::Call(Func::Sqrt, vec![disc]);
    let s = |sg: f64| div(add(neg(big_b.clone()), mul(n(sg), root.clone())), mul(n(2.0), big_a.clone()));
    Ok(match sign {
        Some(sg) => point(s(sg)),
        None => Expr::list(vec![point(s(1.0)), point(s(-1.0))]),
    })
}

/// 交点 `@meet`（L1・L7）。引数は 2 直線の 4 点（今までの形）か、曲線 2 つ（直線は 2 点か等式、円・2 次曲線は等式）。
/// 直線どうしは 1 点、直線と 2 次曲線・円どうしは交点 2 つ（`sign` が None なら点のリスト、Some(σ) なら選んだ根の点）。
/// 2 次曲線どうしは、2 次の部分が比例するとき（円どうし）だけ（引いた式が直線 = 根軸になる）
pub fn meet_with(args: &[Expr], sign: Option<f64>) -> Result<Expr, String> {
    if args.len() == 4 && args.iter().all(|e| matches!(e, Expr::Tuple(_))) {
        let pts: Vec<P> = args.iter().map(|e| if let Expr::Tuple(p) = e { p.clone() } else { unreachable!() }).collect();
        points("meet", &pts, 4)?;
        return Ok(Expr::Tuple(meet(&pts[0], &pts[1], &pts[2], &pts[3])?));
    }
    let [c1, c2] = curves(args)?;
    match (c1, c2) {
        (Curve::Line { p, v }, Curve::Line { p: q, v: u }) => Ok(Expr::Tuple(line_line(&p, &v, &q, &u))),
        (Curve::Line { p, v }, Curve::Conic { f, q, grad }) | (Curve::Conic { f, q, grad }, Curve::Line { p, v }) => line_conic(&p, &v, &f, &q, &grad, sign),
        (Curve::Conic { f: f1, q: q1, grad: g1 }, Curve::Conic { f: f2, q: q2, .. }) => {
            // 2 次の部分が比例する（a₁b₂ = a₂b₁ など）なら、q₂[j] F₁ − q₁[j] F₂ は直線（根軸）
            let cross = |i: usize, j: usize| sub(mul(q1[i].clone(), q2[j].clone()), mul(q1[j].clone(), q2[i].clone()));
            let scale_q: Vec<Expr> = q1.iter().chain(q2.iter()).map(|e| mul(e.clone(), e.clone())).collect();
            let sc: Vec<&Expr> = scale_q.iter().collect();
            if !(vanishes(&cross(0, 1), &sc)? && vanishes(&cross(0, 2), &sc)? && vanishes(&cross(1, 2), &sc)?) {
                return Err("2 次曲線どうしの交点は、円どうし（x², xy, y² の係数が比例するとき）だけ求められます".into());
            }
            let mut j = 0;
            for k in 0..3 {
                if !vanishes(&q2[k], &[&q2[0], &q2[1], &q2[2]])? {
                    j = k;
                    break;
                }
            }
            let radical = sub(mul(q2[j].clone(), f1.clone()), mul(q1[j].clone(), f2));
            match equation_curve(&radical) {
                Ok(Curve::Line { p, v }) => line_conic(&p, &v, &f1, &q1, &g1, sign),
                // 同じ円・中心が同じ円（引いた式が x, y を使わない）は交点が無い
                _ => Err("2 つの円の中心が同じなので、交点はありません（同じ円か、交わらない円です）".into()),
            }
        }
    }
}

/// 外心。a を原点にした u = b − a、v = c − a で、2 次元は
/// ((v_y|u|² − u_y|v|²), (u_x|v|² − v_x|u|²)) / (2 u × v)、3 次元は (|u|²(v × w) + |v|²(w × u)) / (2|w|²)（w = u × v。3 点の平面の中）
pub fn circumcenter(a: &[Expr], b: &[Expr], c: &[Expr]) -> P {
    let (u, v) = (minus(b, a), minus(c, a));
    let (uu, vv) = (dot(&u, &u), dot(&v, &v));
    let off = if a.len() == 2 {
        let den = mul(n(2.0), cross2(&u, &v));
        vec![
            div(sub(mul(v[1].clone(), uu.clone()), mul(u[1].clone(), vv.clone())), den.clone()),
            div(sub(mul(u[0].clone(), vv), mul(v[0].clone(), uu)), den),
        ]
    } else {
        let w = cross3(&u, &v);
        let num = plus(&scale(&uu, &cross3(&v, &w)), &scale(&vv, &cross3(&w, &u)));
        over(&num, &mul(n(2.0), dot(&w, &w)))
    };
    plus(a, &off)
}

/// 内心 (|BC| a + |CA| b + |AB| c) / (|BC| + |CA| + |AB|)
pub fn incenter(a: &[Expr], b: &[Expr], c: &[Expr]) -> P {
    let (la, lb, lc) = (dist(b, c), dist(c, a), dist(a, b));
    let num = plus(&plus(&scale(&la, a), &scale(&lb, b)), &scale(&lc, c));
    over(&num, &add(add(la, lb), lc))
}

/// 垂心 a + b + c − 2 × 外心（オイラー線）
pub fn orthocenter(a: &[Expr], b: &[Expr], c: &[Expr]) -> P {
    minus(&plus(&plus(a, b), c), &scale(&n(2.0), &circumcenter(a, b, c)))
}

/// ∠APB = arccos((A − P)·(B − P) / (|A − P||B − P|))
pub fn angle3(a: &[Expr], p: &[Expr], b: &[Expr]) -> Expr {
    let (u, v) = (minus(a, p), minus(b, p));
    Expr::Call(Func::Acos, vec![div(dot(&u, &v), mul(len(&u), len(&v)))])
}

/// 引数の値（点は成分の列、数は 1 つの式）を受け取り、図形の関数の値を返す（点は組、長さは数）
pub fn call(op: &str, args: &[Expr]) -> Result<Expr, String> {
    let pt = |e: &Expr| -> Option<P> {
        match e {
            Expr::Tuple(items) => Some(items.clone()),
            _ => None,
        }
    };
    let tuple = |p: P| Expr::Tuple(p);
    // 交点が 2 つある点（円との交点 = 点のリスト。L7）を使った図形の関数は、点ごとに計算したリスト
    let is_points = |e: &Expr| matches!(e, Expr::List(items, ..) if !items.is_empty() && items.iter().all(|p| matches!(p, Expr::Tuple(_))));
    // 交点は、引数に等式の曲線を書ける（[`meet_with`]）
    if op == "meet" {
        return meet_with(args, None);
    }
    // 点の並び 1 つだけを渡したとき、点の数がちょうどなら、その点を引数にする（3 点の並び P の重心 centroid(P)）
    if let [Expr::List(items, ..)] = args {
        let want = match op {
            "mid" | "dist" => 2,
            "centroid" | "circumcenter" | "incenter" | "orthocenter" | "angle" => 3,
            _ => 0,
        };
        if is_points(&args[0]) && items.len() == want {
            return call(op, items);
        }
    }
    {
        if let Some(k) = args.iter().position(is_points) {
            let Expr::List(items, ..) = &args[k] else { unreachable!() };
            let mut out = Vec::new();
            for item in items {
                let mut one = args.to_vec();
                one[k] = item.clone();
                match call(op, &one)? {
                    Expr::List(more, ..) => out.extend(more),
                    v => out.push(v),
                }
            }
            return Ok(Expr::list(out));
        }
    }
    // 点の引数と数の引数を分ける（divide の比、rotate の角は数）
    let numeric_tail = match op {
        "divide" => 2,
        "rotate" => 1,
        _ => 0,
    };
    if args.len() < numeric_tail {
        return Err(format!("@{op} の引数が足りません"));
    }
    let (pa, nums) = args.split_at(args.len() - numeric_tail);
    let pts = pa
        .iter()
        .map(|e| pt(e).ok_or_else(|| format!("@{op} の点の引数には、組 (x, y) か点の名前を書いてください")))
        .collect::<Result<Vec<_>, _>>()?;
    if nums.iter().any(|e| matches!(e, Expr::Tuple(_) | Expr::Matrix { .. })) {
        return Err(format!("@{op} の最後の引数は数です"));
    }
    Ok(match op {
        "mid" => {
            points(op, &pts, 2)?;
            tuple(mid(&pts[0], &pts[1]))
        }
        "divide" => {
            points(op, &pts, 2)?;
            tuple(divide(&pts[0], &pts[1], &nums[0], &nums[1]))
        }
        "centroid" => {
            points(op, &pts, 3)?;
            tuple(centroid(&pts[0], &pts[1], &pts[2]))
        }
        "dist" => {
            points(op, &pts, 2)?;
            dist(&pts[0], &pts[1])
        }
        "foot" => {
            points(op, &pts, 3)?;
            tuple(foot(&pts[0], &pts[1], &pts[2]))
        }
        "reflect" => match pts.len() {
            2 => {
                points(op, &pts, 2)?;
                tuple(reflect_point(&pts[0], &pts[1]))
            }
            _ => {
                points(op, &pts, 3)?;
                tuple(reflect_line(&pts[0], &pts[1], &pts[2]))
            }
        },
        "rotate" => {
            points(op, &pts, 2)?;
            tuple(rotate(&pts[0], &pts[1], &nums[0])?)
        }
        "circumcenter" => {
            points(op, &pts, 3)?;
            tuple(circumcenter(&pts[0], &pts[1], &pts[2]))
        }
        "incenter" => {
            points(op, &pts, 3)?;
            tuple(incenter(&pts[0], &pts[1], &pts[2]))
        }
        "orthocenter" => {
            points(op, &pts, 3)?;
            tuple(orthocenter(&pts[0], &pts[1], &pts[2]))
        }
        "angle" => {
            points(op, &pts, 3)?;
            angle3(&pts[0], &pts[1], &pts[2])
        }
        _ => return Err(format!("@{op} はまだ使えません")),
    })
}
