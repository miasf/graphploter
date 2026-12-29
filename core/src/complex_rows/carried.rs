//! 経路に沿って続けた値: 「$\sqrt z$ の $\gamma$ に沿った解析接続」「$\log z$ を $\gamma$ に沿って続けた値」。
//!
//! 始めの点では主値。多価の関数の場所ごとに、中身が枝分かれの値を何周したか（整数）を [`crate::branch::carry`] で数え、終わりの点での主値を、
//! その番号の分だけ動かした式にする（$\sqrt u\to(-1)^k\sqrt u$・$\ln u\to\ln u+2\pi ik$・$u^{p/q}\to e^{2\pi ikp/q}u^{p/q}$）。だから値は厳密。
//! 途中で枝分かれの点に当たれば、続けられないと言う

use super::*;
use crate::branch::carry::{Carrier, Shape};
use crate::exact::term::{add, mul, pow, sub};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 1 周を分ける数（道の点の数）
const STEPS: usize = 720;

const TAILS: [&str; 14] = [
    "に沿った解析接続の終わりの値", "に沿った解析接続の終点の値", "に沿った解析接続の値", "に沿った解析接続", "に沿う解析接続", "に沿った接続", "に沿った続き", "に沿って続けた終わりの値", "に沿って続けた値", "に沿って続けた終点の値",
    "に沿って解析接続した値", "に沿って解析接続", "に沿って続ける", "に沿う続き",
];

/// 「F の γ に沿った解析接続」の、F の始まりと終わり・経路の文・言葉の終わり（バイト）
pub(super) fn find(line: &str) -> Option<(usize, usize, String, usize)> {
    let (at, tail) = TAILS.iter().filter_map(|w| line.find(w).map(|k| (k, *w))).min_by_key(|(k, w)| (*k, usize::MAX - w.len()))?;
    let head = &line[..at];
    let (cut, sign) = ['の', 'を'].iter().filter_map(|c| head.rfind(*c).map(|k| (k, *c))).max()?;
    let path = head[cut + sign.len_utf8()..].trim().trim_start_matches("経路").trim_start_matches("曲線").trim().to_string();
    let from = crate::views::set_of_sets::split(&head[..cut], |c| c == '=').last().map_or(0, |p| p.as_ptr() as usize - line.as_ptr() as usize);
    Some((from, cut, path, at + tail.len()))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, line) in rows.iter().enumerate().filter(|(_, l)| l.contains("に沿")) {
        let line = line.trim();
        let Some((from, to, path, end)) = find(line) else { continue };
        let Some(name) = crate::views::set_of_sets::name_of(&path) else { return Err("続ける経路の名前を書いてください（γ(t)=e^{it}, 0≤t≤2π の行の γ）".into()) };
        let sheet = crate::textbook::Sheet::new(page.params, &page.lines, &[]);
        let Some((point, t, a, b)) = crate::textbook::declared_path(&name, &sheet) else {
            return Err(format!("経路 {0} が決まっていません。{0}(t) = e^{{it}}, 0 ≤ t ≤ 2π のような行を足してください", crate::expand::screen_name(&name)));
        };
        let own = line[from..to].trim();
        // f だけなら f(z)
        let whole = match crate::views::set_of_sets::name_of(own).and_then(|n| page.function(&n)) {
            Some((args, _)) if args.len() == 1 => format!("{own}({})", args[0]),
            _ => own.to_string(),
        };
        let open: Vec<String> = names(&whole).into_iter().filter(|n| page.free(n)).collect();
        let [z] = open.as_slice() else { return Err("続ける関数は、1 つの文字 z の式で書いてください".into()) };
        let mut told = Told::default();
        // 複素解析の log は、自然対数
        let whole = match Scan::new(&whole) {
            Some(s) if (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Func(Func::Log10))) => {
                told.note("log は自然対数と読みました");
                let (mut out, mut from) = (String::new(), 0);
                for k in (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Func(Func::Log10))) {
                    out.push_str(&s.chars(from, s.start(k)));
                    out.push_str("ln");
                    from = s.end(k);
                }
                out + &s.chars(from, s.len())
            }
            _ => whole,
        };
        told.uses(names(&whole).into_iter().chain([name.clone()]).filter(|n| page.taken(n)));
        let path = Path { point: &point, t: &t, ends: [&a, &b] };
        let f = follow(page, &whole, z, &path)?;
        let screen = crate::expand::screen_name(&name);
        let tail = line[end..].trim();
        if line[..from].trim().is_empty() && tail.is_empty() {
            let kind = match &f.last {
                Some(v) => format!("終わりの値は {}（始めの値 {} から {screen} に沿って続けた値。終わりの点での主値は {}）", words(v), words(&f.first), words(&f.principal)),
                None => format!("終わりの値は約 {}（始めの値から {screen} に沿って続けた値の近似）", short(f.near)),
            };
            edit.rows.push((r, said(kind, f.last.as_ref().map(latex).unwrap_or_default()), told));
            continue;
        }
        let Some(v) = &f.last else { return Err("続けた値は近似でしか分からないので、式の中では使えません".into()) };
        let tail = tail.strip_prefix('は').map_or_else(|| tail.to_string(), |t| format!("={}", t.trim()));
        told.note(format!("{screen} に沿って続けた終わりの値は {}（主値は {}）", words(v), words(&f.principal)));
        edit.rows.push((r, format!("{}{}{tail}", &line[..from], text(v)), told));
    }
    Ok(edit)
}

pub(super) struct Path<'a> {
    pub point: &'a str,
    pub t: &'a str,
    pub ends: [&'a str; 2],
}

pub(super) struct Carried {
    pub first: Term,
    pub principal: Term,
    pub last: Option<Term>,
    pub near: num_complex::Complex64,
}

pub(super) fn follow(page: &Page, f: &str, z: &str, path: &Path) -> Result<Carried, String> {
    let time = [page.term(path.ends[0], &[])?, page.term(path.ends[1], &[])?];
    let gamma = page.term(path.point, &[(path.t, sym(path.t), Props::REAL)])?;
    let at = |v: &Term| crate::exact::diff::subst_checked(&gamma, path.t, v).map(|t| neat(&t)).map_err(|()| "経路の端の点が計算できません".to_string());
    let (start, finish) = (at(&time[0])?, at(&time[1])?);
    let (Some(a), Some(b)) = (number(&time[0]), number(&time[1])) else { return Err("経路の端が数になりません".into()) };
    let point = crate::parser::parse(path.point).map_err(|e| e.to_string())?;
    let moves = crate::eval::Program::compile_with(&point, &[path.t], page.params)?;
    let points: Vec<num_complex::Complex64> = {
        let ts: Vec<f64> = (0..=STEPS).map(|k| a.re + (b.re - a.re) * k as f64 / STEPS as f64).collect();
        let mut out = vec![num_complex::Complex64::default(); ts.len()];
        moves.eval_batch(&[&ts], &mut out);
        out
    };
    page.with(f, |f| {
        let e = crate::parser::parse_with(f, &crate::expand::names()).map_err(|e| e.to_string())?;
        // 定義した関数は、式に開く
        let e = {
            let defs = crate::expand::current_defs();
            let mut x = crate::expand::Expander::new(&defs, page.params);
            x.scalar(&e).unwrap_or(e)
        };
        let zed = Expr::Bin(BinOp::Add, Box::new(Expr::Var("#x".into())), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(crate::parser::Constant::I)), Box::new(Expr::Var("#y".into())))));
        let c = Carrier::new(&e.substitute(&|v| (v == z).then(|| zed.clone())), ["#x", "#y"], page.params).map_err(|w| format!("続け方の決まっていない関数があります（{w}）"))?;
        let mut s = c.begin(points[0], &[]);
        for p in &points[1..] {
            s = c.walk(&s, *p, 1e-9).map_err(|(_, stop)| format!("{z} = {} で枝分かれの点に当たるので、続けられません", short(stop.at)))?;
        }
        let near = c.value(&s);
        let shapes = c.shapes();
        let value = |v: &Term, turned: Option<&[(i64, usize)]>| -> Result<Term, String> {
            let own = spots(&e, z);
            // 場所の並びが数えた並びと合わなければ、近似だけ
            if turned.is_some() && own.len() != shapes.len() {
                return Err("場所の数が違います".into());
            }
            let mut held: Vec<(String, Term, Props)> = vec![(z.to_string(), v.clone(), Props::NONE)];
            for (k, node) in own.iter().enumerate() {
                let inner = own[..k].iter().enumerate().rev().fold(node.clone(), |e, (j, n)| swap(&e, n, &format!("#s{j}")));
                let letters: Vec<(&str, Term, Props)> = held.iter().map(|(n, t, p)| (n.as_str(), t.clone(), *p)).collect();
                let main = neat(&term_of(&inner, &letters, page.params)?);
                let (n, j) = turned.map_or((0, 0), |s| s[k]);
                let t = if (n, j) == (0, 0) { main } else { turn(&main, shapes[k], node, n, j)? };
                held.push((format!("#s{k}"), t, Props::NONE));
            }
            let whole = own.iter().enumerate().rev().fold(e.clone(), |e, (j, n)| swap(&e, n, &format!("#s{j}")));
            let letters: Vec<(&str, Term, Props)> = held.iter().map(|(n, t, p)| (n.as_str(), t.clone(), *p)).collect();
            Ok(neat(&term_of(&whole, &letters, page.params)?))
        };
        let (first, principal) = (value(&start, None)?, value(&finish, None)?);
        // 式の値と、数でたどった値が合うときだけ
        // （終わりの点が主値の切れ目の上なら、端の丸めで番号が 1 つずれることがあるので、となりの番号も見る）
        let fits = |t: &Term| number(t).is_some_and(|v| (v - near).norm() <= 1e-8 * (1.0 + near.norm()));
        let mut last = value(&finish, Some(&s.sheets)).ok().filter(fits);
        for k in 0..s.sheets.len() {
            for (d, j) in [(-1, 0), (1, 0), (0, 1), (-1, 1), (1, 1)] {
                if last.is_none() {
                    let mut near_by = s.sheets.clone();
                    near_by[k] = (near_by[k].0 + d, (near_by[k].1 + j) % 2);
                    last = value(&finish, Some(&near_by)).ok().filter(fits);
                }
            }
        }
        Ok(Carried { first, principal, last, near })
    })
}

fn swap(e: &Expr, node: &Expr, name: &str) -> Expr {
    e.rewrite(&|x| (x == node).then(|| Expr::Var(name.into())))
}

/// 多価の関数の場所を、内側から（[`Carrier`] の並びと同じ順）
fn spots(e: &Expr, z: &str) -> Vec<Expr> {
    fn go(e: &Expr, z: &str, out: &mut Vec<Expr>) {
        if !e.uses_var(z) {
            return;
        }
        let many = match e {
            Expr::Neg(a) => {
                go(a, z, out);
                false
            }
            Expr::Bin(op, a, b) => {
                go(a, z, out);
                go(b, z, out);
                *op == BinOp::Pow && !matches!(&**b, Expr::Num(v) if v.fract() == 0.0) && !matches!(&**b, Expr::Neg(v) if matches!(&**v, Expr::Num(v) if v.fract() == 0.0)) && !matches!(&**a, Expr::Const(_) | Expr::Num(_))
            }
            Expr::Call(f, args) => {
                args.iter().for_each(|a| go(a, z, out));
                matches!(f, Func::Sqrt | Func::Ln | Func::Log10 | Func::Asin | Func::Acos | Func::Atan | Func::Asinh | Func::Acosh | Func::Atanh)
            }
            _ => false,
        };
        if many && !out.contains(e) {
            out.push(e.clone());
        }
    }
    let mut out = Vec::new();
    go(e, z, &mut out);
    out
}

/// 主値 `main` を、枝の番号 `n` の値に
fn turn(main: &Term, shape: Shape, node: &Expr, n: i64, j: usize) -> Result<Term, String> {
    let circle = |q: Term| pow(Term::Atom(Atom::E), mul(vec![Term::int(2), Term::Atom(Atom::Pi), i(), q]));
    let half = |k: i64| mul(vec![Term::int(k), Term::Atom(Atom::Pi)]);
    Ok(match shape {
        Shape::Root(p, q) => mul(vec![main.clone(), circle(Term::rat(n * p, q as u64))]),
        Shape::Power(_) => {
            let Expr::Bin(BinOp::Pow, _, b) = node else { return Err("累乗の形".into()) };
            let b = term_of(b, &[], &Params::new())?;
            mul(vec![main.clone(), circle(mul(vec![Term::int(n), b]))])
        }
        Shape::Shift(Func::Ln) => add(vec![main.clone(), mul(vec![half(2 * n), i()])]),
        Shape::Shift(Func::Log10) => add(vec![main.clone(), mul(vec![half(2 * n), i(), pow(crate::exact::term::call(Func::Ln, vec![Term::int(10)]), Term::int(-1))])]),
        Shape::Shift(Func::Atan) if j == 0 => add(vec![main.clone(), half(n)]),
        Shape::Shift(Func::Asin) => if j == 0 { add(vec![main.clone(), half(2 * n)]) } else { sub(half(2 * n + 1), main.clone()) },
        Shape::Shift(Func::Acos) => if j == 0 { add(vec![main.clone(), half(2 * n)]) } else { sub(half(2 * n), main.clone()) },
        _ => return Err("この関数の枝は、式で書けません".into()),
    })
}
