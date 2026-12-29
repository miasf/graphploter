//! 決めていない整数の文字 1 つの入った、最大公約数・最小公倍数の等式の行（文書 36 の RG9）: `gcd (n,12)=n`・`gcd (2n+1,15)=5`。
//!
//! 等式を満たす整数 n を全部答える。最大公約数は互除法で簡単にすると、n を割る数 M の余りだけで決まるので（[`crate::judge::periodic`]）、余りごとに
//! 数を入れ、残った整数係数の多項式の整数の根を求める。余り 0〜M−1 を全部調べるので、見落としは無い。
//!
//! 文字は $n,m,k,\dots$（座標・スライダー・ほかの行で決めた名前は今までどおり）。

use super::{Row, Shaped};
use crate::functions::Func;
use crate::judge::periodic::{classes, simplified, Poly};
use crate::parser::{Expr, Formula, Rel};
use crate::scene::{Layer, Role, Scene, P3};

/// 整数の文字に使う名前
const LETTERS: [&str; 10] = ["n", "m", "k", "a", "b", "c", "d", "l", "p", "q"];
/// 根を探すときに試す約数の大きさの目安
const TRIED: i128 = 1_000_000;
/// 文に並べる数
const LISTED: usize = 24;

/// 等式の解: 余りの並び（周期）と、1 つずつの整数
struct Solved {
    period: i128,
    residues: Vec<i128>,
    single: Vec<i128>,
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !(text.contains("gcd") || text.contains("lcm")) || !text.contains('=') || text.contains(['∀', '∃', '⦃', '∈', '∧', '∨', ';', '⇔', '⇒', '∣']) || text.contains('@') {
        return Ok(Shaped::No);
    }
    let Ok(Formula::Chain(chain)) = crate::parser::parse_formula(text, &crate::expand::names()) else { return Ok(Shaped::No) };
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return Ok(Shaped::No) };
    // 数列・関数の定義 a_n = gcd(n, 12)・f(n) = gcd(n, 12) と、番号のある項の入った式は、今までの道
    let mut indexed = crate::parser::definition_head(text).is_some();
    for e in [l, r] {
        super::random::walk(e, &mut |e| {
            indexed |= matches!(e, Expr::Index { .. } | Expr::Apply { .. });
            indexed
        });
    }
    if indexed {
        return Ok(Shaped::No);
    }
    let mut free = Vec::new();
    l.collect_vars(&mut free);
    r.collect_vars(&mut free);
    free.retain(|v| !row.params.contains_key(v));
    free.sort();
    free.dedup();
    let [n] = free.as_slice() else { return Ok(Shaped::No) };
    if !LETTERS.contains(&n.as_str()) || crate::expand::is_defined(n) || row.space.coord_names.is_some() {
        return Ok(Shaped::No);
    }
    // 使ったスライダーは数に
    let used: Vec<String> = row.params.keys().filter(|p| l.uses_var(p) || r.uses_var(p)).cloned().collect();
    crate::expand::note_params(&used);
    let put = |e: &Expr| e.substitute(&|v: &str| row.params.get(v).map(|c| Expr::Num(c.re)));
    let shown = crate::expand::screen_name(n);
    let Some(s) = solve(&crate::diff::sub(put(l), put(r)), n) else {
        return Err(format!("この等式を満たす整数 {shown} を、全部は求められません（最大公約数の片方が、決まった数になる等式だけを解けます）"));
    };
    let mut scene = Scene::new(told(&s, &shown));
    if row.draw {
        draw(row, &mut scene, &s);
    }
    Ok(Shaped::Scene(scene))
}

fn solve(difference: &Expr, n: &str) -> Option<Solved> {
    let names = vec![n.to_string()];
    let lcm = std::cell::Cell::new(false);
    let _ = difference.rewrite(&|e| {
        lcm.set(lcm.get() || matches!(e, Expr::Call(Func::Lcm, _)));
        None
    });
    // 最小公倍数は $\lvert ab\rvert\div\gcd(a,b)$。絶対値の付く形は、n の符号で 2 つに分ける
    if lcm.get() {
        let (mut up, down) = (signed(difference, n, false)?, signed(difference, n, true)?);
        if up.period != down.period || !up.residues.is_empty() || !down.residues.is_empty() {
            return None;
        }
        up.single.retain(|v| *v > 0);
        up.single.extend(down.single.into_iter().filter(|v| *v < 0));
        // n = 0 は、そのまま入れて（lcm(0, a) = 0）
        let zero = difference.rewrite(&|e| match e {
            Expr::Call(Func::Lcm, a) if a.contains(&Expr::Var(n.into())) => Some(Expr::Num(0.0)),
            Expr::Var(v) if v == n => Some(Expr::Num(0.0)),
            _ => None,
        });
        if super::random::constant(&zero, &crate::eval::Params::new())? == 0.0 {
            up.single.push(0);
        }
        up.single.sort_unstable();
        return Some(up);
    }
    let e = difference.rewrite(&|e| simplified(e, &names, false));
    by_classes(&e, n)
}

/// n の符号が決まっているとき（`minus` なら負）の解。絶対値を外して解く
fn signed(difference: &Expr, n: &str, minus: bool) -> Option<Solved> {
    let names = vec![n.to_string()];
    let e = difference.rewrite(&|e| match e {
        Expr::Call(Func::Lcm, a) => {
            let ([Expr::Num(c), x] | [x, Expr::Num(c)]) = a.as_slice() else { return None };
            if *x != Expr::Var(n.into()) || *c == 0.0 || c.fract() != 0.0 {
                return None;
            }
            // $\operatorname{lcm}(n,c)=\frac{\lvert n\rvert\,\lvert c\rvert}{\gcd(n,c)}$
            let g = simplified(&Expr::Call(Func::Gcd, a.clone()), &names, false)?;
            let size = crate::diff::mul(Expr::Num(if minus { -c.abs() } else { c.abs() }), x.clone());
            Some(crate::diff::div(size, g))
        }
        _ => simplified(e, &names, false),
    });
    by_classes(&e, n)
}

fn by_classes(e: &Expr, n: &str) -> Option<Solved> {
    let zero = Formula::Chain(crate::parser::Chain { exprs: vec![e.clone(), Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] });
    let (period, at) = classes(&zero, n)?;
    let names = vec![n.to_string()];
    let mut out = Solved { period, residues: Vec::new(), single: Vec::new() };
    for r in 0..period {
        let Formula::Chain(c) = at(r) else { return None };
        let p = Poly::read(&whole(&c.exprs[0])?, &names)?;
        match roots(&p)? {
            None => out.residues.push(r),
            Some(v) => out.single.extend(v.into_iter().filter(|v| v.rem_euclid(period) == r)),
        }
    }
    out.single.sort_unstable();
    shorten(&mut out);
    Some(out)
}

/// 数で割った項 $\frac{12n}{4}$ のある等式（右辺 0）を、分母を払った整数の係数の式に
fn whole(e: &Expr) -> Option<Expr> {
    fn denominators(e: &Expr, out: &mut f64) -> Option<()> {
        match e {
            Expr::Bin(crate::parser::BinOp::Div, a, b) => {
                let Expr::Num(d) = **b else { return None };
                (d != 0.0 && d.fract() == 0.0).then_some(())?;
                *out *= d;
                denominators(a, out)
            }
            Expr::Bin(_, a, b) => {
                denominators(a, out)?;
                denominators(b, out)
            }
            Expr::Neg(a) => denominators(a, out),
            _ => Some(()),
        }
    }
    fn times(e: &Expr, d: f64) -> Option<Expr> {
        use crate::parser::BinOp::*;
        Some(match e {
            Expr::Bin(op @ (Add | Sub), a, b) => Expr::Bin(*op, Box::new(times(a, d)?), Box::new(times(b, d)?)),
            Expr::Neg(a) => Expr::Neg(Box::new(times(a, d)?)),
            Expr::Bin(Div, a, b) => {
                let Expr::Num(k) = **b else { return None };
                (d % k == 0.0).then(|| times(a, d / k))??
            }
            e => crate::diff::mul(Expr::Num(d), e.clone()),
        })
    }
    let mut d = 1.0;
    denominators(e, &mut d)?;
    (d.abs() < 1e12).then(|| times(e, d))?
}

/// 整数の根。いつも 0 なら `Some(None)`、求め切れなければ `None`
fn roots(p: &Poly) -> Option<Option<Vec<i128>>> {
    let at = |x: i128| p.at(x);
    let c = p.terms_of_one();
    let Some((low, first)) = c.first().copied() else { return Some(None) };
    let mut out = if low > 0 { vec![0] } else { Vec::new() };
    // 0 でない根は、いちばん低い次数の係数の約数
    let size = first.abs();
    let mut d = 1;
    while d * d <= size {
        if d > TRIED {
            return None;
        }
        if size % d == 0 {
            for x in [d, -d, size / d, -(size / d)] {
                if !out.contains(&x) && at(x)? == 0 {
                    out.push(x);
                }
            }
        }
        d += 1;
    }
    Some(Some(out))
}

/// 余りの並びを、短い周期に
fn shorten(s: &mut Solved) {
    let mut m = 1;
    while m < s.period {
        if s.period % m == 0 && (0..s.period).all(|r| s.residues.contains(&r) == s.residues.contains(&(r % m))) {
            s.residues.retain(|r| *r < m);
            s.period = m;
            return;
        }
        m += 1;
    }
}

fn told(s: &Solved, n: &str) -> String {
    let list = |v: &[i128]| {
        let more = if v.len() > LISTED { format!(" など {} 個", v.len()) } else { String::new() };
        format!("{}{more}", v.iter().take(LISTED).map(|v| v.to_string().replace('-', "−")).collect::<Vec<_>>().join(", "))
    };
    match (s.residues.is_empty(), s.single.is_empty()) {
        (true, true) => format!("成り立つ整数 {n} はありません（すべての余りを調べました）"),
        (true, false) => format!("成り立つ整数 {n}: {}（{} 個で全部）", list(&s.single), s.single.len()),
        _ if s.period == 1 => format!("どの整数 {n} でも成り立ちます"),
        (false, one) => {
            let more = if one { String::new() } else { format!("と {}", list(&s.single)) };
            format!("成り立つ整数 {n}: {} で割った余りが {} のもの{more}（これで全部）", s.period, list(&s.residues))
        }
    }
}

fn draw(row: &Row, scene: &mut Scene, s: &Solved) {
    let [x0, x1, ..] = row.view;
    let (first, last) = (x0.ceil() as i128, x1.floor() as i128);
    let hit = |v: i128| s.single.contains(&v) || s.residues.contains(&v.rem_euclid(s.period));
    if last - first > 4_000 {
        scene.note("点が多すぎるので、広げた表示では描いていません");
        return;
    }
    let points: Vec<P3> = (first..=last).filter(|v| hit(*v)).map(|v| row.place(&[v as f64, 0.0])).collect();
    scene.point(Layer::new(Role::Result, &points).named("成り立つ整数"));
    let out = s.single.iter().filter(|v| **v < first || **v > last).count();
    if out > 0 {
        scene.note(format!("表示範囲の外に、あと {out} 個あります"));
    }
}
