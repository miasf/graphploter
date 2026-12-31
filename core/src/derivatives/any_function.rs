//! 決めていない関数の微分の公式 $(fg)'=f'g+fg'$・$\frac d{dx}f(x^2)=2x\,f'(x^2)$・$\frac{\partial^2}{\partial t^2}f(x-2t)=4\frac{\partial^2}{\partial x^2}f(x-2t)$。
//!
//! $f$ を決める行が無いので、どんな（必要な回数だけ微分できる）関数でも成り立つかを答える。関数の値と導関数を、互いに関係の無い文字とみなして
//! 微分する（[`crate::antiderivatives::general`]）。成り立たないときは、$f(s)=s^2$ などを入れた反例を書く。
//! $u(x,t)=f(x-2t)+g(x+2t)$・$z=f(x^2+y^2)$ の行があれば、$u_{tt}$・$\frac{\partial z}{\partial x}$ はその式の導関数。
//!
//! $f'(x)=2f(x)$・$\frac d{dx}(p(x)u'(x))=-u(x)$ のような、関数を求める方程式かもしれない等式には「成り立たない」と言わない
//! （成り立たないと言うのは、$f(x^2)$ のような合成か、2 つ以上の関数のある微分の公式だけ）

use super::{answer, taken, Answer};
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

fn var(s: &Scan, k: usize) -> Option<String> {
    if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None }
}

/// 引数を書かない公式 $(fg)'=f'g+fg'$ に引数 x を補い、$(\dots)'$ を `(@diff(x) (…))` に
fn primes(text: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(text)?;
    let letter = |k: usize| var(&s, k).filter(|n| crate::antiderivatives::GENERAL.contains(&n.as_str()) && !taken(sheet, n));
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
        let mut found: Vec<String> = (0..s.len_tokens()).filter(|k| letter(*k).is_some()).filter_map(|k| var(&s, s.after_primes(k) + 1).filter(|v| crate::antiderivatives::GENERAL.iter().all(|g| g != v))).collect();
        found.sort();
        found.dedup();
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

/// 決めていない関数の呼び出しを全部見る: 引数が 1 つか・合成 $f(x^2)$ があるか
fn calls(e: &Expr, names: &[String]) -> (bool, bool) {
    let (single, composite) = (std::cell::Cell::new(true), std::cell::Cell::new(false));
    e.rewrite(&|x| {
        if let Expr::Apply { name, args, .. } = x {
            if names.contains(name) {
                single.set(single.get() && args.len() == 1);
                composite.set(composite.get() || !matches!(args.first(), Some(Expr::Var(_))));
            }
        }
        None
    });
    (single.get(), composite.get())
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
            let plain = matches!(inside, Expr::Apply { args, .. } if args.iter().all(|a| matches!(a, Expr::Var(_))));
            let (_, any) = (calls(inside, names), std::cell::Cell::new(false));
            inside.rewrite(&|y| {
                any.set(any.get() || matches!(y, Expr::Apply { name, .. } if names.contains(name)));
                None
            });
            hit.set(hit.get() || op == "diff" && !plain && any.get() || op == "int" && any.get());
        }
        None
    });
    hit.get()
}

/// 積分の外に、座標での値 $f(x)$ があるか
fn lone(e: &Expr, names: &[String]) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| match x {
        Expr::Binder { op, .. } if op == "int" => Some(Expr::Num(0.0)),
        Expr::Apply { name, args, .. } if names.contains(name) => {
            hit.set(hit.get() || matches!(args.first(), Some(Expr::Var(v)) if matches!(v.as_str(), "x" | "y" | "z" | "t" | "s")));
            None
        }
        _ => None,
    });
    hit.get()
}

/// 具体的な関数を入れて、両辺の値がはっきり違う点。文と一緒に
fn example(l: &Expr, r: &Expr, names: &[String], params: &Params) -> Option<String> {
    let s = Expr::Var("s′".into());
    let num = |k: f64| Expr::Num(k);
    let power = |k: f64| Expr::Bin(BinOp::Div, Box::new(Expr::Bin(BinOp::Pow, Box::new(s.clone()), Box::new(num(k + 1.0)))), Box::new(num(k + 1.0)));
    let call = |f: crate::functions::Func| Expr::Call(f, vec![s.clone()]);
    // 関数の原始関数と、関数の書き方
    let choices = [(power(2.0), "s²"), (power(3.0), "s³"), (call(crate::functions::Func::Exp), "e^s"), (Expr::Neg(Box::new(call(crate::functions::Func::Cos))), "sin s")];
    let mut free = Vec::new();
    [l, r].iter().for_each(|e| e.collect_vars(&mut free));
    free.retain(|v| !params.contains_key(v) && !names.contains(v));
    for turn in 0..choices.len() {
        let pick = |n: &str| names.iter().position(|m| m == n).map(|k| &choices[(k + turn) % choices.len()]);
        let Some((a, b)) = crate::antiderivatives::general_filled(l, r, names, params, &|n| pick(n).map(|c| c.0.clone())) else { continue };
        for shift in 0..3 {
            let at: Vec<(String, f64)> = free.iter().enumerate().map(|(k, v)| (v.clone(), ((k + shift) % 3 + 1) as f64)).collect();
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
                let functions = names.iter().filter_map(|n| Some(format!("{}(s) = {}", crate::expand::screen_name(n), pick(n)?.1))).collect::<Vec<_>>().join("、");
                let point = at.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
                let text = |v: f64| crate::critical::num_text(v);
                let point = if point.is_empty() { point } else { format!("{point} で") };
                return Some(format!("反例: {functions} なら、{point}左 {}、右 {}", text(p), text(q)));
            }
        }
    }
    None
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let mut rest = line.trim();
    if !rest.contains('=') || !rest.contains(['\'', '_']) && !rest.contains("@diff(") && !rest.contains("@int") || rest.starts_with("@arrow") {
        return Ok(None);
    }
    // ∀x,t∈ℝ は、あってもなくても同じ
    let mut everywhere = true;
    while let Some(r) = rest.strip_prefix("@forall(") {
        let Some(end) = crate::views::set_of_sets::matching(&rest["@forall".len()..]) else { return Ok(None) };
        let head = &r[..end - 1];
        everywhere &= head.split_once('∈').is_none_or(|(_, set)| matches!(set.trim(), "ℝ" | "(0,∞)" | "[0,∞)"));
        rest = r[end..].trim_start();
    }
    // 決めていない H(x) は、階段関数（$H'(x)=\delta(x)$）
    if crate::antiderivatives::general_names(rest).iter().any(|n| n == "H" && !taken(sheet, n)) || rest.contains("dirac") {
        return Ok(None);
    }
    // 積分の範囲の不等式・端の差を先に開く
    let opened = if rest.contains("@evaldiff(") || rest.contains("@intset(") {
        if crate::antiderivatives::general_names(rest).iter().all(|n| taken(sheet, n)) {
            return Ok(None);
        }
        plain_integrals(rest)
    } else {
        Some(rest.to_string())
    };
    let Some(rest) = opened else { return Ok(None) };
    if rest.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;,⟦[".contains(c)) && !rest.contains("@diff(") && !rest.contains("@int(") || rest.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦[".contains(c)) || rest.contains("@forall") || rest.contains("@exists") || rest.contains("@lim(") || rest.contains("∞") || rest.contains("@int(") && !crate::generic::Scan::new(&rest).is_some_and(|s| definite(&s)) {
        return Ok(None);
    }
    Ok(told(&rest, line, everywhere, sheet))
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

fn told(rest: &str, line: &str, everywhere: bool, sheet: &Sheet) -> Option<String> {
    // 使う定義の行（右辺に、決めていない関数のあるものと、そこから使うもの）
    let unknown = |t: &str| -> Vec<String> { crate::antiderivatives::general_names(t).into_iter().filter(|n| !taken(sheet, n)).collect() };
    let mut names = unknown(&primes(rest, sheet)?);
    let mut rows: Vec<(String, Vec<String>, bool, String)> = Vec::new();
    for l in sheet.lines.iter().filter(|l| l.trim() != line.trim() && !l.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦[@".contains(c))) {
        let Some((left, right)) = l.split_once('=').filter(|(_, r)| !r.contains('=')) else { continue };
        let head = crate::parser::definition_head(l).filter(|h| !h.1.is_empty());
        let (name, args, bare) = match head {
            Some((n, args)) => (n, args, false),
            None => (crate::views::unwritten(left.trim()), vec!["x".to_string(), "y".to_string()], true),
        };
        if !Scan::new(left).is_some_and(|s| s.len_tokens() == 1 || !bare) {
            continue;
        }
        for n in unknown(right) {
            if !names.contains(&n) {
                names.push(n);
            }
        }
        rows.push((name, args, bare, right.trim().to_string()));
    }
    let uses = |n: &str| Scan::new(rest).is_some_and(|s| (0..s.len_tokens()).any(|k| var(&s, k).is_some_and(|v| v == n || v.split_once('_').is_some_and(|x| x.0 == n))));
    if names.is_empty() || !rows.iter().any(|r| uses(&r.0) && !unknown(&r.3).is_empty()) && unknown(&primes(rest, sheet)?).is_empty() {
        return None;
    }
    // 名前の決まっていない $x(T)-x(0)$ を、積と読んだまま答えない
    let s = Scan::new(rest)?;
    let foreign = |k: usize| {
        let Some(v) = var(&s, k) else { return false };
        let open = s.after_primes(k);
        let single = s.tok(open) == Some(&Tok::LParen) && s.close(open) == Some(open + 2) && matches!(s.tok(open + 1), Some(Tok::Var(_) | Tok::Num(_)));
        single && !names.contains(&v) && !rows.iter().any(|r| r.0 == v) && (matches!(v.as_str(), "x" | "y" | "z" | "t") || taken(sheet, &v))
    };
    if (0..s.len_tokens()).any(foreign) {
        return None;
    }
    let known: Vec<String> = rows.iter().filter(|r| !r.2).map(|r| r.0.clone()).chain(names.iter().cloned()).collect();
    let parse = |t: &str| crate::parser::parse_with(t, &known).ok();
    let given: Vec<Given> = rows.iter().filter_map(|(name, args, bare, right)| Some(Given { name: name.clone(), args: args.clone(), bare: *bare, body: parse(&primes(right, sheet)?)? })).collect();
    let text = subscripts(&primes(rest, sheet)?, &given)?;
    let (l, r) = text.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let (l, r) = (inlined(&parse(l)?, &given, 0)?, inlined(&parse(r)?, &given, 0)?);
    // 残った名前のうち、使っている関数だけ
    let used = |n: &String| [&l, &r].iter().any(|e| {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Apply { name, .. } if name == n));
            None
        });
        hit.get()
    });
    names.retain(used);
    let (left, right) = (calls(&l, &names), calls(&r, &names));
    if names.is_empty() || !left.0 || !right.0 || !(differentiates(&l, &names) || differentiates(&r, &names)) {
        // $\frac{d^2}{dx^2}f(x)=f''(x)$ は、書き方を変えただけの真の式
        let same = !names.is_empty() && left.0 && right.0 && crate::antiderivatives::general(&l, &r, &names, &Params::new()) == Some(true);
        return same.then(|| agreed(&names));
    }
    // スライダーの値によらない公式か、今の値でか
    let truth = match crate::antiderivatives::general(&l, &r, &names, &Params::new()) {
        Some(true) => return Some(agreed(&names)),
        first if sheet.params.is_empty() => first,
        _ => crate::antiderivatives::general(&l, &r, &names, sheet.params),
    };
    // 積 ∫fg の残る定積分の等式は、式の計算で決まらなくても、反例が見つかれば偽
    let truth = match truth {
        None if rest.contains("@int(") => false,
        t => t?,
    };
    if truth {
        return Some(agreed(&names));
    }
    // f(x) = 1 + ∫_0^x f(t) dt は、関数を求める積分方程式
    let integral = rest.contains("@int(");
    if !everywhere || !integral && !(names.len() > 1 || left.1 || right.1) || integral && [&l, &r].iter().any(|e| lone(e, &names)) {
        return None;
    }
    let why = example(&l, &r, &names, sheet.params)?;
    Some(answer(Answer { kind: format!("一般には成り立たない（偽）。{why}"), latex: String::new() }))
}

fn agreed(names: &[String]) -> String {
    let shown = names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
    answer(Answer { kind: format!("成り立つ（真）。必要な回数だけ微分できる関数なら、どんな {shown} でも、両辺が決まる所で等しい"), latex: String::new() })
}
