//! 決めていない関数の微分の公式 $(fg)'=f'g+fg'$・$\frac d{dx}f(x^2)=2x\,f'(x^2)$・$\frac{\partial^2}{\partial t^2}f(x-2t)=4\frac{\partial^2}{\partial x^2}f(x-2t)$。
//!
//! $f$ を決める行が無いので、どんな（必要な回数だけ微分できる）関数でも成り立つかを答える。関数の値と導関数を、互いに関係の無い文字とみなして
//! 微分する（[`crate::antiderivatives::general`]）。成り立たないときは、$f(s)=s^2$ などを入れた反例を書く。
//! $u(x,t)=f(x-2t)+g(x+2t)$・$z=f(x^2+y^2)$ の行があれば、$u_{tt}$・$\frac{\partial z}{\partial x}$ はその式の導関数。
//!
//! $f'(x)=2f(x)$・$\frac d{dx}(p(x)u'(x))=-u(x)$ のような、関数を求める方程式かもしれない等式には「成り立たない」と言わない
//! （成り立たないと言うのは、$f(x^2)$ のような合成か、2 つ以上の関数のある微分の公式だけ）。$\int_0^1f(x)\,dx=1$・$(fg)'=0$ のように片側に関数の無い等式は、
//! 関数への条件と書く。
//!
//! 条件の行 $f(-x)=-f(x)$・$f(x+p)=f(x)$・$f(0)=1$・$f(x)>0$・$f'=g$ があれば、その条件を満たす関数の全部で成り立つかを答える（[`super::held_rows`]）。
//! 読めない条件の行があれば「一般には偽」とは言わない

use super::held_rows::{self, Facts};
use super::{answer, Answer};
use crate::antiderivatives::{Held, Rule, PARTIAL, SLOTS};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};
use crate::textbook::{Read, Sheet};

/// 式で決めた関数か、式の名前: 名前・引数（$z=\dots$ は座標）・右辺
struct Given {
    name: String,
    args: Vec<String>,
    /// `z=…` のように、引数を書かずに決めたか
    bare: bool,
    body: Expr,
}

/// 名前を決める行があるか。写像の宣言 `@arrow g=…`（$g\colon[0,2]\to\mathbb R,\ x\mapsto x^2$）も
fn settled(sheet: &Sheet, name: &str) -> bool {
    super::taken(sheet, name) || sheet.lines.iter().filter_map(|l| l.trim().strip_prefix("@arrow ")).any(|l| super::decides(l.trim(), name))
}

fn var(s: &Scan, k: usize) -> Option<String> {
    if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None }
}

/// 引数を書かない公式 $(fg)'=f'g+fg'$ に引数 x を補い、$(\dots)'$ を `(@diff(x) (…))` に
fn primes(text: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(text)?;
    let used = crate::antiderivatives::general_names(text);
    let letter = |k: usize| var(&s, k).filter(|n| (crate::antiderivatives::GENERAL.contains(&n.as_str()) || used.contains(n)) && !settled(sheet, n));
    let called = (0..s.len_tokens()).any(|k| letter(k).is_some() && s.tok(s.after_primes(k)) == Some(&Tok::LParen));
    let wrapped = (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::RParen) && s.tok(k + 1) == Some(&Tok::Prime));
    if !wrapped {
        return Some(text.to_string());
    }
    // 引数を書かない行 (cf)'=cf' の、関数でない文字は定数（x は微分の文字）
    let bare = !called;
    if bare && (0..s.len_tokens()).any(|k| var(&s, k).is_some_and(|v| matches!(v.as_str(), "y" | "z" | "t"))) {
        return None;
    }
    // f(x) と書いた行の (…)' は、その文字で
    let by = if bare {
        "x".to_string()
    } else {
        // 引数の中の文字。f(ax+b) は x で
        let inside = |k: usize| {
            let open = s.after_primes(k);
            let end = if s.tok(open) == Some(&Tok::LParen) { s.close(open).unwrap_or(open) } else { open };
            (open..end).filter_map(|j| var(&s, j)).filter(|v| crate::antiderivatives::GENERAL.iter().all(|g| g != v) && !used.contains(v) && held_rows::original(v).is_none()).collect::<Vec<_>>()
        };
        let mut found: Vec<String> = (0..s.len_tokens()).filter(|k| letter(*k).is_some()).flat_map(inside).collect();
        found.sort();
        found.dedup();
        if found.len() > 1 {
            found.retain(|v| matches!(v.as_str(), "x" | "t"));
        }
        if let [one] = found.as_slice() { crate::views::written(one) } else { return None }
    };
    // 後ろに ′ のある括弧の始まり → 回数
    let mut opens: Vec<(usize, usize, usize)> = Vec::new();
    for k in 0..s.len_tokens() {
        if s.tok(k) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(k) else { continue };
        let count = (end + 1..s.len_tokens()).take_while(|j| s.tok(*j) == Some(&Tok::Prime)).count();
        if count > 0 {
            opens.push((k, end, count));
        }
    }
    let (mut out, mut k) = (String::new(), 0);
    while k < s.len_tokens() {
        if let Some((_, _, count)) = opens.iter().find(|o| o.0 == k) {
            out += &format!("(@diff({by},{count}) ");
        }
        let here = s.chars(s.start(k), s.end(k));
        out += &here;
        if opens.iter().any(|o| o.1 == k) {
            out.push(')');
            k = s.after_primes(k);
            // (fg)'(x)
            if s.tok(k) == Some(&Tok::LParen) && s.close(k) == Some(k + 2) && var(&s, k + 1).is_some_and(|v| crate::views::written(&v) == by) {
                k += 3;
            }
            out.push(' ');
            continue;
        }
        if bare && letter(k).is_some() {
            let after = s.after_primes(k);
            out += &"'".repeat(after - k - 1);
            out += &format!("({by})");
            k = after;
            continue;
        }
        k += 1;
        if k < s.len_tokens() && s.start(k) > s.end(k - 1) {
            out.push(' ');
        }
    }
    Some(out)
}

/// $u_{tt}$・$u_t$ を、決めた関数 $u$ の微分の形に
fn subscripts(text: &str, given: &[Given]) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let here = k;
        k += 1;
        let Some(v) = var(&s, here) else { continue };
        let (head, inner) = v.split_once('_').map_or((v.as_str(), None), |(h, i)| (h, Some(i.to_string())));
        let Some(g) = given.iter().find(|g| g.name == head) else { continue };
        let mut end = here;
        let by: Vec<String> = match inner {
            Some(i) => i.chars().map(String::from).collect(),
            None if s.tok(here + 1) == Some(&Tok::Sub) => {
                end = s.close(here + 2)?;
                (here + 3..end).map(|j| var(&s, j)).collect::<Option<Vec<_>>>()?.iter().flat_map(|n| if g.args.contains(n) { vec![n.clone()] } else { n.chars().map(String::from).collect() }).collect()
            }
            None => continue,
        };
        if by.is_empty() || !by.iter().all(|b| g.args.contains(b)) {
            return None;
        }
        // u_(tt)(x,t) の (x,t)
        if s.tok(end + 1) == Some(&Tok::LParen) {
            let close = s.close(end + 1)?;
            let same = s.arguments(end + 1, close).iter().map(|a| crate::views::unwritten(a.trim())).eq(g.args.iter().cloned());
            if !same {
                return None;
            }
            end = close;
        }
        out += &s.chars(from, s.start(here));
        let slopes: String = by.iter().map(|b| format!("@diff({}) ", crate::views::written(b))).collect();
        let whole = if g.bare { crate::views::written(&g.name) } else { format!("{}({})", crate::views::written(&g.name), g.args.iter().map(|a| crate::views::written(a)).collect::<Vec<_>>().join(",")) };
        out += &format!("({slopes}{whole})");
        from = s.end(end);
        k = end + 1;
    }
    out += &s.chars(from, s.len());
    Some(out)
}

/// 決めた関数の値・名前を右辺に
fn inlined(e: &Expr, given: &[Given], depth: usize) -> Option<Expr> {
    const DEEP: usize = 6;
    if depth > DEEP {
        return None;
    }
    let failed = std::cell::Cell::new(false);
    let out = e.rewrite(&|x| {
        let (g, args) = match x {
            Expr::Apply { name, primes, args } => (given.iter().find(|g| g.name == *name)?, Some((*primes, args))),
            Expr::Var(n) => (given.iter().find(|g| g.name == *n)?, None),
            _ => return None,
        };
        // f=F′ と読んだ f(ax+b)・f'(g(x)) は、F′(ax+b)・F''(g(x))
        if let (Some((primes, [arg])), Expr::Apply { name, primes: own, args: at }) = (args.map(|a| (a.0, a.1.as_slice())), &g.body) {
            if matches!(at.as_slice(), [Expr::Var(v)] if *v == g.args[0]) {
                let arg = inlined(arg, given, depth + 1);
                failed.set(failed.get() || arg.is_none());
                let whole = Expr::Apply { name: name.clone(), primes: own + primes, args: vec![arg?] };
                return if given.iter().any(|g| g.name == *name) { inlined(&whole, given, depth + 1) } else { Some(whole) };
            }
        }
        // g'(1) は、g の式を微分してから 1 を入れる（式の計算の側で）
        if let Some((primes, [arg])) = args.map(|a| (a.0, a.1.as_slice())) {
            if primes > 0 && g.args.len() == 1 && !matches!(arg, Expr::Var(v) if *v == g.args[0]) {
                let arg = inlined(arg, given, depth + 1);
                failed.set(failed.get() || arg.is_none());
                return Some(Expr::Apply { name: g.name.clone(), primes, args: vec![arg?] });
            }
        }
        let body = match args {
            // @diff(x) u の u
            None => g.body.clone(),
            Some((primes, args)) => {
                if args.len() != g.args.len() || primes > 0 && args.len() != 1 {
                    failed.set(true);
                    return None;
                }
                let body = match primes {
                    0 => g.body.clone(),
                    n => Expr::Binder { op: "diff".into(), var: g.args[0].clone(), args: vec![Expr::Num(f64::from(n))], body: Box::new(g.body.clone()) },
                };
                if g.args.iter().zip(args).all(|(p, a)| matches!(a, Expr::Var(v) if v == p)) {
                    body
                } else if primes == 0 && args.len() == 1 {
                    crate::bound::put(&body, &g.args[0], &inlined(&args[0], given, depth + 1)?)
                } else {
                    failed.set(true);
                    return None;
                }
            }
        };
        let new = inlined(&body, given, depth + 1);
        failed.set(failed.get() || new.is_none());
        new
    });
    (!failed.get()).then_some(out)
}

/// 関数の値か偏導関数 $f_x(a,b)$ の、名前と引数
fn value_of(e: &Expr) -> Option<(&String, &[Expr])> {
    match e {
        Expr::Apply { name, args, .. } => Some((name, args)),
        Expr::Op { op, args } if op == PARTIAL => match args.as_slice() {
            [Expr::Var(name), _, at @ ..] => Some((name, at)),
            _ => None,
        },
        _ => None,
    }
}

/// 決めていない関数の呼び出しを全部見る: 名前ごとに引数の数がそろっているか・合成 $f(x^2)$ があるか
fn calls(e: &Expr, names: &[String]) -> (bool, bool) {
    let (even, composite) = (std::cell::Cell::new(true), std::cell::Cell::new(false));
    let sizes = std::cell::RefCell::new(Vec::<(String, usize)>::new());
    e.rewrite(&|x| {
        if let Some((name, args)) = value_of(x).filter(|v| names.contains(v.0)) {
            let known = sizes.borrow().iter().find(|s| s.0 == *name).map(|s| s.1);
            even.set(even.get() && (1..=3).contains(&args.len()) && known.is_none_or(|k| k == args.len()));
            sizes.borrow_mut().push((name.clone(), args.len()));
            composite.set(composite.get() || args.iter().any(|a| !matches!(a, Expr::Var(_))));
        }
        None
    });
    (even.get(), composite.get())
}

/// $f_x(a,b)$（解析器は「$f_x$ に x=a, y=b を入れた値」と読む）の、名前・添字・引数
fn placed(e: &Expr) -> Option<(&String, &Expr, Vec<Expr>)> {
    match e {
        Expr::Op { op, args } if op == "at" => match args.as_slice() {
            [Expr::Index { name, index }, at @ ..] if at.len() % 2 == 0 => Some((name, index, at.chunks(2).map(|p| p[1].clone()).collect())),
            _ => None,
        },
        Expr::Op { op, args } if op == crate::parser::INDEXED => match args.as_slice() {
            [Expr::Var(name), index, at @ ..] => Some((name, index, at.to_vec())),
            _ => None,
        },
        _ => None,
    }
}

/// 添字の式 `xy` の文字
fn letters_of(e: &Expr) -> Option<Vec<String>> {
    match e {
        Expr::Var(v) if v.chars().all(|c| matches!(c, 'x' | 'y' | 'z' | 't')) => Some(v.chars().map(String::from).collect()),
        Expr::Bin(BinOp::Mul, a, b) => Some([letters_of(a)?, letters_of(b)?].concat()),
        Expr::Bin(BinOp::Pow, a, b) => match (&**a, &**b) {
            (Expr::Var(v), Expr::Num(k)) if (1.0..=4.0).contains(k) && k.fract() == 0.0 => Some(vec![v.clone(); *k as usize]),
            _ => None,
        },
        _ => None,
    }
}

/// 2 変数以上の関数の偏導関数 $f_x(a,b)$・$f_{xy}$ を [`PARTIAL`] に。引数を書かない $f$・$f_{xy}$ には、行の微分の文字を引数として補う
/// （両辺で同じ文字を使っているときだけ。$\frac{\partial f}{\partial r}=\dots$ の f は x, y の関数かもしれない）
fn partials(l: &Expr, r: &Expr, names: &[String]) -> Option<(Expr, Expr)> {
    let order = |v: &mut Vec<String>| {
        v.sort_by_key(|n| "xyzt".find(n.as_str()).unwrap_or(9));
        v.dedup();
    };
    // 引数を書いた f(x,t) の文字の並び
    let plain = std::cell::RefCell::new(Vec::<(String, Vec<String>)>::new());
    let used = |e: &Expr| {
        let (seen, bare) = (std::cell::RefCell::new(Vec::new()), std::cell::Cell::new(false));
        e.rewrite(&|x| {
            if placed(x).is_some_and(|p| names.contains(p.0)) {
                return Some(Expr::Num(0.0));
            }
            match x {
                Expr::Apply { name, args, .. } if names.contains(name) && args.len() > 1 => {
                    let v: Vec<String> = args.iter().filter_map(|a| if let Expr::Var(v) = a { Some(v.clone()) } else { None }).collect();
                    if v.len() == args.len() && (1..v.len()).all(|k| !v[..k].contains(&v[k])) {
                        plain.borrow_mut().push((name.clone(), v));
                    }
                }
                Expr::Index { name, index } if names.contains(name) => {
                    bare.set(true);
                    seen.borrow_mut().extend(letters_of(index).unwrap_or_else(|| vec!["?".into()]));
                }
                Expr::Binder { op, var, .. } if op == "diff" => seen.borrow_mut().push(var.clone()),
                Expr::Var(v) if names.contains(v) => bare.set(true),
                _ => {}
            }
            None
        });
        let mut seen = seen.into_inner();
        order(&mut seen);
        (seen, bare.get())
    };
    let ((a, p), (b, q)) = (used(l), used(r));
    let plain = plain.into_inner();
    if (p || q) && (a != b || a.is_empty() || a.iter().any(|v| !matches!(v.as_str(), "x" | "y" | "z" | "t"))) {
        return None;
    }
    let failed = std::cell::Cell::new(false);
    let count = |name: &str, index: &Expr, size: usize| -> Option<Expr> {
        let by = letters_of(index)?;
        let slots = match plain.iter().find(|x| x.0 == name && x.1.len() == size) {
            Some(x) => x.1.clone(),
            None if size == 2 && by.iter().any(|v| v == "t") => vec!["x".into(), "t".into()],
            None => ["x", "y", "z"][..size.min(3)].iter().map(|v| v.to_string()).collect(),
        };
        let mut out = vec![0.0; size];
        for v in &by {
            *out.get_mut(slots.iter().position(|s| s == v)?)? += 1.0;
        }
        Some(Expr::Tuple(out.into_iter().map(Expr::Num).collect()))
    };
    let turn = |e: &Expr| {
        fn go(e: &Expr, f: &dyn Fn(&Expr, &dyn Fn(&Expr) -> Expr) -> Option<Expr>) -> Expr {
            e.rewrite(&|x| f(x, &|y| go(y, f)))
        }
        go(e, &|x, inner| match x {
            Expr::Op { .. } if placed(x).is_some_and(|p| names.contains(p.0)) => {
                let (name, index, at) = placed(x)?;
                let Some(order) = count(name, index, at.len()) else {
                    failed.set(true);
                    return None;
                };
                Some(Expr::Op { op: PARTIAL.into(), args: [Expr::Var(name.clone()), order].into_iter().chain(at.iter().map(inner)).collect() })
            }
            Expr::Index { name, index } if names.contains(name) => {
                let by = letters_of(index)?;
                let order = a.iter().map(|v| Expr::Num(by.iter().filter(|b| *b == v).count() as f64)).collect();
                Some(Expr::Op { op: PARTIAL.into(), args: [Expr::Var(name.clone()), Expr::Tuple(order)].into_iter().chain(a.iter().map(|v| Expr::Var(v.clone()))).collect() })
            }
            Expr::Var(v) if names.contains(v) => Some(Expr::Apply { name: v.clone(), primes: 0, args: a.iter().map(|v| Expr::Var(v.clone())).collect() }),
            _ => None,
        })
    };
    let out = (turn(l), turn(r));
    (!failed.get()).then_some(out)
}

/// 画面が $x(t)$ を `x`、$x'(t)$ を `x'` と略した連鎖律の行 `@diff( t) f(x,y)=…x'…` で、座標を t の関数に戻す
fn restored(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let by = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "diff")).and_then(|k| var(&s, k + 2))?;
    let coordinate = |k: usize| var(&s, k).filter(|v| matches!(v.as_str(), "x" | "y" | "z") && *v != by);
    // 偏微分の行 @diff(x) z … @diff(y) z の座標は、互いに関係が無い
    if (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && var(&s, k + 2).is_some_and(|v| v != by)) {
        return None;
    }
    // x' か @diff(t) x がある
    let moving = (0..s.len_tokens()).any(|k| coordinate(k).is_some() && (s.tok(k + 1) == Some(&Tok::Prime) || k > 3 && s.tok(k - 1) == Some(&Tok::RParen) && s.tok(k - 3) == Some(&Tok::LParen) && matches!(s.tok(k - 4), Some(Tok::Op(o)) if o == "diff")));
    if !moving {
        return None;
    }
    let mut inside = vec![false; s.len_tokens()];
    for k in 0..s.len_tokens() {
        // 添字 f_(x) と、微分の文字は、そのまま
        if s.tok(k) == Some(&Tok::Sub) || matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") {
            if let Some(end) = s.close(k + 1) {
                inside[k..=end].iter_mut().for_each(|x| *x = true);
            }
        }
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if inside[k] || coordinate(k).is_none() {
            continue;
        }
        let after = s.after_primes(k);
        if s.tok(after) == Some(&Tok::LParen) {
            return None;
        }
        out += &s.chars(from, s.end(after - 1));
        out += &format!("({})", crate::views::written(&by));
        from = s.end(after - 1);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 微分の中身が、関数の値 1 つ $f(x)$ でなく、積・合成などの式になっているか
fn differentiates(e: &Expr, names: &[String]) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Expr::Binder { op, body, .. } = x {
            let mut inside = &**body;
            while let Expr::Binder { op, body, .. } = inside {
                if op != "diff" {
                    break;
                }
                inside = body;
            }
            let plain = value_of(inside).is_some_and(|(_, args)| args.iter().all(|a| matches!(a, Expr::Var(_))));
            let (_, any) = (calls(inside, names), std::cell::Cell::new(false));
            inside.rewrite(&|y| {
                any.set(any.get() || value_of(y).is_some_and(|v| names.contains(v.0)));
                None
            });
            hit.set(hit.get() || op == "diff" && !plain && any.get() || matches!(op.as_str(), "int" | "lim") && any.get());
        }
        None
    });
    hit.get()
}

/// 積分・極限の外に、座標での値 $f(x)$・$f(x,y)$ があるか（関数を求める方程式かもしれない）
fn lone(e: &Expr, names: &[String]) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| match x {
        Expr::Binder { op, .. } if matches!(op.as_str(), "int" | "lim") => Some(Expr::Num(0.0)),
        Expr::Apply { name, args, .. } if names.contains(name) => {
            hit.set(hit.get() || args.iter().all(|a| matches!(a, Expr::Var(v) if matches!(v.as_str(), "x" | "y" | "z" | "t" | "s"))));
            None
        }
        _ => None,
    });
    hit.get()
}

/// 関数 `n` の引数の数
fn size_of(e: &Expr, n: &str) -> Option<usize> {
    let size = std::cell::Cell::new(None);
    e.rewrite(&|x| {
        if let Some((_, args)) = value_of(x).filter(|v| v.0 == n) {
            size.set(Some(args.len()));
        }
        None
    });
    size.get()
}

/// 反例に入れる、2 変数・3 変数の関数と書き方
fn several(k: usize, size: usize) -> Option<(Expr, &'static str)> {
    const TWO: [(&str, &str); 3] = [("s^2*t+t^3", "s²t + t³"), ("s*t^2+s", "st² + s"), ("s^3+s*t", "s³ + st")];
    const THREE: [(&str, &str); 3] = [("s^2*t+t*r^2", "s²t + tr²"), ("s*t*r+s", "str + s"), ("s^3+t^2*r", "s³ + t²r")];
    let (body, text) = match size {
        2 => TWO[k % 3],
        3 => THREE[k % 3],
        _ => return None,
    };
    let e = crate::parser::parse(body).ok()?;
    Some((e.substitute(&|v| ["s", "t", "r"].iter().position(|n| *n == v).map(|j| Expr::Var(SLOTS[j].into()))), text))
}

/// 具体的な関数（条件の行を満たすもの）を入れて、両辺の値がはっきり違う点。文と一緒に
fn example(l: &Expr, r: &Expr, names: &[String], params: &Params, held: &Held) -> Option<String> {
    // 点での値の条件・微分方程式を満たす関数は、作らない
    if !held.points.is_empty() || !held.rules.is_empty() {
        return None;
    }
    let mut free = Vec::new();
    [l, r].iter().for_each(|e| e.collect_vars(&mut free));
    free.retain(|v| !params.contains_key(v) && !names.contains(v));
    const TURNS: usize = 4;
    for turn in 0..TURNS {
        // 逆関数の組 f・f⁻¹ は、同じ番号で
        let pick = |n: &str| held_rows::sample(n, if held.inverses.is_empty() { names.iter().position(|m| m == n)? + turn } else { turn }, held);
        let Some((a, b)) = crate::antiderivatives::general_filled(l, r, names, params, held, &|n, size| if size == 1 { pick(n).map(|c| c.0) } else { several(names.iter().position(|m| m == n)? + turn, size).map(|c| c.0) }) else { continue };
        for shift in 0..9 {
            // 1, 2, 3 で同じなら、負の数と分数でも
            const AT: [[f64; 3]; 3] = [[1.0, 2.0, 3.0], [-1.0, 2.0, -3.0], [-0.5, -2.0, 1.5]];
            let at: Vec<(String, f64)> = free.iter().enumerate().map(|(k, v)| (v.clone(), AT[shift / 3][(k + shift) % 3])).collect();
            let value = |e: &Expr| -> Option<f64> {
                let e = e.substitute(&|n| at.iter().find(|p| p.0 == n).map(|p| Expr::Num(p.1)));
                let e = crate::expand::isolated(|| crate::expand::expand(&e, params)).ok()?;
                let p = crate::eval::Program::compile_with(&e, &[], params).ok()?;
                let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                p.eval_batch(&[], &mut out);
                (out[0].re.is_finite() && out[0].im == 0.0).then_some(out[0].re)
            };
            let (Some(p), Some(q)) = (value(&a), value(&b)) else { continue };
            if (p - q).abs() > 1e-6 * (1.0 + p.abs().max(q.abs())) {
                let functions = names.iter().filter(|n| held_rows::original(n).is_none() && held.defined.iter().all(|d| d.0 != **n)).filter_map(|n| {
                    let name = crate::expand::screen_name(n);
                    let size = size_of(l, n).or_else(|| size_of(r, n))?;
                    if size == 1 {
                        return Some(format!("{name}(s) = {}", pick(n)?.1));
                    }
                    let (_, text) = several(names.iter().position(|m| m == n)? + turn, size)?;
                    Some(format!("{name}({}) = {text}", ["s, t", "s, t, r"][size - 2]))
                }).collect::<Vec<_>>().join("、");
                let point = at.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
                let text = |v: f64| crate::critical::num_text(v);
                let point = if point.is_empty() { point } else { format!("{point} で") };
                return Some(format!("反例: {functions} なら、{point}左 {}、右 {}", text(p), text(q)));
            }
        }
    }
    None
}

/// 関数 1 つの導関数 $f^{(n)}(x)$（$\frac{d^n}{dx^n}f(x)$ も）の、名前・階数・文字
fn derivative_of(e: &Expr) -> Option<(String, u8, String)> {
    match e {
        Expr::Apply { name, primes, args } => match args.as_slice() {
            [Expr::Var(v)] => Some((name.clone(), *primes, v.clone())),
            _ => None,
        },
        Expr::Binder { op, var, args, body } if op == "diff" => {
            let times = match args.as_slice() {
                [] => 1,
                [Expr::Num(k)] if (1.0..=6.0).contains(k) && k.fract() == 0.0 => *k as u8,
                _ => return None,
            };
            derivative_of(body).filter(|d| d.2 == *var).map(|(n, k, v)| (n, k + times, v))
        }
        _ => None,
    }
}

/// 決めていない関数の条件の行
#[derive(Default)]
struct Conditions {
    /// $F'(x)=f(x)$ の f は、F′ のこと
    aliases: Vec<Given>,
    /// $f''(x)=-f(x)$・$f(-x)=f(x)$・$f(0)=1$
    held: Held,
    /// 読めない条件（$f(x+y)=f(x)f(y)$）があるか。あれば「一般には偽」とは言わない
    more: bool,
}

/// 条件の行の両辺を読む
fn conditions(rows: Vec<(Expr, Expr)>, names: &[String], given: &[Given]) -> Option<Conditions> {
    let mut out = Conditions::default();
    let mut left = rows;
    loop {
        let mut found = None;
        for (k, (l, r)) in left.iter().enumerate() {
            let (l, r) = (inlined(l, &out.aliases, 0)?, inlined(r, &out.aliases, 0)?);
            if let (Some((p, n, v)), Some((q, 0, w))) = (derivative_of(&l), derivative_of(&r)) {
                if n > 0 && p != q && v == w && names.contains(&q) && out.aliases.iter().all(|a| a.name != q && a.name != p) {
                    found = Some((k, Given { name: q, args: vec![v.clone()], bare: false, body: Expr::Apply { name: p, primes: n, args: vec![Expr::Var(v)] } }));
                    break;
                }
            }
        }
        let Some((k, alias)) = found else { break };
        left.remove(k);
        out.aliases.push(alias);
    }
    for (l, r) in &left {
        // 式で決めた関数 g(x)=x² を使う条件 f'(x)=g(x) は、その式で
        let known: Vec<Given> = given.iter().chain(&out.aliases).map(|g| Given { name: g.name.clone(), args: g.args.clone(), bare: g.bare, body: g.body.clone() }).collect();
        let (l, r) = (inlined(l, &known, 0)?, inlined(r, &known, 0)?);
        if let Some(turn) = held_rows::turn(&l, &r).filter(|t| names.contains(&t.0)) {
            out.held.turns.push(turn);
            continue;
        }
        if held_rows::at_point(&l, &r) {
            out.held.points.push((l, r));
            continue;
        }
        // f''+f=0 は、いちばん高い階の導関数について解く
        let (l, r) = if derivative_of(&l).is_some_and(|d| d.1 > 0) { (l, r) } else { solved(&l, &r).unwrap_or((l, r)) };
        match derivative_of(&l) {
            Some((name, order, var)) if order > 0 && names.contains(&name) && given.iter().all(|g| g.name != name) && out.held.rules.iter().all(|x| x.name != name) => out.held.rules.push(Rule { name, order, var, body: r }),
            _ => out.more = true,
        }
    }
    // 右辺に、同じかより高い階のあるものは、書き直しが終わらない
    let ends = |rule: &Rule| {
        let ok = std::cell::Cell::new(true);
        rule.body.rewrite(&|x| {
            let high = match x {
                Expr::Binder { .. } => true,
                Expr::Apply { name, primes, args } => out.held.rules.iter().any(|r| r.name == *name && (*primes >= r.order || args.len() != 1)),
                _ => false,
            };
            ok.set(ok.get() && !high);
            None
        });
        ok.get()
    };
    if !out.held.rules.iter().all(ends) {
        out.held.rules.clear();
        out.more = true;
    }
    Some(out)
}

/// 合成 $(f\circ g)'(x)$・$(f'\circ g)(x)$・$(f\circ g)'=(f'\circ g)g'$ を、値の式に
fn composed(text: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(text)?;
    let letter = |k: usize| var(&s, k).filter(|n| crate::antiderivatives::GENERAL.contains(&n.as_str()) && !settled(sheet, n));
    // 括弧の始まり → 終わり・中の名前（′ つき）
    let group = |k: usize| -> Option<(usize, Vec<String>)> {
        let end = s.close(k).filter(|_| s.tok(k) == Some(&Tok::LParen))?;
        let (mut at, mut names) = (k + 1, Vec::new());
        loop {
            letter(at)?;
            let after = s.after_primes(at);
            names.push(s.chars(s.start(at), s.end(after - 1)));
            if after == end {
                return (names.len() > 1).then_some((end, names));
            }
            if s.tok(after) != Some(&Tok::Compose) {
                return None;
            }
            at = after + 1;
        }
    };
    if !(0..s.len_tokens()).any(|k| group(k).is_some()) {
        return None;
    }
    let bare = !(0..s.len_tokens()).any(|k| letter(k).is_some() && s.tok(s.after_primes(k)) == Some(&Tok::LParen));
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        if let Some((end, names)) = group(k) {
            let after = s.after_primes(end);
            let times = after - end - 1;
            let (arg, last) = match s.close(after).filter(|_| s.tok(after) == Some(&Tok::LParen)) {
                Some(c) => (s.chars(s.end(after), s.start(c)), c),
                None => ("x".to_string(), after - 1),
            };
            let whole = names.iter().rev().fold(arg.clone(), |inner, n| format!("{n}({inner})"));
            out += &s.chars(from, s.start(k));
            // 導関数は、文字 1 つの点でだけ
            if times > 0 {
                Scan::new(&arg).filter(|a| a.len_tokens() == 1 && var(a, 0).is_some())?;
                out += &format!("(@diff({arg},{times}) {whole})");
            } else {
                out += &format!("({whole})");
            }
            from = s.end(last);
            k = last + 1;
            continue;
        }
        if bare && letter(k).is_some() {
            let after = s.after_primes(k);
            out += &s.chars(from, s.end(after - 1));
            out += "(x)";
            from = s.end(after - 1);
            k = after;
            continue;
        }
        k += 1;
    }
    out += &s.chars(from, s.len());
    Some(out)
}

/// 条件の行があって決まる行だけの答え
pub(super) fn conditional(line: &str, sheet: &Sheet) -> Option<String> {
    let known = |l: &String| l.trim() != line.trim() && (l.contains('\'') || l.contains("@diff(") || l.contains(['=', '>', '<']) && !crate::antiderivatives::general_names(l).is_empty());
    if !sheet.lines.iter().any(known) {
        return None;
    }
    let mut under = false;
    judged(line, sheet, &mut Vec::new(), &mut under).filter(|_| under)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(judged(line, sheet, notes, &mut false).or_else(|| held_rows::symmetry(line, &|n| settled(sheet, n) && !held_rows::relates(&line.split('=').map(str::trim).collect::<Vec<_>>()))))
}

/// 決めていない関数の無い、文字の入った極限 $\lim_{x\to a}\frac{x^n-a^n}{x-a}=na^{n-1}$・$\lim_{x\to0}\frac1x\int_0^x\cos t^2dt=1$。
/// 分子と分母を微分して求め、真のときだけ答える
fn limit_of_known(line: &str, sheet: &Sheet) -> Option<String> {
    if line.matches("@lim(").count() != 1 || line.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦[∞|\'".contains(c)) || line.contains("@forall") || line.contains("@diff(") {
        return None;
    }
    let s = Scan::new(line)?;
    // f(x+h) を、数 f との積とは読まない
    if s.names().iter().any(|n| settled(sheet, n)) || line.contains("@int(") && !definite(&s) || !crate::antiderivatives::general_names(line).is_empty() {
        return None;
    }
    // 文字の無い lim sin x/x=1 は、今までの道が答える
    let letters = s.names().into_iter().filter(|n| !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(_))) && var(&s, k + 2).as_ref() == Some(n))).count();
    if letters == 0 && !line.contains("@int(") {
        return None;
    }
    let (l, r) = line.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let read = |t: &str| crate::parser::parse(t).ok();
    let (l, r) = (read(l)?, read(r)?);
    let limit = |e: &Expr| matches!(e, Expr::Binder { op, .. } if op == "lim");
    if !limit(&l) && !limit(&r) {
        return None;
    }
    let kind = match crate::antiderivatives::general(&l, &r, &[], &Params::new(), &Held::default())? {
        true if letters == 0 => "成り立つ（真）。分子と分母を微分して求めた極限が、もう一方の辺と等しい",
        true => "成り立つ（真）。分子と分母を微分して求めた極限が、もう一方の辺と同じ式（両辺が決まる所で）",
        false if letters == 0 => "成り立たない（偽）。分子と分母を微分して求めた極限が、もう一方の辺と違う",
        false => return None,
    };
    Some(answer(Answer { kind: kind.into(), latex: String::new() }))
}

/// $f^{-1}(f(A))=A$・$f(f^{-1}(B))=B$ のように、大文字 1 つを渡していて、その文字を数に決めていない（像・逆像の文）
fn of_sets(line: &str, sheet: &Sheet) -> bool {
    let c: Vec<char> = line.chars().filter(|c| !c.is_whitespace()).collect();
    (1..c.len().saturating_sub(2)).any(|k| {
        let set = matches!(c[k + 1], 'A'..='E' | 'S' | 'U' | 'V' | 'W' | 'X' | 'Y' | 'Z') && !sheet.params.contains_key(&c[k + 1].to_string());
        c[k] == '(' && c[k + 2] == ')' && set && (c[k - 1].is_alphabetic() || c[k - 1] == ')')
    })
}

/// $q'=\frac{\partial H}{\partial p}$ の行があって、$H=\frac{p^2}{2m}+V(q)$ の $\frac{dH}{dt}$ を聞く行か。$q,p$ の動きが要る（textbook/motions.rs）
fn moved(line: &str, sheet: &Sheet) -> bool {
    if !line.contains("@diff(t") {
        return false;
    }
    let places = ["q", "p", "x", "y", "z", "r", "theta"];
    let others = || sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line.trim());
    let movers: Vec<String> = others().flat_map(|l| crate::textbook::motions::moving(l, "t")).filter(|n| places.contains(&n.as_str())).collect();
    others().filter_map(|l| l.split_once('=')).any(|(head, body)| {
        let name = crate::views::unwritten(head.trim());
        Scan::new(line).is_some_and(|s| s.uses(&name).next().is_some()) && Scan::new(body).is_some_and(|s| s.names().iter().any(|n| movers.contains(n) && *n != name))
    })
}

fn judged(line: &str, sheet: &Sheet, notes: &mut Vec<String>, under: &mut bool) -> Option<String> {
    if line.contains("^(-1)") && of_sets(line, sheet) {
        return None;
    }
    // $\lim_{t\to0}\frac{(X+tH)^2-X^2}t=XH+HX$ の X・H は行列（積の順を保って比べる道が答える）
    if line.contains("@lim(") && Scan::new(line).is_some_and(|s| super::matrix::undecided(&s, sheet)) {
        return None;
    }
    // 場の微分 $\Delta u$・$\nabla u$（any_field.rs・textbook/motions.rs）と、合成の逆写像 $(g\circ f)^{-1}(x)$（textbook/first_order.rs）は、ここでは読めない
    let tight: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    if ["@lap", "@grad", "@div", "@rot", "@curl"].iter().any(|w| line.contains(w)) || tight.contains(")^(-1)(") || moved(line, sheet) {
        return None;
    }
    if let Some(a) = limit_of_known(line.trim(), sheet) {
        return Some(a);
    }
    let mut rest = line.trim();
    let calculus = rest.contains(['\'', '_']) || ["@diff(", "@int", "@lim("].iter().any(|w| rest.contains(w));
    if !rest.contains('=') || rest.starts_with("@arrow") || !calculus && !rest.contains("^(-1)(") && crate::antiderivatives::general_names(rest).is_empty() {
        return None;
    }
    // 引数を書かない行 h=fg・f'=g の下の h'=f'g+fg'・f''=g'
    if let Some((own, lines)) = held_rows::with_arguments(line, sheet) {
        let mut hidden = false;
        let found = judged(&own, &Sheet::new(sheet.params, &lines, &[]), notes, &mut hidden).filter(|t| super::answered(t).is_some_and(|a| a.kind.contains("（真）") || !own.contains("''") && a.kind.contains("（偽）")));
        if found.is_some() {
            *under |= hidden;
            return found;
        }
    }
    // 条件の行を分ける（読む行そのものは、関数を決める行に数えない）
    let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != line.trim()).cloned().collect();
    let (lines, facts) = held_rows::split(&others, line);
    let own = Sheet::new(sheet.params, &lines, &[]);
    let sheet = &own;
    // ∀x,t∈ℝ は、あってもなくても同じ
    let mut everywhere = true;
    while let Some(r) = rest.strip_prefix("@forall(") {
        let Some(end) = crate::views::set_of_sets::matching(&rest["@forall".len()..]) else { return None };
        let head = &r[..end - 1];
        everywhere &= !head.contains(',') && head.split_once('∈').is_none_or(|(_, set)| matches!(set.trim(), "ℝ" | "(0,∞)" | "[0,∞)"));
        rest = r[end..].trim_start();
    }
    // 決めていない H(x) は、階段関数（$H'(x)=\delta(x)$）。$H'(x)=h(x)$ の行があれば、その原始関数
    let primitive = others.iter().any(|l| l.trim_start().starts_with("H'(") && l.contains('=') && !l.contains("dirac") && !l.contains("{delta}"));
    if !primitive && crate::antiderivatives::general_names(rest).iter().any(|n| n == "H" && !settled(sheet, n)) || rest.contains("dirac") {
        return None;
    }
    // 積分の範囲の不等式・端の差を先に開く
    let opened = if rest.contains("@evaldiff(") || rest.contains("@intset(") {
        if crate::antiderivatives::general_names(rest).iter().all(|n| settled(sheet, n)) {
            return None;
        }
        plain_integrals(rest)
    } else {
        Some(rest.to_string())
    };
    let Some(rest) = opened else { return None };
    if rest.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;,⟦[".contains(c)) && !rest.contains("@diff(") && !rest.contains("@int(") && !rest.contains("@lim(") && !rest.contains("_(") || rest.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦[".contains(c)) || rest.contains("@forall") || rest.contains("@exists") || rest.replace(",∞)", "").contains("∞") || rest.contains("@int(") && !crate::generic::Scan::new(&rest).is_some_and(|s| definite(&s) || indefinite(&s)) {
        return None;
    }
    let rest = restored(&rest).unwrap_or(rest);
    // f⁻¹(x) は逆関数
    let (rest, inverses) = held_rows::inverted(&rest, &|n| !settled(sheet, n)).unwrap_or((rest, Vec::new()));
    let rest = composed(&rest, sheet).unwrap_or(rest);
    told(&Asked { rest: &rest, line, everywhere, calculus, facts, inverses }, sheet, notes, under)
}

/// 部分積分の $[f(x)g(x)]_a^b$（`@evaldiff(式,a,b)`）を端の値の差に、長方形の上の積分 $\iint_{[0,1]^2}$ をくり返しの積分に
fn plain_integrals(text: &str) -> Option<String> {
    let mut now = text.to_string();
    for _ in 0..8 {
        let s = Scan::new(&now)?;
        let named = |k: usize, w: &str| matches!(s.tok(k), Some(Tok::Op(o)) if o == w) && s.tok(k + 1) == Some(&Tok::LParen);
        let found = (0..s.len_tokens()).find(|k| named(*k, "evaldiff") || named(*k, "intset"));
        let Some(k) = found else { return Some(now) };
        let end = s.close(k + 1)?;
        let (new, last) = if named(k, "evaldiff") {
            let args = s.arguments(k + 1, end);
            let [body, lo, hi] = args.as_slice() else { return None };
            // 動かす文字は、同じ行の積分の文字
            let mut by: Vec<String> = (0..s.len_tokens()).filter(|j| named(*j, "int")).filter_map(|j| var(&s, j + 2)).collect();
            by.sort();
            by.dedup();
            let [by] = by.as_slice() else { return None };
            let at = |e: &str| crate::basis::replaced(body, by, &format!("({})", e.trim()));
            (format!("(({})-({}))", at(hi)?, at(lo)?), end)
        } else {
            let inside = s.chars(s.end(k + 1), s.start(end));
            let (region, _) = inside.split_once(';')?;
            let ends: Vec<(String, String, String)> = crate::views::split_args(region)?.iter().skip(1).map(|p| {
                let t = p.text.replace("<=", "≤");
                let parts: Vec<&str> = t.split('≤').map(str::trim).collect();
                if let [lo, v, hi] = parts.as_slice() { Some((v.to_string(), lo.to_string(), hi.to_string())) } else { None }
            }).collect::<Option<_>>()?;
            let last = s.close(end + 1).filter(|_| s.tok(end + 1) == Some(&Tok::LParen))?;
            let body = s.chars(s.start(end + 1), s.end(last));
            // 端がほかの積分の文字を使う範囲は、順番を決めない
            if ends.is_empty() || ends.iter().any(|(_, a, b)| [a, b].iter().any(|e| Scan::new(e).is_none_or(|s| ends.iter().any(|x| s.names().contains(&x.0))))) {
                return None;
            }
            (ends.iter().fold(body, |b, (v, lo, hi)| format!("(@int({v},{lo},{hi}){b})")), last)
        };
        now = format!("{}{new}{}", s.chars(0, s.start(k)), s.chars(s.end(last), s.len()));
    }
    None
}

/// どの積分も、文字 1 つと 2 つの端のある定積分 `@int(x,a,b)` か
fn definite(s: &Scan) -> bool {
    (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "int")).all(|k| s.close(k + 1).is_some_and(|end| s.arguments(k + 1, end).len() == 3 && var(s, k + 2).is_some()))
}

/// 偏導関数 $f_x(a,b)$・$f_{xy}$ の形で使っている、関数の名前の文字（$f_t(x)$ は番号 t の関数の列かもしれない）
fn indexed(text: &str) -> Vec<String> {
    let Some(s) = Scan::new(text) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        // 後ろに引数の無い f_(xy) は、1 つの名前として読まれる
        if let Some((n, by)) = var(&s, k).as_deref().and_then(|v| v.split_once('_')) {
            if crate::antiderivatives::GENERAL.contains(&n) && by.len() > 1 && by.chars().all(|c| "xyzt".contains(c)) && !out.iter().any(|o| o == n) {
                out.push(n.to_string());
            }
            continue;
        }
        let Some(n) = var(&s, k).filter(|n| s.tok(k + 1) == Some(&Tok::Sub) && crate::antiderivatives::GENERAL.contains(&n.as_str())) else { continue };
        let Some(end) = s.close(k + 2) else { continue };
        let by: Option<Vec<String>> = (k + 3..end).map(|j| var(&s, j)).collect();
        let Some(by) = by.map(|v| v.concat()).filter(|b| !b.is_empty() && b.chars().all(|c| "xyzt".contains(c))) else { continue };
        let size = if s.tok(end + 1) == Some(&Tok::LParen) { s.close(end + 1).map_or(0, |last| s.arguments(end + 1, last).len()) } else { by.len() };
        if size > 1 && !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

/// 左辺が 1 つの不定積分 `@int(x)(…)` で、ほかに積分の無い行か（条件の行 $F'(x)=f(x)$ の下で読む）
fn indefinite(s: &Scan) -> bool {
    let sign = |k: usize| matches!(s.tok(k), Some(Tok::Op(o)) if o == "int");
    sign(0) && s.close(1) == Some(3) && !(1..s.len_tokens()).any(sign)
}

/// 引数を書かない条件の行 f'=g に、引数 x を補う
pub(super) fn with_argument(text: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(text)?;
    let letter = |k: usize| var(&s, k).is_some_and(|n| crate::antiderivatives::GENERAL.contains(&n.as_str()) && !settled(sheet, &n));
    if (0..s.len_tokens()).any(|k| letter(k) && s.tok(s.after_primes(k)) == Some(&Tok::LParen)) {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in (0..s.len_tokens()).filter(|k| letter(*k)) {
        let end = s.end(s.after_primes(k) - 1);
        out += &format!("{}(x)", s.chars(from, end));
        from = end;
    }
    Some(out + &s.chars(from, s.len()))
}

/// 真偽を見る行
struct Asked<'a> {
    /// 書き方をそろえた文
    rest: &'a str,
    line: &'a str,
    /// どの実数でもの文か
    everywhere: bool,
    /// 微分・積分・極限の記号があるか
    calculus: bool,
    facts: Facts,
    /// 逆関数の名前と、もとの関数
    inverses: Vec<(String, String)>,
}

fn told(asked: &Asked, sheet: &Sheet, notes: &mut Vec<String>, under: &mut bool) -> Option<String> {
    let Asked { rest, line, everywhere, calculus, facts, inverses } = asked;
    let (rest, line, everywhere, calculus) = (*rest, *line, *everywhere, *calculus);
    // 使う定義の行（右辺に、決めていない関数のあるものと、そこから使うもの）
    let unknown = |t: &str| -> Vec<String> { 
        let mut all = crate::antiderivatives::general_names(t);
        // S(f)(2)=… の S は、この行が決める名前
        all.retain(|n| !settled(sheet, n) && !(super::decides(line, n) && crate::parser::definition_head(line).is_none()));
        // f_(xy)=f_(yx) の行そのものは、f を決めていない
        all.extend(indexed(t).into_iter().filter(|n| !sheet.params.contains_key(n) && !sheet.lines.iter().any(|l| l.trim() != line.trim() && super::decides(l, n))));
        all.sort();
        all.dedup();
        all
    };
    let mut names = unknown(&primes(rest, sheet)?);
    for n in inverses.iter().flat_map(|x| [&x.0, &x.1]) {
        if !names.contains(n) {
            names.push(n.clone());
        }
    }
    let mut rows: Vec<(String, Vec<String>, bool, String)> = Vec::new();
    let mut asked: Vec<(String, String)> = facts.equal.clone();
    let mut skipped: Vec<String> = Vec::new();
    let plain = |l: &str| !l.contains('@') || !l.replace("@int(", "").replace("@diff(", "").contains('@') && Scan::new(l).is_some_and(|s| definite(&s));
    for l in sheet.lines.iter().filter(|l| l.trim() != line.trim() && !l.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦[".contains(c)) && plain(l)) {
        let Some((left, right)) = l.split_once('=').filter(|(_, r)| !r.contains('=')) else { continue };
        let head = crate::parser::definition_head(l).filter(|h| !h.1.is_empty());
        let (name, args, bare) = match head {
            Some((n, args)) => (n, args, false),
            None => (crate::views::unwritten(left.trim()), vec!["x".to_string(), "y".to_string()], true),
        };
        if !Scan::new(left).is_some_and(|s| s.len_tokens() == 1 || !bare) {
            // 関数の条件の行 F'(x)=f(x)・f'=g・f(0)=1
            let whole = with_argument(l, sheet).unwrap_or_else(|| l.clone());
            if let Some((a, b)) = whole.split_once('=').filter(|_| !unknown(&whole).is_empty()) {
                asked.push((a.trim().into(), b.trim().into()));
            } else {
                // 引数を書かない条件 $X''=-\lambda X$
                skipped.extend(crate::textbook::motions::moving(l, "#"));
            }
            continue;
        }
        for n in unknown(right) {
            if !names.contains(&n) {
                names.push(n);
            }
        }
        rows.push((name, args, bare, right.trim().to_string()));
    }
    // この行の関数に関わる条件だけ
    let mut kept: Vec<(String, String)> = Vec::new();
    while let Some(k) = asked.iter().position(|c| unknown(&format!("({})-({})", c.0, c.1)).iter().any(|n| names.contains(n))) {
        let c = asked.remove(k);
        for n in unknown(&format!("({})-({})", c.0, c.1)) {
            if !names.contains(&n) {
                names.push(n);
            }
        }
        kept.push(c);
    }
    // f''=-f のように引数を書かない行も、条件があれば f(x) と読む
    let whole = if kept.is_empty() { None } else { with_argument(rest, sheet).filter(|_| !rest.contains(")'")) };
    let rest = whole.as_deref().unwrap_or(rest);
    let uses = |n: &str| Scan::new(rest).is_some_and(|s| (0..s.len_tokens()).any(|k| var(&s, k).is_some_and(|v| v == n || v.split_once('_').is_some_and(|x| x.0 == n))));
    if names.is_empty() || !rows.iter().any(|r| uses(&r.0) && !unknown(&r.3).is_empty()) && unknown(&primes(rest, sheet)?).is_empty() && inverses.is_empty() {
        return None;
    }
    // 名前の決まっていない $x(T)-x(0)$ を、積と読んだまま答えない
    let s = Scan::new(rest)?;
    let foreign = |k: usize| {
        let Some(v) = var(&s, k) else { return false };
        let open = s.after_primes(k);
        let single = s.tok(open) == Some(&Tok::LParen) && s.close(open) == Some(open + 2) && matches!(s.tok(open + 1), Some(Tok::Var(_) | Tok::Num(_)));
        single && !names.contains(&v) && !rows.iter().any(|r| r.0 == v) && (matches!(v.as_str(), "x" | "y" | "z" | "t") || settled(sheet, &v))
    };
    // S(f)(2)=… の S は、関数 f を受け取る作用素
    let operator = |k: usize| {
        let called = var(&s, k).is_some_and(|v| names.contains(&v)) && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1) == Some(k + 3);
        called && var(&s, k + 2).is_some_and(|v| names.contains(&v) || sheet.functions().contains_key(&v))
    };
    if (0..s.len_tokens()).any(|k| foreign(k) || operator(k)) {
        return None;
    }
    let known: Vec<String> = rows.iter().filter(|r| !r.2).map(|r| r.0.clone()).chain(names.iter().cloned()).collect();
    let parse = |t: &str| crate::parser::parse_with(t, &known).ok();
    let given: Vec<Given> = rows.iter().filter_map(|(name, args, bare, right)| Some(Given { name: name.clone(), args: args.clone(), bare: *bare, body: parse(&primes(right, sheet)?)? })).collect();
    let mut given = given;
    let mut rows = Vec::new();
    let mut more = facts.others.iter().any(|l| unknown(l).iter().any(|n| names.contains(n))) || skipped.iter().any(|n| names.contains(n));
    for (a, b) in &kept {
        let (Some(a), Some(b)) = (parse(a), parse(b)) else {
            more = true;
            continue;
        };
        // 公式 (fg)'=f'g+fg' の行は、条件ではない
        let formula = derivative_of(&a).is_none() && matches!(&a, Expr::Binder { op, .. } if op == "diff");
        if !formula && crate::antiderivatives::general(&a, &b, &names, &Params::new(), &Held::default()) != Some(true) {
            rows.push((a, b));
        }
    }
    let Conditions { aliases, mut held, more: other } = conditions(rows, &names, &given)?;
    more |= other;
    for (text, minus) in &facts.signs {
        let Some((n, _)) = crate::parser::definition_head(&format!("{text}=0")).filter(|h| names.contains(&h.0)) else { continue };
        held.signs.push((n, *minus));
    }
    let conditional = !aliases.is_empty() || !held.is_empty();
    held.inverses = inverses.clone();
    *under = conditional;
    // 決めた関数 p(x)=f(x)² についての文か（関数を求める方程式ではない）
    let about = rows_used(&given, rest);
    given.extend(aliases);
    let text = subscripts(&primes(rest, sheet)?, &given)?;
    let (l, r) = text.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let (l, r) = (parse(l)?, parse(r)?);
    // それ自身が条件の行なら、「一般には偽」とは言わない
    more |= inverses.is_empty() && derivative_of(&l).is_some_and(|d| d.1 > 0 && names.contains(&d.0));
    let (l, r) = (inlined(&l, &given, 0)?, inlined(&r, &given, 0)?);
    for g in given.iter().filter(|g| g.args.len() == 1 && !g.bare) {
        if [&l, &r].iter().any(|e| crate::antiderivatives::mentions(e, std::slice::from_ref(&g.name))) && !names.contains(&g.name) {
            held.defined.push((g.name.clone(), g.args[0].clone(), inlined(&g.body, &given, 0)?));
            names.push(g.name.clone());
        }
    }
    // ∫f(g(x))g'(x)dx=F(g(x))+C は、右辺の微分が中身と同じか
    let (l, r) = match l {
        Expr::Binder { op, var, args, body } if op == "int" && args.is_empty() => {
            if !conditional {
                return None;
            }
            (*body, Expr::Binder { op: "diff".into(), var, args: Vec::new(), body: Box::new(r) })
        }
        l => (l, r),
    };
    // lim_{x→a}f(x)=f(a) は、f が連続であること（公式ではない）
    if [&l, &r].iter().any(|e| matches!(e, Expr::Binder { op, body, .. } if op == "lim" && value_of(body).is_some())) {
        return None;
    }
    let (l, r) = partials(&l, &r, &names)?;
    // 微分・積分の無い行 $h(-x)=h(x)$・$f(f^{-1}(x))=x$ は、決めた関数 h・対称の条件・逆関数があるときだけ
    let turned = !held.turns.is_empty();
    let inner = given.iter().any(|g| g.args.len() == 1 && !g.bare && uses(&g.name)) || !held.rules.is_empty() || !held.signs.is_empty();
    // 名前を決める行 J(u)=∫u'(x)²dx・h(x)=f(x)g(x) は、等式ではない（読む行は、一覧から外してある）。f(a)=f(b) と、f の条件の下の f(a)=0 は等式
    let names_it = |h: (String, Vec<String>)| {
        let sides: Vec<&str> = line.split('=').map(str::trim).collect();
        !held_rows::relates(&sides) && !((held.turns.iter().any(|t| t.0 == h.0) || given.iter().any(|g| g.name == h.0)) && h.1.iter().all(|a| held_rows::point_letter(a)))
    };
    // $f^{-1}(f(A))=A$ の大文字は集合かもしれない（集合なら、単射でなければ成り立たない）
    let set_like = |e: &Expr| {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        vars.iter().any(|v| v.len() == 1 && v.chars().all(|c| c.is_ascii_uppercase()) && !sheet.params.contains_key(v) && !names.contains(v))
    };
    if !inverses.is_empty() && !calculus && (set_like(&l) || set_like(&r)) {
        return None;
    }
    if !calculus && !turned && !inner && inverses.is_empty() || crate::parser::definition_head(line).is_some_and(names_it) {
        return None;
    }
    // 値に名前を付ける行 I=∫_0^1 f(x)dx・∫_0^1 f(x)dx=I も
    let letter = |a: &Expr, b: &Expr| matches!(a, Expr::Var(v) if !matches!(v.as_str(), "x" | "y" | "z" | "t" | "s") && !sheet.params.contains_key(v) && !names.contains(v) && !b.uses_var(v));
    // グラフの行 y=f⁻¹(x) も
    let graph = |a: &Expr, b: &Expr| matches!(a, Expr::Var(v) if matches!(v.as_str(), "y" | "z") && !b.uses_var(v));
    if letter(&l, &r) || letter(&r, &l) || graph(&l, &r) {
        return None;
    }
    // 残った名前のうち、使っている関数だけ
    let used = |n: &String| [&l, &r].iter().any(|e| {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || value_of(x).is_some_and(|v| v.0 == n));
            None
        });
        hit.get()
    });
    // 決めた関数 g(x)=xf(x) の式の中・点での値の条件にある f も
    let inside = |n: &String| held.defined.iter().any(|d| crate::antiderivatives::mentions(&d.2, std::slice::from_ref(n)));
    let paired = |n: &String| inverses.iter().any(|(a, b)| n == b && used(a) || n == a && used(b));
    let shown: Vec<String> = names.iter().filter(|n| used(n) || inside(n) || paired(n)).cloned().collect();
    // 条件 f''(x)=q(x)f(x) の q も
    let mut shown = shown;
    while let Some(n) = names.iter().find(|n| !shown.contains(n) && held.rules.iter().any(|r| shown.contains(&r.name) && crate::antiderivatives::mentions(&r.body, std::slice::from_ref(n)))) {
        shown.push(n.clone());
    }
    names.retain(|n| shown.contains(n));
    let (left, right) = (calls(&l, &names), calls(&r, &names));
    if names.is_empty() || !left.0 || !right.0 || !(differentiates(&l, &names) || differentiates(&r, &names)) {
        // $\frac{d^2}{dx^2}f(x)=f''(x)$ は、書き方を変えただけの真の式
        let same = !names.is_empty() && left.0 && right.0 && crate::antiderivatives::general(&l, &r, &names, &Params::new(), &held) == Some(true);
        if same {
            return Some(agreed(&names, conditional, &held));
        }
        if names.is_empty() || !left.0 || !right.0 {
            return None;
        }
        // f(0)=1・f'(x)=f(x) と並べた f''(x)=-f(x) は、もう 1 つの方程式かもしれない
        let equation = derivative_of(&l).is_some_and(|d| d.1 > 0 && names.contains(&d.0) && !held_rows::point_letter(&d.2));
        if !equation && (conditional || about) && crate::antiderivatives::excluded(&l, &r, &names, sheet.params, &held) {
            return Some(answer(Answer { kind: "成り立たない（偽）。条件の行と両立しません（条件を使うと、左右の値が違います）".into(), latex: String::new() }));
        }
        if !equation && !held.rules.is_empty() && !held.points.is_empty() && crate::antiderivatives::general(&l, &r, &names, &Params::new(), &held) == Some(false) {
            return Some(answer(Answer { kind: "成り立たない（偽）。条件の行で決まる関数では、左右の値が違う点があります".into(), latex: String::new() }));
        }
        if more || !everywhere {
            return None;
        }
        // 対称の条件の下の f'(−x)=f'(x)、決めた関数の h(−x)=h(x)、逆関数の公式は、公式として見る
        let composite = left.1 || right.1;
        let formula = !held.signs.is_empty() || about && calculus && held.points.is_empty() && !constant_side(&l, &r, &names) || composite && (about && !calculus || turned && calculus) && !numbers_only(&l, &r, &names) && !constant_side(&l, &r, &names) || !inverses.is_empty() && !(numbers_only(&l, &r, &names) && constant_side(&l, &r, &names));
        if formula {
            if let Some(why) = example(&l, &r, &names, sheet.params, &held) {
                return Some(answer(Answer { kind: format!("一般には成り立たない（偽）。{why}"), latex: String::new() }));
            }
        }
        // f(I_2)=2 の _ は、微分の印でない
        let worded = rest.contains('\'') || ["@diff(", "@int(", "@lim("].iter().any(|w| rest.contains(w)) || !inverses.is_empty();
        let condition = turned || (about || conditional || !inverses.is_empty()) && worded && crate::antiderivatives::general(&l, &r, &names, sheet.params, &held) == Some(false);
        return (condition && (composite || !inverses.is_empty())).then(|| held_rows::demand(&names));
    }
    if rest.contains("@int(") && [&l, &r].iter().any(|e| crate::antiderivatives::crossing(e, sheet.params, &held)) {
        return Some(answer(Answer { kind: "決められません。積分する区間の途中に、被積分関数が値を持たない点があります（原始関数の端の値の差では求められず、広義積分が収束するときだけ値があります）".into(), latex: String::new() }));
    }
    // スライダーの値によらない公式か、今の値でか
    let truth = match crate::antiderivatives::general(&l, &r, &names, &Params::new(), &held) {
        Some(true) => return Some(ordered(agreed(&names, conditional, &held), &l, &r, &names)),
        first if sheet.params.is_empty() => first,
        _ => crate::antiderivatives::general(&l, &r, &names, sheet.params, &held),
    };
    // 積 ∫fg の残る定積分の等式は、式の計算で決まらなくても、反例が見つかれば偽
    if names.iter().any(|n| held.defined.iter().any(|d| d.0 == *n)) && truth.is_none() {
        return None;
    }
    // 反例が無くても、違うと決まったか
    let certain = truth == Some(false);
    let truth = match truth {
        // 点での値の条件と合わない
        Some(false) | None if conditional && crate::antiderivatives::excluded(&l, &r, &names, sheet.params, &held) => {
            return Some(answer(Answer { kind: "成り立たない（偽）。条件の行と両立しません（条件を使うと、左右の値が違います）".into(), latex: String::new() }));
        }
        None if rest.contains("@int(") && held.rules.is_empty() && held.points.is_empty() => false,
        t => t?,
    };
    if truth {
        return Some(ordered(agreed(&names, conditional, &held), &l, &r, &names));
    }
    if more || !everywhere {
        return None;
    }
    // f(x) = 1 + ∫_0^x f(t) dt は、関数を求める積分方程式
    let integral = rest.contains("@int(") || rest.contains("@lim(");
    // 積や合成を微分した左辺 (xf(x))''=… は、関数が 1 つでも、展開の公式の形
    // （$\frac d{dx}y^2=2xy'$ の y は、方程式で決まる関数）
    // 積分の微分・差の商の極限は、書いてあれば公式の形
    let worked = [&l, &r].iter().any(|e| works(e, &names));
    let plain = held.rules.is_empty() && !about;
    // 片側に関数の無い $\int_0^1f(x)\,dx=1$・$(fg)'=0$ は、関数への条件（端が文字の $\int_{-a}^af(x)\,dx=0$ は、公式として見る）
    if plain && (integral || names.len() > 1) && !left.1 && !right.1 && !worked && constant_side(&l, &r, &names) && moving_only(&l, &r, &names) && !balanced(&l, &r) {
        // 決められない式（区分求積の和など）を、条件とも言わない
        if !certain {
            example(&l, &r, &names, sheet.params, &held)?;
        }
        return Some(held_rows::demand(&names));
    }
    let expanded = matches!(&l, Expr::Binder { op, .. } if op == "diff") && expands(&l, &r, &names) && !names.iter().any(|n| matches!(n.as_str(), "x" | "y" | "z"));
    // $\lim_{h\to0}\frac{f(1+h)-f(1)}h=2$・$\int_0^1f(x)\,dx=f(1)$ のように、数の点での値だけの等式も、f への条件
    if plain && (integral || !inverses.is_empty() && constant_side(&l, &r, &names)) && numbers_only(&l, &r, &names) && (rest.contains("@lim(") || !inverses.is_empty() || one_value(&l, &r)) && !balanced(&l, &r) {
        if !certain {
            example(&l, &r, &names, sheet.params, &held)?;
        }
        return Some(held_rows::demand(&names)).filter(|_| conditional || !inverses.is_empty() || !rest.contains("@lim("));
    }
    if !integral && !(names.len() > 1 || left.1 || right.1 || expanded || about || !held.rules.is_empty() || turned) || integral && !about && !worked && [&l, &r].iter().any(|e| lone(e, &names)) {
        return None;
    }
    if !held.rules.is_empty() || !held.points.is_empty() {
        let shown = names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
        return Some(answer(Answer { kind: format!("一般には成り立たない（偽）。条件の行を満たす {shown} でも、1 つの点での値を選ぶと左右が違う"), latex: String::new() }));
    }
    let why = example(&l, &r, &names, sheet.params, &held)?;
    if !integral && names.len() == 1 && !left.1 && !right.1 {
        notes.push(format!("{} を求める方程式としては解いていません", crate::expand::screen_name(&names[0])));
    }
    Some(answer(Answer { kind: format!("一般には成り立たない（偽）。{why}"), latex: String::new() }))
}

/// $(xf)'=f+xf'$・$(f^n)'=nf^{n-1}f'$ のような、積・べきの微分を開く公式の形か。
/// $(x^2f'(x))'=-f(x)$・$(xf)'=x^2f$ は、関数を求める方程式
fn expands(l: &Expr, r: &Expr, names: &[String]) -> bool {
    let found = |e: &Expr, test: &dyn Fn(&Expr) -> bool| {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || test(x));
            None
        });
        hit.get()
    };
    let plain = |x: &Expr| matches!(x, Expr::Apply { name, primes: 0, .. } if names.contains(name));
    let slope = |x: &Expr| matches!(x, Expr::Apply { name, primes, .. } if *primes > 0 && names.contains(name)) || matches!(x, Expr::Binder { op, .. } if op == "diff");
    let curved = |x: &Expr| match x {
        Expr::Bin(BinOp::Pow, a, _) => found(a, &plain),
        Expr::Bin(BinOp::Div, _, b) => found(b, &plain),
        Expr::Call(_, v) => v.iter().any(|a| found(a, &plain)),
        _ => false,
    };
    found(l, &plain) && crate::antiderivatives::mentions(r, names) && (found(r, &slope) || found(l, &curved))
}

/// 決めた名前のどれかを、行が使っているか
fn rows_used(given: &[Given], rest: &str) -> bool {
    Scan::new(rest).is_some_and(|s| (0..s.len_tokens()).filter_map(|k| var(&s, k)).any(|v| given.iter().any(|g| !g.bare && g.name == v)))
}

/// 和の項（引く項なら true）
pub(super) fn terms(e: &Expr, minus: bool, out: &mut Vec<(bool, Expr)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, minus, out);
            terms(b, minus, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            terms(a, minus, out);
            terms(b, !minus, out);
        }
        Expr::Neg(a) => terms(a, !minus, out),
        e => out.push((minus, e.clone())),
    }
}

/// 和の 1 つの項が $\pm f^{(n)}(x)$ なら、移項して $f^{(n)}(x)=\dots$ に
fn solved(l: &Expr, r: &Expr) -> Option<(Expr, Expr)> {
    let mut list = Vec::new();
    terms(l, false, &mut list);
    terms(r, true, &mut list);
    let k = (0..list.len()).filter(|k| derivative_of(&list[*k].1).is_some_and(|d| d.1 > 0)).max_by_key(|k| derivative_of(&list[*k].1).map(|d| d.1))?;
    let (minus, head) = list.remove(k);
    let body = list.into_iter().fold(Expr::Num(0.0), |sum, (m, e)| if m == minus { crate::diff::sub(sum, e) } else { crate::diff::add(sum, e) });
    Some((head, body))
}

fn agreed(names: &[String], conditional: bool, held: &Held) -> String {
    let shown = held_rows::shown(&names.iter().filter(|n| held.defined.iter().all(|d| d.0 != **n)).cloned().collect::<Vec<_>>());
    let which = match (conditional, held.inverses.is_empty()) {
        (true, true) => "条件の行を満たす関数",
        (true, false) => "条件の行を満たし、逆関数のある関数",
        (false, true) => "必要な回数だけ微分できる関数",
        (false, false) => "必要な回数だけ微分できて、逆関数のある関数",
    };
    answer(Answer { kind: format!("成り立つ（真）。{which}なら、どんな {shown} でも、両辺が決まる所で等しい"), latex: String::new() })
}

/// $A(t)$・$X(t)$ が行列の値の関数でもよい書き方なら、積の順を変えて等しくなった公式に、数の値の関数の話であることを足す
fn ordered(mark: String, l: &Expr, r: &Expr, names: &[String]) -> String {
    let matrix = |n: &&String| matches!(n.as_str(), "A" | "B" | "C" | "M" | "N" | "X" | "Y" | "Z");
    let shown = names.iter().filter(matrix).map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
    if shown.is_empty() || held_rows::keeps_order(l, r, names) != Some(false) {
        return mark;
    }
    let Some(a) = super::answered(&mark) else { return mark };
    answer(Answer { kind: format!("{}。{shown} は数の値をとる関数と読みました（行列の値なら、積の順を変えられないので、一般には成り立ちません）", a.kind), latex: a.latex })
}

/// 束縛されていない文字のうち、関数の名前でないもの
fn letters_in(l: &Expr, r: &Expr, names: &[String]) -> Vec<String> {
    let mut free = Vec::new();
    [l, r].iter().for_each(|e| e.collect_vars(&mut free));
    free.retain(|v| !names.contains(v));
    free
}

/// 数の点での値だけの等式か
fn numbers_only(l: &Expr, r: &Expr, names: &[String]) -> bool {
    letters_in(l, r, names).is_empty()
}

/// 束縛されていない文字が、座標と時刻だけか
fn moving_only(l: &Expr, r: &Expr, names: &[String]) -> bool {
    letters_in(l, r, names).iter().all(|v| matches!(v.as_str(), "x" | "y" | "z" | "t" | "s"))
}

/// 決めていない関数が、片側にしか無いか
fn constant_side(l: &Expr, r: &Expr, names: &[String]) -> bool {
    let has = |e: &Expr| {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || value_of(x).is_some_and(|v| names.contains(v.0)));
            None
        });
        hit.get()
    };
    has(l) != has(r)
}

/// 片側だけに積分があり、その中身が関数の値 $f(x)$ そのものか（$\int_0^1f(x)\,dx=f(1)$ は条件、$\int_0^1f'(x)\,dx=f(0)-f(1)$ は公式の間違い）
fn one_value(l: &Expr, r: &Expr) -> bool {
    let bodies = |e: &Expr| {
        let found = std::cell::RefCell::new(Vec::new());
        e.rewrite(&|x| {
            if let Expr::Binder { op, body, .. } = x {
                if op == "int" {
                    found.borrow_mut().push(matches!(&**body, Expr::Apply { primes: 0, args, .. } if matches!(args.as_slice(), [Expr::Var(_)])));
                }
            }
            None
        });
        found.into_inner()
    };
    let (a, b) = (bodies(l), bodies(r));
    a.is_empty() != b.is_empty() && a.iter().chain(&b).all(|p| *p)
}

/// まん中が 0 の区間の積分 $\int_{-1}^1$ があるか（$\int_{-1}^1f(x)\,dx=0$ は、奇関数の公式を f の条件なしで書いたもの）
fn balanced(l: &Expr, r: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    for e in [l, r] {
        e.rewrite(&|x| {
            if let Expr::Binder { op, args, .. } = x {
                hit.set(hit.get() || op == "int" && match args.as_slice() {
                    [Expr::Num(a), Expr::Num(b)] => a + b == 0.0,
                    [Expr::Neg(a), b] => **a == *b,
                    _ => false,
                });
            }
            None
        });
    }
    hit.get()
}

/// 積分を微分しているか、導関数を積分しているか、関数の値の入った商の極限があるか
fn works(e: &Expr, names: &[String]) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Expr::Binder { op, body, .. } = x {
            let inside = |want: &dyn Fn(&Expr) -> bool| {
                let found = std::cell::Cell::new(false);
                body.rewrite(&|y| {
                    found.set(found.get() || want(y));
                    None
                });
                found.get()
            };
            let uses = inside(&|y| value_of(y).is_some_and(|v| names.contains(v.0)));
            hit.set(hit.get() || uses && (op == "diff" && inside(&|y| matches!(y, Expr::Binder { op, .. } if op == "int")) || op == "int" && matches!(&**body, Expr::Apply { primes, .. } if *primes > 0) || op == "lim" && inside(&|y| matches!(y, Expr::Bin(BinOp::Div, ..)))));
        }
        None
    });
    hit.get()
}
