//! 測度の書き方を [`Measure`] に読む（文書 28 の 2.6 の全部の書き方）。
//!
//! | 届く文 | 読み |
//! |---|---|
//! | `mu=2{lambda}+3{delta}_1`・`mu={count}`・`mu=@restrict({lambda},A)`・`nu=f_(*)mu`・`nu=mu∘f^(-1)`・`rho=mu×nu`・`mu={P_X}` | 測度の式（[`Held::Terms`]） |
//! | `mu=abs(nu)`・`mu=nu^(+)`・`mu=nu^(-)` | 全変動・正の部分・負の部分（`jordan.rs`） |
//! | `d mu=e^(-x)dx,x>=0`・`d mu=x y dA`・`d nu=x d mu`・`d mu=2dx+3{delta}_1` | 密度（[`Held::Densities`]） |
//! | `mu((a,b])=F(b)-F(a)` | 区間の大きさの式（[`Held::Cdf`]） |
//! | `mu(A)=@intset((x,y),(x,y)∈A;{d_x})(…)`・`mu(A)={lambda}(A∩B)+{count}(A)`・`mu(A)={lambda}(f^(-1)(A))` | 集合の関数（[`Held::SetFunction`]） |
//!
//! 引き受けるとき（[`held`]）は文と式の形だけを見て、中身は使うときに読む（ほかの定義の名前が、そのときに決まるため）

use std::cell::RefCell;

use super::exprs::{self, mul, num, var};
use super::mass::{self, Kind, Measure, Part, COORDS};
use super::set_of;
use crate::expand::{split_subscript, Expander, Val};
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::views::random::{law_of, Spread};
use crate::views::{split_outside, unwritten, Known};

/// 測度の行の中身（文のまま）
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Held {
    /// 測度の式
    Terms(String),
    /// $d\mu = g\,dx$ の右辺と、後ろの条件
    Densities(String, Vec<String>),
    /// $\mu((a, b]) = \dots$: 端の文字・右辺・端を含まないか
    Cdf([String; 2], String, [bool; 2]),
    /// $\mu(A) = \dots$: 集合の文字と右辺
    SetFunction(String, String),
}

/// 定義・スライダーが無ければ、いつもルベーグ測度と読む名前
const LEBESGUE: [&str; 4] = ["lambda", "m", "mu", "nu"];
/// 微分の書き方と次元（長いものから）
const DIFFERENTIALS: [(&str, usize); 10] =
    [("dxdydz", 3), ("dx dy dz", 3), ("dx dy", 2), ("dy dx", 2), ("dxdy", 2), ("dydx", 2), ("dA", 2), ("dV", 3), ("dx", 1), ("dt", 1)];

/// 名前が、ほかの行で決めてあるか（測度の行のほか）
pub(super) fn taken(name: &str, line: &str, known: &Known) -> bool {
    known.params.contains_key(name)
        || known.lines.iter().any(|l| {
            let Some((left, _)) = l.split_once('=') else { return false };
            let left = left.trim();
            *l != line && (unwritten(left) == name || left.split_once('(').is_some_and(|(h, _)| unwritten(h) == name && !h.trim().ends_with('_')))
        })
}

/// 数字の付いた δ（`{delta}_1` は字句で `delta1`）
fn delta_point(name: &str) -> Option<f64> {
    match split_subscript(name) {
        Some(("delta", d)) => d.parse().ok(),
        _ => None,
    }
}

/// 増分の測度の名前 `mu_F` の F
fn increment_name(name: &str) -> Option<&str> {
    name.strip_prefix("mu_").filter(|f| f.chars().next().is_some_and(char::is_alphabetic))
}

/// `dF`・`dF(x)` で終わる項の、係数の文と F（`function` は、1 変数の関数として決めた名前か）
fn increment_term<'t>(term: &'t str, function: &dyn Fn(&str) -> bool) -> Option<(&'t str, String)> {
    let t = term.trim_end();
    let bare = t.strip_suffix(')').and_then(|t| t.rsplit_once('(')).filter(|(_, v)| v.trim().len() == 1 && v.trim().starts_with(|c: char| c.is_ascii_lowercase())).map_or(t, |(h, _)| h).trim_end();
    let (head, name) = t[..bare.len()].char_indices().rev().filter(|(_, c)| *c == 'd').find_map(|(k, _)| {
        let name = unwritten(bare[k + 1..].trim());
        let word = !name.is_empty() && name.chars().all(char::is_alphanumeric);
        (word && function(&name)).then(|| (&t[..k], name))
    })?;
    // `add F` のような、名前の途中の d ではない
    let apart = !head.ends_with(|c: char| c.is_alphabetic() || c == '{' || c == '_') || head.ends_with(' ') || head.chars().last().is_some_and(|c| matches!(c, 'x' | 'y' | 'z')) && !head.trim_end_matches(['x', 'y', 'z']).ends_with(char::is_alphabetic);
    apart.then_some((head, name))
}

/// 行に、1 変数の関数 `name(x)=…` の定義があるか
fn defined_function(name: &str, known: &Known) -> bool {
    !known.params.contains_key(name)
        && known.lines.iter().any(|l| {
            let head = l.split_once('=').and_then(|(l, _)| l.trim().strip_suffix(')')).and_then(|l| l.split_once('('));
            head.is_some_and(|(h, v)| unwritten(h) == name && v.trim().chars().count() == 1)
        })
}

/// 式の形が測度か（`free` は、決めていない λ などの名前か・測度の行の名前か）
fn shaped(e: &Expr, free: &dyn Fn(&str) -> bool) -> bool {
    let go = |e: &Expr| shaped(e, free);
    match e {
        Expr::Var(n) => free(n),
        Expr::Index { name, index } => free(name) && super::compare::part_name(index).is_some(),
        Expr::Neg(a) => go(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => go(a) && go(b),
        Expr::Bin(BinOp::Mul, a, b) => go(a) != go(b),
        Expr::Bin(BinOp::Div, a, b) => go(a) && !go(b),
        Expr::Binder { op, .. } if op == "increment" => true,
        Expr::Binder { op, body, .. } => op == "sum" && go(body),
        Expr::Op { op, args } => match op.as_str() {
            "pointmass" => true,
            // 全変動・正の部分・負の部分（文書 36 の RG4）
            "absmeasure" | "posmeasure" | "negmeasure" => args.first().is_some_and(go),
            "pushforward" | "restrict" => true,
            "compose" => args.first().is_some_and(go),
            "cross" => args.iter().all(go),
            _ => false,
        },
        _ => false,
    }
}

/// 1 文字か、書体の付いた 1 つの名前
pub(super) fn name_of(text: &str) -> Option<String> {
    let t = text.trim();
    let name = unwritten(t);
    let word = !name.is_empty() && name.chars().all(char::is_alphanumeric) && !name.starts_with(|c: char| c.is_ascii_digit());
    let bare = |s: &str| s.replace([' ', '{', '}'], "");
    let same = bare(&crate::views::written(&name)) == bare(t);
    (word && same && crate::expand::definable(&name)).then_some(name)
}

/// 行を測度の行と読めれば、名前と中身（全部の行で呼ばれるので、文字の並びで早く返す）
pub(super) fn held(line: &str, known: &Known) -> Option<(String, Held)> {
    let (left, right) = line.split_once('=')?;
    if left.ends_with(['<', '>', '!', ':']) || right.contains(['⇔', '⇒', '∼']) {
        return None;
    }
    let (left, right) = (left.trim(), right.trim());
    let fresh = |n: &String| !known.params.contains_key(n);
    // dμ = …
    if let Some(rest) = left.strip_prefix("d ") {
        let name = rest.split_once('(').map_or(rest, |(n, _)| n);
        let name = name_of(name).filter(fresh)?;
        // 別の行が決めている名前の dη = … は、密度の定義でなく、微分形式の等式（文書 39）
        let head = format!("{}=", crate::views::written(&name));
        if known.lines.iter().any(|l| l.replace(' ', "").starts_with(&head)) {
            return None;
        }
        let mut parts = split_outside(right, ',')?.into_iter().map(|a| a.text);
        let density = parts.next()?;
        let increment = || terms(&density, &|n| defined_function(n, known)).iter().any(|t| matches!(t.1, Some(Differential::Increment(_))));
        return (has_differential(&density) || increment()).then(|| (name, Held::Densities(density, parts.collect())));
    }
    // μ((a,b]) = …・μ(A) = …
    if let Some((head, inner)) = left.strip_suffix(')').and_then(|l| l.split_once('(')) {
        let name = name_of(head).filter(fresh)?;
        if let (Some(open), Some(close)) = (inner.chars().next(), inner.chars().last()) {
            if matches!(open, '(' | '[') && matches!(close, ')' | ']') && inner.chars().count() > 3 {
                let ends = split_outside(&inner[1..inner.len() - 1], ',')?;
                let [a, b] = ends.as_slice() else { return None };
                let letter = |t: &str| t.chars().count() == 1 && t.chars().all(|c| c.is_ascii_lowercase());
                if letter(&a.text) && letter(&b.text) && a.text != b.text {
                    return Some((name, Held::Cdf([a.text.clone(), b.text.clone()], right.into(), [open == '(', close == ')'])));
                }
                return None;
            }
        }
        let set = inner.trim();
        let letter = set.chars().count() == 1 && set.chars().all(|c| c.is_ascii_uppercase());
        // 集合の関数: 右辺が、その集合の上の積分か、集合の測度
        let marks = [format!("∈{set};"), format!("({set})"), format!("({set}∩"), format!("∩{set})")];
        let measured = (right.contains("@intset(") && right.contains(&marks[0]))
            || (["{lambda}", "{count}", "{length}", "{area}"].iter().any(|n| right.contains(n)) || known.claims.iter().any(|c| c.label == super::LABEL && right.contains(&crate::views::written(c.name()))))
                && marks[1..].iter().any(|m| right.replace(' ', "").contains(m));
        return (letter && fresh(&set.to_string()) && measured).then(|| (name, Held::SetFunction(set.into(), right.into())));
    }
    // μ = 測度の式
    let quick = ["lambda", "count", "delta", "@pointmass", "@restrict", "_(*)", "{P_", "{mu_"].iter().any(|m| right.contains(m)) || known.claims.iter().any(|c| c.label == super::LABEL);
    if !quick {
        return None;
    }
    let name = name_of(left).filter(fresh)?;
    let e = crate::parser::parse_with(right, &known.claims.parser_names()).ok()?;
    let free = |n: &str| match n {
        "lambda" | "count" => !taken(n, line, known),
        n if delta_point(n).is_some() => !taken(n, line, known) && !known.params.contains_key("delta"),
        n if increment_name(n).is_some_and(|f| defined_function(f, known)) => !taken(n, line, known) && !known.params.contains_key(n),
        n if n.starts_with("P_") => known.claims.get(&n[2..]).is_some() && !known.params.contains_key(n),
        n => known.claims.get(n).is_some_and(|c| c.label == super::LABEL),
    };
    // b = 2λ の λ は、これからスライダーにする文字のことが多い（「スライダーを追加」を出す）。μ = 2λ・P = 2λ は測度
    let letter = split_subscript(&name).map_or(name.as_str(), |(h, _)| h);
    if only_lebesgue(&e) && letter.len() == 1 && letter.starts_with(|c: char| c.is_ascii_lowercase()) {
        return None;
    }
    shaped(&e, &free).then(|| (name, Held::Terms(right.into())))
}

/// 測度らしいものが、決めていない λ・μ・ν・m のほかに無い式か（δ・#・写像・制限・積が無い）
pub(super) fn only_lebesgue(e: &Expr) -> bool {
    match e {
        Expr::Var(n) => LEBESGUE.contains(&n.as_str()) || !(n == "count" || n.starts_with("P_") || delta_point(n).is_some() || increment_name(n).is_some()),
        Expr::Neg(a) => only_lebesgue(a),
        Expr::Bin(_, a, b) => only_lebesgue(a) && only_lebesgue(b),
        Expr::Op { op, .. } => !matches!(op.as_str(), "pointmass" | "pushforward" | "restrict" | "compose" | "cross" | "absmeasure" | "posmeasure" | "negmeasure"),
        Expr::Binder { op, .. } if op == "increment" => false,
        Expr::Binder { body, .. } => only_lebesgue(body),
        _ => true,
    }
}

/// 微分の書き方（`dx`・`d {lambda}`）で終わる項があるか
fn has_differential(text: &str) -> bool {
    terms(text, &|_| false).iter().any(|t| t.1.is_some())
}

/// 項の微分: 長さ・面積の次元か、測度の式の文
#[derive(Debug, Clone, PartialEq)]
enum Differential {
    Plain(usize),
    Of(String),
    /// 関数の増分 $dF$
    Increment(String),
}

/// $d\mu$ の右辺を項に分ける: 係数の文と、微分（無ければ、測度の式の項）
fn terms(text: &str, function: &dyn Fn(&str) -> bool) -> Vec<(String, Option<Differential>)> {
    let mut out = Vec::new();
    let mut from = 0;
    let mut depth = 0i32;
    let mut before = ' ';
    let mut cuts = Vec::new();
    for (k, c) in text.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' | '{' => depth += 1,
            ')' | ']' | '⦄' | '⟧' | '}' => depth -= 1,
            '+' | '-' if depth == 0 && before != ' ' && !"*/^+-".contains(before) => cuts.push(k),
            _ => {}
        }
        if !c.is_whitespace() {
            before = c;
        }
    }
    cuts.push(text.len());
    for k in cuts {
        let part = text[from..k].trim();
        let increment = || increment_term(part, function).map(|(c, f)| (c.trim().to_string(), Differential::Increment(f)));
        if let Some((c, d)) = increment().or_else(|| differential(part)) {
            out.push((c, Some(d)));
            from = k;
        } else if k == text.len() && !part.is_empty() {
            out.push((part.to_string(), None));
        }
        // 微分の無い項は、次の項とまとめる（1 + x dx は (1 + x) dx）
    }
    out
}

fn differential(term: &str) -> Option<(String, Differential)> {
    let t = term.trim();
    // d λ・d mu・d {mu}_1
    if let Some(k) = t.rfind("d ") {
        let (head, name) = (&t[..k], t[k + 2..].trim());
        let alone = !head.ends_with(|c: char| c.is_alphanumeric() || c == '{' || c == '_') || head.ends_with(|c: char| c.is_ascii_digit());
        if alone && name_of(name).is_some() {
            return Some((head.trim().into(), Differential::Of(name.into())));
        }
    }
    DIFFERENTIALS.iter().find_map(|(d, k)| t.strip_suffix(d).map(|h| (h.trim().to_string(), Differential::Plain(*k))))
}

// ---------------------------------------------------------------------------
// 測度の値
// ---------------------------------------------------------------------------

thread_local! {
    /// 読んでいる測度の名前（自分自身を使う定義を見つける）
    static INSIDE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn parse(text: &str) -> Result<Expr, String> {
    crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())
}

/// 集合の関数の右辺を読む（`set` は集合の文字。$\lambda(A)$ の括弧を、積でなく集合と読む）
pub(super) fn parse_body(text: &str, set: &str, mut names: Vec<String>) -> Result<Expr, String> {
    names.push(format!("{set}{}", crate::parser::notation::LETTER));
    crate::parser::parse_with(text, &names).map_err(|e| e.to_string())
}

/// 名前を決めた測度の行の値
fn of_name(x: &mut Expander, name: &str) -> Result<Measure, String> {
    let claim = x.defs.views.used(name, x.params).ok_or("内部エラー: 測度の名前")?;
    let held = claim.data.as_ref().and_then(|d| d.downcast_ref::<Held>()).ok_or("内部エラー: 測度の行の形")?;
    // 自分を使う自己相似の等式 μ = ½f_*μ + ½g_*μ（文書 41 の CG1）
    if let Held::Terms(text) = held {
        if let Some(m) = super::selfsimilar::of_equation(x, name, &parse(text)?)? {
            return Ok(m);
        }
    }
    if INSIDE.with(|s| s.borrow().iter().any(|n| n == name)) {
        return Err(format!("測度 {name} の定義が、自分自身を使っています"));
    }
    INSIDE.with(|s| s.borrow_mut().push(name.into()));
    let out = of_held(x, held);
    INSIDE.with(|s| s.borrow_mut().pop());
    out
}

/// 測度の行の中身の値
pub(super) fn of_held(x: &mut Expander, held: &Held) -> Result<Measure, String> {
    match held {
        Held::Terms(text) => of_expr(x, &parse(text)?),
        Held::Densities(text, conds) => {
            let mut out = Measure::default();
            let functions = |n: &str| crate::expand::function_arity(n) == Some(1);
            for (coefficient, d) in terms(text, &functions) {
                let Some(d) = d else {
                    out = out.plus(of_expr(x, &parse(&coefficient)?)?);
                    continue;
                };
                let sign = coefficient.trim_start_matches('+').trim();
                let g = match sign {
                    "" => num(1.0),
                    "-" => num(-1.0),
                    t => parse(t)?,
                };
                let base = match d {
                    Differential::Plain(k) => Measure::of(Kind::Density(num(1.0)), k),
                    Differential::Of(name) => of_expr(x, &parse(&name)?)?,
                    Differential::Increment(f) => super::increment::of_name(x, &f)?,
                };
                out = out.plus(weighted(x, base, &g)?);
            }
            if conds.is_empty() {
                return Ok(out);
            }
            let dim = out.dim().max(1);
            let mut all = Vec::new();
            for c in conds {
                all.push(crate::parser::parse_formula(c, &crate::expand::names()).map_err(|e| e.to_string())?);
            }
            Ok(out.on(&place(Formula::And(all), dim)))
        }
        Held::Cdf(ends, text, open) => match parse(text)? {
            // C(b) − C(a) の C がカントール関数を使うなら、増分の測度
            Expr::Bin(BinOp::Sub, b, a) if matches!((&*a, &*b), (Expr::Apply { name: f, primes: 0, args: p }, Expr::Apply { name: g, primes: 0, args: q }) if f == g && *p == [var(&ends[0])] && *q == [var(&ends[1])] && super::increment::is_singular(x, f)) => {
                let Expr::Apply { name, .. } = *a else { return Err("内部エラー: 分布関数の形".into()) };
                super::increment::of_name(x, &name)
            }
            size => Ok(Measure::of(Kind::Cdf { ends: ends.clone(), size, open: *open }, 1)),
        },
        Held::SetFunction(set, text) => of_set_function(x, set, &parse_body(text, set, crate::expand::names())?),
    }
}

/// 条件の成り立つ所の集合
fn place(f: Formula, dim: usize) -> SetE {
    let names = &COORDS[..dim.min(3)];
    let point = if dim == 1 { var("x") } else { Expr::Tuple(names.iter().map(|n| var(n)).collect()) };
    SetE::Builder { point, cond: Box::new(f) }
}

/// 積の因子に分ける
fn factors<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, out);
            factors(b, out);
        }
        e => out.push(e),
    }
}

/// 指示関数の因子 $\mathbf 1_S(x)$ の条件
fn indicator(e: &Expr) -> Option<Formula> {
    let Expr::Op { op, args } = e else { return None };
    if op != "indicator" && op != "iverson" {
        return None;
    }
    let [Expr::Op { op: cases, args }] = args.as_slice() else { return None };
    let [Expr::Op { args: case, .. }, Expr::Num(0.0)] = args.as_slice() else { return None };
    let (Expr::Num(1.0), conds) = case.split_first().filter(|_| cases == "cases")? else { return None };
    let one = |e: &Expr| match e {
        Expr::Cond(f) => Some((**f).clone()),
        Expr::Op { op, .. } if op.starts_with("rel:") => Some(Formula::Chain(crate::parser::chain_of_rel(e.clone()))),
        _ => None,
    };
    conds.iter().map(one).collect::<Option<Vec<_>>>().map(Formula::And)
}

/// 測度に、関数 $g$（座標の式。指示関数の因子は制限にする）を掛ける
fn weighted(x: &mut Expander, m: Measure, g: &Expr) -> Result<Measure, String> {
    let mut all = Vec::new();
    factors(g, &mut all);
    let (marks, rest): (Vec<_>, Vec<_>) = all.into_iter().map(|f| (indicator(f), f)).partition(|(i, _)| i.is_some());
    let g = rest.into_iter().map(|(_, f)| f.clone()).reduce(mul).unwrap_or(num(1.0));
    let conds: Vec<Formula> = marks.into_iter().filter_map(|(i, _)| i).collect();
    let g = match x.val(&g)? {
        Val::S(e) if !matches!(e, Expr::Tuple(_) | Expr::List(..)) => e,
        // 関数の名前だけの密度（dμ = f dx）
        Val::Fn { arity, body } if arity <= 3 => crate::expand::apply_body(&body, &COORDS.map(var)[..arity]),
        _ => return Err("測度の密度は、数の式にしてください".into()),
    };
    let used = COORDS.iter().rposition(|n| g.uses_var(n)).map_or(0, |k| k + 1);
    if let Some(e) = crate::eval::param_error_in(&g, &COORDS, x.params) {
        return Err(e);
    }
    let mut out = m;
    for p in &mut out.parts {
        if used == 0 {
            p.scale = mul(g.clone(), p.scale.clone());
            continue;
        }
        if p.dim == 0 {
            p.dim = used;
        } else if used > p.dim {
            return Err(format!("密度に {} がありますが、もとの測度の座標は {} までです", COORDS[used - 1], COORDS[p.dim - 1]));
        }
        let at = |at: &[Expr]| g.substitute(&|v: &str| COORDS.iter().position(|n| *n == v).and_then(|k| at.get(k).cloned()));
        match &mut p.kind {
            Kind::Density(h) => *h = mul(g.clone(), h.clone()),
            Kind::Point(a) => p.scale = mul(at(a), p.scale.clone()),
            Kind::Points { weight, at: a, .. } => *weight = mul(at(a), weight.clone()),
            Kind::Increment { weight, .. } | Kind::Similar { weight, .. } => *weight = mul(g.clone(), weight.clone()),
            _ => return Err("密度を掛けられるのは、λ・点の重みと、その和の測度です".into()),
        }
    }
    if !conds.is_empty() {
        let dim = out.dim().max(1);
        out = out.on(&place(Formula::And(conds), dim));
    }
    Ok(out)
}

/// 式を測度に読む。測度でなければ誤り
pub(crate) fn of_expr(x: &mut Expander, e: &Expr) -> Result<Measure, String> {
    let not = || Err("測度の式は、2λ + 3δ_1・f_*μ・μ|_A・μ × ν の形で書いてください".to_string());
    match e {
        Expr::Var(n) => {
            if super::capacity::is_capacity(x, e) {
                return Err(super::capacity::not_a_measure(n));
            }
            if x.defs.views.get(n).is_some_and(|c| c.label == super::LABEL) {
                return of_name(x, n);
            }
            if let Some(d) = delta_point(n) {
                return Ok(Measure::of(Kind::Point(vec![num(d)]), 1));
            }
            if n == "count" {
                return Ok(Measure::of(Kind::Count, 0));
            }
            if let Some(name) = n.strip_prefix("P_") {
                return distribution(x, name);
            }
            if let Some(f) = increment_name(n).filter(|f| x.defs.get(n).is_none() && super::increment::is_function(x, f)) {
                return super::increment::of_name(x, f);
            }
            if LEBESGUE.contains(&n.as_str()) && x.defs.get(n).is_none() {
                let assumed = matches!(n.as_str(), "mu" | "nu").then(|| if n == "mu" { "μ".to_string() } else { "ν".to_string() });
                return Ok(Measure { assumed, ..Measure::lebesgue() });
            }
            // F(dx) は、関数 F の増分
            if super::increment::is_function(x, n) {
                return super::increment::of_name(x, n);
            }
            Err(format!("測度 {n} を決める行がありません（{n} = 2λ + 3δ_1 のような行を足してください）"))
        }
        // ルベーグ分解の部分 ν_ac・ν_s（文書 41 の CG1）
        Expr::Index { name, index } if super::compare::part_name(index).is_some() => {
            let m = of_expr(x, &var(name))?;
            super::compare::part(x, &m, super::compare::part_name(index).unwrap_or_default())
        }
        Expr::Neg(a) => Ok(of_expr(x, a)?.scaled(&num(-1.0))),
        Expr::Bin(BinOp::Add, a, b) => Ok(of_expr(x, a)?.plus(of_expr(x, b)?)),
        Expr::Bin(BinOp::Sub, a, b) => Ok(of_expr(x, a)?.plus(of_expr(x, b)?.scaled(&num(-1.0)))),
        Expr::Bin(BinOp::Div, a, b) => {
            let m = of_expr(x, a)?;
            weighted(x, m, &exprs::div(num(1.0), (**b).clone()))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (m, c) = if is_measure(x, b) { (of_expr(x, b)?, a) } else { (of_expr(x, a)?, b) };
            weighted(x, m, c)
        }
        Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
            ("pointmass", [p]) => {
                let at = match x.scalar(p)? {
                    Expr::Tuple(v) if v.len() <= 3 => v,
                    Expr::Tuple(_) | Expr::List(..) => return Err("点の重み δ_a の a は、数か点 (a, b) にしてください".into()),
                    e => vec![e],
                };
                let dim = at.len();
                Ok(Measure::of(Kind::Point(at), dim))
            }
            ("absmeasure" | "posmeasure" | "negmeasure", [m]) => {
                let m = of_expr(x, m)?;
                super::jordan::split(x, &m, super::jordan::Side::of(op).ok_or("内部エラー: 測度の部分")?)
            }
            ("restrict", [m, s]) => {
                let s = set_of(s).ok_or("制限 μ|_A の A は、集合にしてください")?.clone();
                Ok(of_expr(x, m)?.on(&super::lebesgue::named(&s)))
            }
            ("pushforward", [Expr::Var(f), m]) => {
                let m = of_expr(x, m)?;
                pushed(x, f, m)
            }
            ("compose", [m, Expr::Bin(BinOp::Pow, f, k)]) if k.is_minus_one() => {
                let Expr::Var(f) = &**f else { return not() };
                let m = of_expr(x, m)?;
                pushed(x, f, m)
            }
            ("cross", [a, b]) => {
                let (a, b) = (of_expr(x, a)?, of_expr(x, b)?);
                if a.dim() > 1 || b.dim() > 1 {
                    return Err("積 μ × ν は、数直線の測度どうしだけ使えます".into());
                }
                let parts = a.parts.iter().flat_map(|p| b.parts.iter().map(move |q| mass::product_part(p, q))).collect();
                Ok(Measure { parts, assumed: a.assumed.or(b.assumed) })
            }
            _ => not(),
        },
        Expr::Binder { op, var: n, args, body } if op == "sum" => sum(x, n, args, body),
        Expr::Binder { op, var: v, body, .. } if op == "increment" => super::increment::of_binder(x, v, body),
        _ => not(),
    }
}

/// 式が測度か（係数と見分ける）
pub(super) fn is_measure(x: &Expander, e: &Expr) -> bool {
    shaped(e, &|n: &str| {
        if x.params.contains_key(n) {
            return false;
        }
        x.defs.views.get(n).is_some_and(|c| c.label == super::LABEL)
            || (x.defs.get(n).is_none() && (LEBESGUE.contains(&n) || n == "count" || delta_point(n).is_some() || n.strip_prefix("P_").is_some_and(|r| x.defs.views.get(r).is_some()) || increment_name(n).is_some_and(|f| super::increment::is_function(x, f))))
    })
}

/// $\sum_n c_n\,\mu_n$: 終わりのある和は 1 つずつ、終わりの無い和は点の重みだけ
fn sum(x: &mut Expander, n: &str, args: &[Expr], body: &Expr) -> Result<Measure, String> {
    let [lo, hi] = args else { return Err("測度の Σ は、Σ_{n=1}^{∞} の形で書いてください".into()) };
    let from = x.integer(lo, "Σ の始まり")?;
    let to = if hi.infinity_sign() == Some(1) { None } else { Some(x.integer(hi, "Σ の終わり")?) };
    if to.is_some_and(|t| t < from) {
        return Ok(Measure::default());
    }
    // 係数 × δ_{a(n)} なら、番号の列のまま
    let mut all = Vec::new();
    factors(body, &mut all);
    let points: Vec<usize> = (0..all.len()).filter(|k| matches!(all[*k], Expr::Op { op, .. } if op == "pointmass")).collect();
    let measures = all.iter().filter(|e| is_measure(x, e)).count();
    if let ([k], 1) = (points.as_slice(), measures) {
        let Expr::Op { args: p, .. } = all[*k] else { return Err("内部エラー: 点の重み".into()) };
        let at = match &p[0] {
            Expr::Tuple(v) => v.clone(),
            e => vec![e.clone()],
        };
        let weight = all.iter().enumerate().filter(|(j, _)| j != k).map(|(_, e)| (*e).clone()).reduce(mul).unwrap_or(num(1.0));
        let dim = at.len();
        return Ok(Measure::of(Kind::Points { n: n.into(), from, to, weight, at }, dim));
    }
    // (1/2^n) の割り算の形 δ/2^n など
    if let Expr::Bin(BinOp::Div, a, b) = body {
        return sum(x, n, args, &mul(exprs::div(num(1.0), (**b).clone()), (**a).clone()));
    }
    let Some(to) = to else { return Err("∞ までの測度の Σ は、点の重み c_n δ_{a_n} の和だけ使えます".into()) };
    let job = crate::timing::job();
    let mut out = Measure::default();
    for k in from..=to {
        let one = body.substitute(&|v: &str| (v == n).then(|| num(k as f64)));
        out = out.plus(of_expr(x, &one)?);
        if k % 64 == 0 && job.out_of_time() {
            return Err(format!("測度の Σ の項が多すぎます（{} 個。n = {k} まで読みました）", to - from + 1));
        }
    }
    Ok(out)
}

/// 写した測度 $f_*\mu$
fn pushed(x: &mut Expander, f: &str, m: Measure) -> Result<Measure, String> {
    let (arity, body) = match x.def_value(f)? {
        Some(Val::Fn { arity, body }) => (arity, body),
        _ => return Err(format!("写した測度 {f}_*μ の {f} は、関数の名前にしてください（{f}(x) = x² のような行を足してください）")),
    };
    let own = m.dim().max(1);
    if arity > 3 || (m.dim() != 0 && arity != own) {
        return Err(format!("{f} の引数は {arity} 個ですが、もとの測度は {own} 次元です"));
    }
    let body = crate::expand::apply_body(&body, &COORDS.map(var)[..arity]);
    let map = match body {
        Expr::Tuple(v) => v,
        e => vec![e],
    };
    Ok(mapped(m, &map, arity))
}

/// 測度の部分ごとに写す（点の重みは点を写すだけ）
fn mapped(m: Measure, map: &[Expr], arity: usize) -> Measure {
    let dim = map.len();
    let at = |p: &[Expr]| -> Vec<Expr> { map.iter().map(|e| e.substitute(&|v: &str| COORDS.iter().position(|n| *n == v).and_then(|k| p.get(k).cloned()))).collect() };
    let parts = m
        .parts
        .into_iter()
        .map(|mut p| {
            if p.on.is_none() {
                match &mut p.kind {
                    Kind::Point(a) => {
                        *a = at(a);
                        p.dim = dim;
                        return p;
                    }
                    Kind::Points { at: a, .. } => {
                        *a = at(a);
                        p.dim = dim;
                        return p;
                    }
                    _ => {}
                }
            }
            if p.dim == 0 {
                p.dim = arity;
            }
            Part::new(Kind::Image { map: map.to_vec(), of: Box::new(Measure { parts: vec![p], assumed: None }) }, dim)
        })
        .collect();
    Measure { parts, assumed: m.assumed }
}

/// 乱数の分布 $P_X$
fn distribution(x: &mut Expander, name: &str) -> Result<Measure, String> {
    let lost = || format!("乱数 {name} がありません（{name} ∼ N(0, 1) のような行を足してください）");
    match law_of(x, name)?.ok_or_else(lost)? {
        Spread::Named(kind, a, b) => {
            let name = crate::views::random::laws::name(kind);
            let p = mass::law(name, &a, &b).ok_or_else(|| format!("分布 {name} の母数を、数で決めてください"))?;
            Ok(Measure { parts: vec![p], assumed: None })
        }
        Spread::Values(points) => {
            let each = exprs::div(num(1.0), num(points.len() as f64));
            let part = |p: Vec<Expr>| Part { scale: each.clone(), dim: p.len(), kind: Kind::Point(p), on: None };
            Ok(Measure { parts: points.into_iter().map(part).collect(), assumed: None })
        }
        Spread::Density(f) => {
            // 密度は、全体が 1 になるように割る（標本と同じ決まり）
            let g = Expr::Apply { name: f, primes: 0, args: vec![var("x")] };
            let whole = Expr::Binder { op: "int".into(), var: "x".into(), args: vec![num(f64::NEG_INFINITY), num(f64::INFINITY)], body: Box::new(g.clone()) };
            let g = x.scalar(&g)?;
            Ok(Measure::of(Kind::Density(g), 1).scaled(&exprs::div(num(1.0), whole)))
        }
        Spread::Made(base, map) => Ok(mapped(distribution(x, &base)?, &[map], 1)),
    }
}

/// 集合の関数 $\mu(A) = \dots$ の右辺を測度に
pub(super) fn of_set_function(x: &mut Expander, set: &str, e: &Expr) -> Result<Measure, String> {
    let is_set = |s: &SetE| matches!(s, SetE::Named(n) if n == set);
    let on = |m: Measure, s: &SetE, x: &mut Expander| -> Result<Measure, String> {
        match s {
            s if is_set(s) => Ok(m),
            SetE::Inter(a, b) if is_set(a) => Ok(m.on(b)),
            SetE::Inter(a, b) if is_set(b) => Ok(m.on(a)),
            SetE::Preimage(f, a) if is_set(a) => pushed(x, f, m),
            _ => Err(format!("測度の決め方は、{set}・{set} ∩ B・f⁻¹({set}) の大きさで書いてください")),
        }
    };
    match e {
        Expr::Neg(a) => Ok(of_set_function(x, set, a)?.scaled(&num(-1.0))),
        Expr::Bin(BinOp::Add, a, b) => Ok(of_set_function(x, set, a)?.plus(of_set_function(x, set, b)?)),
        Expr::Bin(BinOp::Sub, a, b) => Ok(of_set_function(x, set, a)?.plus(of_set_function(x, set, b)?.scaled(&num(-1.0)))),
        Expr::Bin(BinOp::Div, a, b) => Ok(of_set_function(x, set, a)?.scaled(&exprs::div(num(1.0), (**b).clone()))),
        Expr::Bin(BinOp::Mul, a, b) => {
            let sized = |e: &Expr| matches!(e, Expr::Op { op, .. } if matches!(op.as_str(), "measure" | "intset" | "length" | "area" | "volume"));
            if sized(b) { Ok(of_set_function(x, set, b)?.scaled(a)) } else { Ok(of_set_function(x, set, a)?.scaled(b)) }
        }
        Expr::Op { op, args } => match (op.as_str(), args.as_slice()) {
            ("measure", [m, s]) => {
                let s = set_of(s).ok_or("内部エラー: 集合の引数")?.clone();
                let m = of_expr(x, m)?;
                on(m, &s, x)
            }
            ("length" | "area" | "volume", [s]) => {
                let s = set_of(s).ok_or("内部エラー: 集合の引数")?.clone();
                let dim = match op.as_str() { "length" => 1, "area" => 2, _ => 3 };
                on(Measure::of(Kind::Density(num(1.0)), dim), &s, x)
            }
            // ∫_A g dx
            ("intset", [_, middle @ .., body]) => {
                let marks: Vec<&str> = middle.iter().filter_map(|a| if let Expr::Op { op, .. } = a { op.strip_prefix("mode:") } else { None }).collect();
                let mut base = Measure::of(Kind::Density(num(1.0)), if marks.contains(&"d_A") { 2 } else if marks.contains(&"d_V") { 3 } else { 1 });
                if let Some(other) = marks.iter().find_map(|m| m.strip_prefix("by_")) {
                    base = of_expr(x, &var(other))?;
                }
                weighted(x, base, body)
            }
            _ => Err(format!("測度 μ({set}) の決め方は、∫_{set} g dx か、λ({set}) などの和で書いてください")),
        },
        _ => Err(format!("測度 μ({set}) の決め方は、∫_{set} g dx か、λ({set}) などの和で書いてください")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split(t: &str) -> Vec<(String, Option<Differential>)> {
        terms(t, &|n| matches!(n, "F" | "g"))
    }

    #[test]
    fn differentials_are_split() {
        let t = split("e^(-x)dx+3 {delta}_1");
        assert_eq!(t, [("e^(-x)".to_string(), Some(Differential::Plain(1))), ("+3 {delta}_1".to_string(), None)]);
        assert_eq!(split("1+x dx"), [("1+x".to_string(), Some(Differential::Plain(1)))]);
        assert_eq!(split("e^(-x^(2)-y^(2)) dx dy")[0].1, Some(Differential::Plain(2)));
        assert_eq!(split("2 d {lambda}"), [("2".to_string(), Some(Differential::Of("{lambda}".into())))]);
        assert_eq!(split("x d mu"), [("x".to_string(), Some(Differential::Of("mu".into())))]);
        assert!(!has_differential("2+x"));
        // 決めた関数の増分
        let f = |n: &str| Some(Differential::Increment(n.into()));
        assert_eq!(split("dF"), [(String::new(), f("F"))]);
        assert_eq!(split("x dF(x)+2dx"), [("x".to_string(), f("F")), ("+2".to_string(), Some(Differential::Plain(1)))]);
        assert_eq!(split("2dg-3 dF"), [("2".to_string(), f("g")), ("-3".to_string(), f("F"))]);
        assert_eq!(split("dG")[0].1, None);
    }
}
