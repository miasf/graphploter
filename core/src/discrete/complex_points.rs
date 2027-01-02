//! 決めていない複素数 $z$・$w$ の等式と不等式 $\overline{zw}=\bar z\bar w$・$\lvert zw\rvert=\lvert z\rvert\lvert w\rvert$・$\lvert z+w\rvert\le\lvert z\rvert+\lvert w\rvert$ の行（文書 44）。
//!
//! $z$ は空間の座標でもあるので、複素数と読むのは次のときだけ:
//! - $w$・$z_1$・$\zeta$ がある（空間の座標では読めない行）
//! - $z$・$x$・$y$ だけなら、共役・実部・虚部・偏角・$i$ があって、しかもどの値でも成り立つとき（ほかは、今までどおり図を描く）
//!
//! 等式は、$z=a+ib$ と置いて文字のまま比べる。不等式は、三角不等式 $\lvert\sum B_k\rvert\le\sum\lvert B_k\rvert$ と $\lvert\operatorname{Re}B\rvert\le\lvert B\rvert$ に
//! 当てはまれば「真」。どちらでも決まらなければ、値を入れて反例を探す

use fieldnum::trees::CollectTree as _;
use super::complex_letters::{complex_text, same, value};
use super::shown;
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Rel};
use crate::scene::Scene;
use crate::views::{Row, Shaped};
use num_complex::Complex64 as C;

/// 複素数の文字 $z$・$w$・$\zeta$・$z_1$ か
fn complex_letter(n: &str) -> bool {
    let head = n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
    matches!(head, "z" | "w" | "zeta")
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 共役・実部・虚部・偏角・$i$（`size` なら絶対値も）があるか
fn signs(e: &Expr, size: bool) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        let hit = match x {
            Expr::Const(Constant::I) | Expr::Call(Func::Conj | Func::Re | Func::Im | Func::Arg, _) => true,
            Expr::Call(Func::Abs, _) => size,
            _ => false,
        };
        found.set(found.get() || hit);
        None
    });
    found.get()
}

struct Letters<'a> {
    free: Vec<String>,
    params: &'a Params,
}

impl Letters<'_> {
    /// 複素数の文字を $a+ib$（$a,b$ は実数の文字）と置いた式と、実数の文字の全部
    fn opened(&self, e: &Expr) -> (Expr, Vec<String>) {
        let name = |n: &str, part: &str| format!("{part}{}", n.replace('_', ""));
        let e = e.substitute(&|n: &str| {
            (self.free.iter().any(|f| f == n) && complex_letter(n)).then(|| bin(BinOp::Add, Expr::Var(name(n, "a")), bin(BinOp::Mul, Expr::Const(Constant::I), Expr::Var(name(n, "b")))))
        });
        let names = self.free.iter().flat_map(|n| if complex_letter(n) { vec![name(n, "a"), name(n, "b")] } else { vec![n.clone()] }).collect();
        (e, names)
    }

    /// k 番目に試す値
    fn at(&self, k: usize) -> Vec<(String, C)> {
        const RE: [f64; 7] = [0.7, -1.3, 2.1, -0.4, 3.6, -4.7, 0.3];
        const IM: [f64; 11] = [0.9, 1.7, -0.6, -2.2, 4.2, 1.1, -1.4, 0.5, -3.8, 2.4, -0.3];
        // すべて 0・全部 1・全部 i（$\lvert z+w\rvert<\lvert z\rvert+\lvert w\rvert$ が偽になる、向きのそろった所）も試す
        if let 21..=23 = k {
            let v = [C::new(0.0, 0.0), C::new(1.0, 0.0), C::new(0.0, 1.0)][k - 21];
            return self.free.iter().map(|n| (n.clone(), if complex_letter(n) { v } else { C::new(1.0, 0.0) })).collect();
        }
        let mut real = 0;
        self.free
            .iter()
            .enumerate()
            .map(|(j, n)| {
                let v = if complex_letter(n) {
                    C::new(RE[(k + 3 * j) % 7], IM[(k + 4 * j) % 11])
                } else {
                    real += 1;
                    C::new(RE[(k + 2 * real) % 7] + 0.1 * real as f64, 0.0)
                };
                (n.clone(), v)
            })
            .collect()
    }

    fn value(&self, e: &Expr, at: &[(String, C)]) -> Option<(C, bool)> {
        let mut p = self.params.clone();
        p.extend(at.iter().cloned());
        value(e, &p)
    }

    /// 文字のまま同じか
    fn equal(&self, a: &Expr, b: &Expr) -> bool {
        let ((p, names), (q, _)) = (self.opened(a), self.opened(b));
        let holds = |p: &Expr, q: &Expr| same(p, q, &names, self.params);
        if holds(&p, &q) || super::complex_fractions::same(a, b, &self.free, self.params) {
            return true;
        }
        // どちらも 0 以上なら、2 乗どうし（$\lvert zw\rvert=\lvert z\rvert\lvert w\rvert$）
        let square = |e: &Expr| bin(BinOp::Pow, e.clone(), Expr::Num(2.0));
        at_least_zero(a) && at_least_zero(b) && holds(&square(&p), &square(&q))
    }

    /// 値を入れたとき、いつも同じか
    fn agree(&self, a: &Expr, b: &Expr) -> bool {
        let mut seen = 0;
        (0..5).all(|k| {
            let at = self.at(k);
            let (Some(p), Some(q)) = (self.value(a, &at), self.value(b, &at)) else { return true };
            seen += 1;
            (p.0 - q.0).norm() <= 1e-11 * p.0.norm().max(q.0.norm()).max(1.0)
        }) && seen > 2
    }

    /// $l\le r$ が、三角不等式か $\lvert\operatorname{Re}B\rvert\le\lvert B\rvert$ の形か
    fn bounded(&self, l: &Expr, r: &Expr) -> bool {
        if self.equal(l, r) {
            return true;
        }
        // ||z| − |w|| ≤ r は、|z| ≤ |w| + r と |w| ≤ |z| + r
        if let Expr::Call(Func::Abs, a) = l {
            if let [Expr::Bin(BinOp::Sub, p, q)] = a.as_slice() {
                if at_least_zero(p) && at_least_zero(q) {
                    return self.bounded(p, &bin(BinOp::Add, (**q).clone(), r.clone())) && self.bounded(q, &bin(BinOp::Add, (**p).clone(), r.clone()));
                }
            }
        }
        let mut terms = Vec::new();
        if !sizes(l, 1.0, &mut terms) || !sizes(r, -1.0, &mut terms) {
            // Re z ≤ |z|
            return matches!((l, r), (Expr::Call(Func::Re | Func::Im, a), Expr::Call(Func::Abs, b)) if self.agree(&a[0], &b[0]));
        }
        let (left, right): (Vec<_>, Vec<_>) = terms.into_iter().partition(|t| t.0 > 0.0);
        let [(size, whole)] = left.as_slice() else { return false };
        if let ([(c, b)], Expr::Call(Func::Re | Func::Im, a)) = (right.as_slice(), whole) {
            if -c == *size && self.agree(&a[0], b) {
                return true;
            }
        }
        if right.is_empty() || right.len() > 4 {
            return false;
        }
        let units = [C::new(1.0, 0.0), C::new(-1.0, 0.0), C::new(0.0, 1.0), C::new(0.0, -1.0)];
        (0..4usize.pow(right.len() as u32)).any(|code| {
            let sum = right.iter().enumerate().fold(Expr::Num(0.0), |s, (k, (c, b))| {
                let u = units[code / 4usize.pow(k as u32) % 4] * -c / *size;
                let u = bin(BinOp::Add, Expr::Num(u.re), bin(BinOp::Mul, Expr::Num(u.im), Expr::Const(Constant::I)));
                bin(BinOp::Add, s, bin(BinOp::Mul, u, b.clone()))
            });
            self.agree(whole, &sum) && self.equal(whole, &sum)
        })
    }
}

/// 見た目で 0 以上と分かる式
fn at_least_zero(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => *v >= 0.0,
        Expr::Call(Func::Abs | Func::Sqrt, _) => true,
        Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => at_least_zero(a) && at_least_zero(b),
        Expr::Bin(BinOp::Pow, a, _) => at_least_zero(a),
        _ => false,
    }
}

/// 絶対値の、数を係数にした和 $\sum c_k\lvert B_k\rvert$ の (係数, 中身) に分ける
fn sizes(e: &Expr, by: f64, out: &mut Vec<(f64, Expr)>) -> bool {
    match e {
        Expr::Call(Func::Abs, a) if a.len() == 1 => {
            out.push((by, a[0].clone()));
            true
        }
        Expr::Num(v) => {
            if *v != 0.0 {
                out.push((by * v, Expr::Num(1.0)));
            }
            true
        }
        Expr::Neg(a) => sizes(a, -by, out),
        Expr::Bin(BinOp::Add, a, b) => sizes(a, by, out) && sizes(b, by, out),
        Expr::Bin(BinOp::Sub, a, b) => sizes(a, by, out) && sizes(b, -by, out),
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (Expr::Num(c), e) | (e, Expr::Num(c)) => sizes(e, by * c, out),
            (Expr::Call(Func::Abs, a), Expr::Call(Func::Abs, b)) => {
                out.push((by, bin(BinOp::Mul, a[0].clone(), b[0].clone())));
                true
            }
            _ => false,
        },
        _ => false,
    }
}

pub(super) fn row(row: &Row) -> Option<Shaped> {
    let s = row.source;
    if !s.contains(['=', '≤', '<', '>', '≥']) || s.contains(|c| "⇔⇒∧∨¬∈⦃∣≠;{@".contains(c)) && !s.contains("{zeta}") {
        return None;
    }
    let chains = crate::parser::parse_system_with(s, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let (sides, rel) = (chain.exprs.as_slice(), *chain.rels.first()?);
    // もう決めた関数の、2 つ目の式 $f(z)=z^2$。等しければ「真」。実部・虚部で決めた関数なら、違うときも答える（ほかは、今までどおり方程式の図）
    let again = match &sides[0] {
        Expr::Apply { name, primes: 0, args } if crate::expand::repeated_definition(s) => match args.as_slice() {
            [Expr::Var(v)] if complex_letter(v) && sides.get(1).is_some_and(|r| r.uses_var(v)) => Some(crate::expand::function_body(name)?),
            _ => None,
        },
        _ => None,
    };
    let heads = matches!(&sides[0], Expr::Apply { primes: 0, args, .. } if args.iter().all(|a| matches!(a, Expr::Var(_))));
    if sides.len() != 2 || matches!(&sides[0], Expr::Var(_)) || heads && again.is_none() {
        return None;
    }
    let answers = again.as_ref().is_some_and(|b| signs(b, false));
    let mut free = Vec::new();
    sides.iter().for_each(|e| e.collect_vars(&mut free));
    let moving: Vec<String> = sides.iter().flat_map(super::moving::letters).collect();
    free.retain(|n| !moving.contains(n) && !row.params.contains_key(n) && !crate::expand::is_defined(n));
    free.sort();
    free.dedup();
    let real = |n: &String| matches!(n.as_str(), "x" | "y" | "t" | "theta" | "phi" | "a" | "b" | "c" | "r");
    if free.is_empty() || free.len() > 4 || !free.iter().all(|n| complex_letter(n) || real(n)) {
        return None;
    }
    // 漸化式 $z_{n+1}=z_n^2+c$ のある一覧の $|z_{20}|=2$ は、決めた数列の項
    let term = |n: &String| n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_').to_string();
    if free.iter().any(|n| term(n).len() < n.len() && crate::expand::seq_def(&term(n)).is_some()) {
        return None;
    }
    // 4 次元以上の $w$・$w_2$ は、空間の座標
    if free.iter().any(|n| crate::equation::coord_index(n).is_some_and(|k| (3..row.space.dims).contains(&k))) {
        return None;
    }
    // 空間の座標では読めない行か
    let outside = free.iter().any(|n| complex_letter(n) && n != "z");
    let mixed = free.iter().any(|n| n == "z") && free.iter().any(|n| n == "x" || n == "y");
    // $\lvert az+b\rvert\le\lvert a\rvert\lvert z\rvert+\lvert b\rvert$ は、真のときだけ答える（ほかは、スライダーの案内）
    let lettered = free.iter().any(|n| !complex_letter(n) && n != "x" && n != "y") && sides.iter().any(|e| signs(e, true));
    if !outside && !lettered && (rel != Rel::Eq || mixed || again.is_none() && !sides.iter().any(|e| signs(e, false))) || outside && !sides.iter().any(|e| signs(e, true)) && free.iter().any(|n| n == "x" || n == "y") {
        return None;
    }
    let (l, r) = if matches!(rel, Rel::Gt | Rel::Ge) { (&sides[1], &sides[0]) } else { (&sides[0], &sides[1]) };
    // $x$・$y$ と一緒に座標の $w$ のある行は、4 次元の図形。いつでも成り立つと示せなければ、真偽を言わずに図の道へ渡す（次元が足りないと案内される）
    let figure = free.iter().any(|n| n == "x" || n == "y") && outside && free.iter().filter(|n| complex_letter(n)).all(|n| crate::equation::coord_index(n).is_some());
    // 上の行に、その文字の値・条件があるか（宣言だけの行を除く）。条件の無い値の反例は言わない
    let conditioned = free.iter().any(|n| crate::letter_kinds::is_complex(n) && crate::letter_kinds::declared(n).is_none());
    let all = Letters { free, params: row.params };
    let (mut good, mut broken) = (0, None);
    for k in 0..24 {
        let at = all.at(k);
        if !crate::textbook::letter_conditions::allows(&at.iter().cloned().chain(row.params.iter().map(|(n, v)| (n.clone(), *v))).collect_tree()) {
            continue;
        }
        let (Some(a), Some(b)) = (all.value(l, &at), all.value(r, &at)) else { continue };
        let room = if a.1 || b.1 { 1e-4 } else { 1e-9 } * a.0.norm().max(b.0.norm()).max(1.0);
        let bad = match rel {
            Rel::Eq => (a.0 - b.0).norm() > room,
            _ if a.0.im.abs() > room || b.0.im.abs() > room => return None,
            Rel::Lt | Rel::Gt => a.0.re >= b.0.re - room,
            _ => a.0.re > b.0.re + room,
        };
        if bad {
            broken = Some((at, a.0, b.0));
            break;
        }
        good += 1;
    }
    let title = |n: &str| crate::expand::screen_name(n).to_string();
    let kind = if let Some((at, a, b)) = broken {
        if !outside && !answers || figure || conditioned {
            return None;
        }
        let when = at.iter().map(|(n, v)| format!("{} = {}", title(n), complex_text(*v))).collect::<Vec<_>>().join("、");
        let (a, b) = if matches!(rel, Rel::Gt | Rel::Ge) { (b, a) } else { (a, b) };
        // 座標の名前だけの式 $w^2=1$ は、次元が足りれば図形の式でもある。宣言した文字・複素数だけの記号のある式は、図形とは読まない（絶対値は実数の $w$ でも同じ字なので読む）
        let coords: Option<Vec<usize>> = all.free.iter().map(|n| crate::equation::coord_index(n).filter(|_| !crate::declare::names(n))).collect();
        let far = coords.and_then(|k| k.into_iter().max()).filter(|k| *k >= row.space.dims.max(3) && !sides.iter().any(|e| signs(e, false)));
        let drawn = far.map_or_else(String::new, |k| format!("。{0} 次元の図形として見るには、次元を {0} にしてください", k + 1));
        format!("いつでも成り立つ式ではありません（偽）。反例: {when} のとき、左辺 {}・右辺 {}{drawn}", complex_text(a), complex_text(b))
    } else if good < 3 {
        return None;
    } else {
        let sure = match rel {
            Rel::Eq => all.equal(l, r),
            Rel::Le | Rel::Ge => all.bounded(l, r),
            _ => false,
        };
        if !sure && (!outside || figure) {
            return None;
        }
        let list = |v: Vec<&String>| v.into_iter().map(|n| title(n)).collect::<Vec<_>>().join("、");
        let (complex, real): (Vec<&String>, Vec<&String>) = all.free.iter().partition(|n| complex_letter(n));
        let mut about = Vec::new();
        if !complex.is_empty() {
            about.push(format!("複素数 {}", list(complex)));
        }
        if !real.is_empty() {
            about.push(format!("実数 {}", list(real)));
        }
        match (sure, rel) {
            (true, Rel::Eq) => format!("成り立つ（真）。両辺が決まるどの {} でも（実部と虚部に分けて、文字のまま比べた）", about.join("・")),
            (true, _) => format!("成り立つ（真）。どの {} でも（三角不等式）", about.join("・")),
            _ => format!("調べた {} 組の複素数では成り立つ（すべてで成り立つかは決められません）", shown(good as f64)),
        }
    };
    crate::views::note_sliders(s, row.params);
    Some(Shaped::Scene(Scene::new(kind)))
}
