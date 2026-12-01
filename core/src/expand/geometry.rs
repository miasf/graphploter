//! 図形の関数（`docs/plan-locus-complex-integral.md` の L1）。作図の言葉（中点・垂線の足・対称点・回転・交点・三角形の中心）を、
//! 展開の段で成分の式の組に落とす。数値にはしない（媒介変数 t を含んだまま返す）ので、軌跡の点の定義に使える。
//!
//! 点は成分の式の列（2 次元か 3 次元）。回転と 2 直線の交点は 2 次元だけ。外心は 3 次元でも 3 点の平面の中で求める。

use crate::diff::{add, div, mul, sub};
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
        "meet" => {
            points(op, &pts, 4)?;
            tuple(meet(&pts[0], &pts[1], &pts[2], &pts[3])?)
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
