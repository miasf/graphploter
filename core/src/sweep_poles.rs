//! 範囲で重ねる等式 $F(\mathbf p,a)=0$ の分母を払う。
//!
//! [`crate::sweep`] は、F が a について連続なら $\min_aF\le0\le\max_aF$ の所が重ねた集合、という中間値の定理を使う。
//! $\frac xa=a+y$（$-1\le a\le1$）のように範囲の中に極があると、F は $-\infty$ から $+\infty$ へ跳ぶので、解の無い所まで全部塗ってしまう。
//! $F=\frac ND$ と書き直せば、$F=0$ は（$D\neq0$ の所で）$N=0$ と同じで、N には極が無い。
//! 座標の分母（$y=\frac ax$）も同じに払うと、極のすぐそばの 1 マスの塗り落としも無くなる。

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 分母を払った N。払う分母（変数を使うもの）が無いか、分母の 0 の所で N もいつも 0 になる（$y=x^2+\frac aa$ の $a=0$。払うと、
/// 解でない点が全部入る）なら None。`ranged` は動かす文字と範囲、`axes` は画面の座標
pub(crate) fn cleared(f: &Expr, ranged: &[(String, f64, f64)], axes: &[&str], params: &Params) -> Option<Expr> {
    if let Some(e) = without_log(f) {
        return Some(cleared(&e, ranged, axes, params).unwrap_or(e));
    }
    let (n, d) = split(f);
    (varies(&d) && !shared_zero(&n, &d, ranged, axes, params)?).then_some(n)
}

/// $A=\ln g$（A は対数を含まない）なら $e^A-g$。$\ln$ は定義域の端で $-\infty$ に行くので、等分した点では端の近くの解が抜ける
fn without_log(f: &Expr) -> Option<Expr> {
    let Expr::Bin(BinOp::Sub, l, r) = f else { return None };
    let (a, g) = match (&**l, &**r) {
        (a, Expr::Call(Func::Ln, g)) | (Expr::Call(Func::Ln, g), a) => (a, g.first()?),
        _ => return None,
    };
    let mut inner = Vec::new();
    roots_and_logs(a, &mut inner);
    (inner.is_empty() && varies(g)).then(|| Expr::Bin(BinOp::Sub, Box::new(Expr::Call(Func::Exp, vec![a.clone()])), Box::new(g.clone())))
}

/// 分母 D が動かす文字の範囲の中で 0 になる所の、半分より多くで N も 0 か（決まった点 30 個で見る）。計算できない式なら None
fn shared_zero(n: &Expr, d: &Expr, ranged: &[(String, f64, f64)], axes: &[&str], params: &Params) -> Option<bool> {
    const STEPS: usize = 64;
    let vars: Vec<&str> = axes.iter().copied().chain(ranged.iter().map(|r| r.0.as_str())).collect();
    let (pn, pd) = (Program::compile_with(n, &vars, params).ok()?, Program::compile_with(d, &vars, params).ok()?);
    let value = |p: &Program, cols: &[Vec<f64>]| {
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![0.0; cols[0].len()];
        p.eval_batch_real(&refs, &mut out);
        out
    };
    // 0〜1 の、かたよらない決まった数
    let spread = |k: usize| (k as f64 * 0.618_033_988_749_895 + 0.137).fract();
    let (mut roots, mut shared) = (0, 0);
    for k in 0..30 {
        let (a, b): (Vec<f64>, Vec<f64>) = ranged.iter().map(|r| (r.1.max(-20.0), r.2.min(20.0))).unzip();
        // 1 つの文字を端から端まで、ほかは決まった所で動かす
        let m = k % ranged.len();
        let cols: Vec<Vec<f64>> = (0..vars.len())
            .map(|c| match c.checked_sub(axes.len()) {
                None => vec![9.0 * spread(7 * k + c) - 4.5; STEPS + 1],
                Some(r) if r == m => (0..=STEPS).map(|i| a[r] + (b[r] - a[r]) * i as f64 / STEPS as f64).collect(),
                Some(r) => vec![a[r] + (b[r] - a[r]) * spread(11 * k + c); STEPS + 1],
            })
            .collect();
        let (v, top) = (value(&pd, &cols), value(&pn, &cols));
        let size = top.iter().filter(|t| t.is_finite()).fold(0.0f64, |s, t| s.max(t.abs()));
        for i in 0..STEPS {
            if v[i] != 0.0 && v[i + 1] != 0.0 && (!v[i].is_finite() || !v[i + 1].is_finite() || (v[i] < 0.0) == (v[i + 1] < 0.0)) {
                continue;
            }
            let mut ends = [cols.iter().map(|c| vec![c[i]]).collect::<Vec<_>>(), cols.iter().map(|c| vec![c[i + 1]]).collect::<Vec<_>>()];
            let at = axes.len() + m;
            if v[i] == 0.0 {
                ends[1] = ends[0].clone();
            } else {
                for _ in 0..50 {
                    let mid = 0.5 * (ends[0][at][0] + ends[1][at][0]);
                    let mut p = ends[0].clone();
                    p[at][0] = mid;
                    let side = value(&pd, &p)[0];
                    ends[usize::from((side < 0.0) != (v[i] < 0.0))] = p;
                }
            }
            roots += 1;
            shared += usize::from(value(&pn, &ends[1])[0].abs() <= 1e-9 * size);
        }
    }
    Some(2 * shared > roots)
}

/// 動かす文字だけの 1 次式の平方根・対数があれば、値のある所だけに範囲を縮める（$\sqrt a$ の $-1\le a\le2$ は $0\le a\le2$）。
/// 等分した点は定義域の端に乗らないので、そのままでは端の近くの解が抜ける
pub(crate) fn defined(f: &Expr, ranged: &[(String, f64, f64)], params: &Params) -> Vec<(String, f64, f64)> {
    let mut inner = Vec::new();
    roots_and_logs(f, &mut inner);
    let mut out = ranged.to_vec();
    for (name, lo, hi) in &mut out {
        for e in &inner {
            let Ok(p) = Program::compile_with(e, &[name.as_str()], params) else { continue };
            if !p.uses_var_index(0) {
                continue;
            }
            let at = |a: f64| {
                let mut v = [0.0];
                p.eval_batch_real(&[&[a][..]], &mut v);
                v[0]
            };
            // 1 次式か
            let (c, k) = (at(0.0), at(1.0) - at(0.0));
            if !k.is_finite() || k == 0.0 || [-3.7, 2.3, 11.0].iter().any(|&a| (at(a) - c - k * a).abs() > 1e-9 * (1.0 + c.abs() + k.abs() * 11.0)) {
                continue;
            }
            let edge = -c / k;
            if edge > *lo && edge < *hi {
                *(if k > 0.0 { &mut *lo } else { &mut *hi }) = edge;
            }
        }
    }
    out
}

/// 動かす文字 1 つだけの 1 次式の段（$\lfloor a\rfloor$・$\lceil a\rceil$・round・符号）があれば、段が一定の区間ごとの、段を数に直した式と区間。
/// 段で跳ぶ式にも中間値の定理は使えない（$y=(a-x)\lfloor a\rfloor$ は、跳びの間の値を取らない）。段が無い・区間が多すぎるなら None。
/// 幅 0 の区間は、段の変わる点ちょうどの値（$a=3$ の $\lfloor a\rfloor=3$）で、段を直すと文字の残らない式のときだけ付ける
pub(crate) fn pieces(f: &Expr, range: &(String, f64, f64), params: &Params) -> Option<Vec<(Expr, (f64, f64))>> {
    const MOST: usize = 24;
    let (name, lo, hi) = range;
    if !lo.is_finite() || !hi.is_finite() {
        return None;
    }
    // 1 次式 c + ka の (c, k)
    let line = |e: &Expr| -> Option<(f64, f64)> {
        let p = Program::compile_with(e, &[name.as_str()], params).ok()?;
        let at = |a: f64| {
            let mut v = [0.0];
            p.eval_batch_real(&[&[a][..]], &mut v);
            v[0]
        };
        let (c, k) = (at(0.0), at(1.0) - at(0.0));
        (k.is_finite() && k != 0.0 && [-3.7, 2.3, 11.0].iter().all(|&a| (at(a) - c - k * a).abs() <= 1e-9 * (1.0 + c.abs() + k.abs() * 11.0))).then_some((c, k))
    };
    let mut steps = Vec::new();
    stairs(f, &mut |g, e| steps.extend(line(e).map(|(c, k)| (g, c, k))));
    let mut cuts = vec![*lo, *hi];
    for (f, c, k) in steps {
        let (p, q) = (c + k * lo, c + k * hi);
        let (p, q) = (p.min(q), p.max(q));
        // 段の変わる中身の値
        let half = if f == Func::Round { 0.5 } else { 0.0 };
        if f == Func::Sign {
            cuts.push(-c / k);
        } else {
            let (first, last) = ((p - half).ceil(), (q - half).floor());
            if last - first > MOST as f64 {
                return None;
            }
            (0..=(last - first).max(-1.0) as i64).for_each(|i| cuts.push((first + half + i as f64 - c) / k));
        }
    }
    cuts.retain(|a| a >= lo && a <= hi);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() <= 1e-12 * (hi - lo));
    if cuts.len() < 3 || cuts.len() > MOST + 2 {
        return None;
    }
    let fixed = |a: f64| {
        f.rewrite(&|e| {
            let Expr::Call(g @ (Func::Floor | Func::Ceil | Func::Round | Func::Sign), args) = e else { return None };
            let (c, k) = line(args.first()?)?;
            // 段の変わる点ちょうどの値が、丸めで隣の段にならないように
            let v = c + k * a;
            let v = if (2.0 * v - (2.0 * v).round()).abs() < 1e-9 { (2.0 * v).round() / 2.0 } else { v };
            Some(Expr::Num(match g {
                Func::Floor => v.floor(),
                Func::Ceil => v.ceil(),
                Func::Round => v.round(),
                _ if v == 0.0 => 0.0,
                _ => v.signum(),
            }))
        })
    };
    let mut out: Vec<(Expr, (f64, f64))> = cuts.windows(2).map(|w| (fixed(0.5 * (w[0] + w[1])), (w[0], w[1]))).collect();
    if out.iter().all(|p| !p.0.uses_var(name)) {
        for a in cuts {
            let e = fixed(a);
            if out.iter().all(|p| p.0 != e) {
                out.push((e, (a, a)));
            }
        }
    }
    Some(out)
}

pub(crate) fn stairs(e: &Expr, put: &mut dyn FnMut(Func, &Expr)) {
    match e {
        Expr::Neg(a) => stairs(a, put),
        Expr::Bin(_, a, b) => {
            stairs(a, put);
            stairs(b, put);
        }
        Expr::Call(f, args) => {
            if let (Func::Floor | Func::Ceil | Func::Round | Func::Sign, [a]) = (f, args.as_slice()) {
                put(*f, a);
            }
            args.iter().for_each(|a| stairs(a, put));
        }
        _ => {}
    }
}

fn roots_and_logs<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Neg(a) => roots_and_logs(a, out),
        Expr::Bin(_, a, b) => {
            roots_and_logs(a, out);
            roots_and_logs(b, out);
        }
        Expr::Call(f, args) => {
            if let (Func::Sqrt | Func::Ln, [a]) = (f, args.as_slice()) {
                out.push(a);
            }
            args.iter().for_each(|a| roots_and_logs(a, out));
        }
        _ => {}
    }
}

fn varies(e: &Expr) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    !names.is_empty()
}

fn one() -> Expr {
    Expr::Num(1.0)
}

fn is_one(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 1.0)
}

fn mul(a: Expr, b: Expr) -> Expr {
    if is_one(&a) {
        b
    } else if is_one(&b) {
        a
    } else {
        Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))
    }
}

/// 分子と分母。和・差・積・商・整数乗・tan の外側だけを見る（ほかの関数の中の分母は、そのまま分子に残す）
fn split(e: &Expr) -> (Expr, Expr) {
    match e {
        Expr::Neg(a) => {
            let (n, d) = split(a);
            (Expr::Neg(Box::new(n)), d)
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((n, d), (m, c)) = (split(a), split(b));
            let sum = |x, y| Expr::Bin(*op, Box::new(x), Box::new(y));
            if d == c { (sum(n, m), d) } else { (sum(mul(n, c.clone()), mul(m, d.clone())), mul(d, c)) }
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((n, d), (m, c)) = (split(a), split(b));
            (mul(n, m), mul(d, c))
        }
        Expr::Bin(BinOp::Div, a, b) if varies(b) => {
            let ((n, d), (m, c)) = (split(a), split(b));
            (mul(n, c), mul(d, m))
        }
        Expr::Bin(BinOp::Pow, a, k) => match **k {
            Expr::Num(k) if k.fract() == 0.0 && k != 0.0 => {
                let (n, d) = split(a);
                let power = |e: Expr| if is_one(&e) || k.abs() == 1.0 { e } else { Expr::Bin(BinOp::Pow, Box::new(e), Box::new(Expr::Num(k.abs()))) };
                if k > 0.0 { (power(n), power(d)) } else { (power(d), power(n)) }
            }
            _ => (e.clone(), one()),
        },
        Expr::Call(Func::Tan, args) if args.len() == 1 && varies(&args[0]) => (Expr::Call(Func::Sin, args.clone()), Expr::Call(Func::Cos, args.clone())),
        Expr::Call(Func::Abs, args) if args.len() == 1 => {
            let (n, d) = split(&args[0]);
            let abs = |e: Expr| Expr::Call(Func::Abs, vec![e]);
            if varies(&d) { (abs(n), abs(d)) } else { (e.clone(), one()) }
        }
        _ => (e.clone(), one()),
    }
}
