//! $\mathbb C$・$\mathbb C^n$ の領域の上の、面積（体積）の積分 $\int_{\mathbb C}f\,dA$・$\int_{|z|<1,|w|<1}f\,dA(z)\,dA(w)$・$\int_{\mathbb C^2}f\,dV$。
//!
//! 画面は `@cvol(範囲;文字)(中身)` にして渡す。測度はどれも $dx\,dy$（$z=x+iy$）。ここで実の積分に直す:
//!
//! 1. 中身を $c\,|z|^pe^{im\theta}g(|z|^2)$ の和に開く（[`parts`]）。範囲が $|z_j|$ だけで決まれば、$m\ne0$ の項の積分は 0。残りは
//!    $s_j=|z_j|^2$ と置いて $\pi^n\int\cdots ds$。$m\ne0$ の項を落とすのは、その項だけでも絶対収束すると分かるときだけ
//! 2. $|z-c|<R$ は $z\to z+c$ とずらしてから 1
//! 3. ほかの範囲・中身は、実部と虚部に分けて $x,y$ の積分に（[`split`]）
//!
//! $\mathbb C^n$ の $n$ が決まっていない等式は、$n=1,2,3$ で確かめる。

use super::{Read, Sheet};
use crate::eval::Params;
use crate::parser::{Chain, Expr, Formula, Rel};
use crate::views::set_of_sets::{bare, braced, split as cut};

mod exprs;
mod loops;
mod parts;
mod split;

use exprs::{add, div, mul, neg, num, pow, text, value};

/// 画面が渡す印
const HEAD: &str = "@cvol(";
/// 大きさの文字を決めていないときに確かめる次元
const SIZES: [usize; 3] = [1, 2, 3];

/// 積分する複素数の文字
struct Letters<'a> {
    names: Vec<String>,
    /// $s_j=|z_j|^2$ の文字
    s: Vec<String>,
    /// 全体を表すベクトルの文字（$z\in\mathbb C^2$ の z）
    vector: Option<String>,
    params: &'a Params,
    /// `x`・`y` を z の実部・虚部と読むか
    xy: bool,
}

impl Letters<'_> {
    fn index(&self, v: &str) -> Option<usize> {
        self.names.iter().position(|n| n == v)
    }

    fn plane(&self) -> bool {
        self.xy && self.names.len() == 1
    }

    /// 積分する文字の入った式か
    fn touches(&self, e: &Expr) -> bool {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        vars.iter().any(|v| self.index(v).is_some() || self.vector.as_ref() == Some(v) || self.plane() && matches!(v.as_str(), "x" | "y"))
    }

    fn whole(&self, e: &Expr) -> bool {
        matches!(e, Expr::Var(v) if self.vector.as_ref() == Some(v))
    }

    /// $\sum_j|z_j|^2$
    fn total(&self) -> Expr {
        self.s.iter().map(|s| Expr::Var(s.clone())).reduce(add).unwrap_or_else(|| num(0.0))
    }

    fn squares(&self) -> Vec<parts::Part> {
        let one = |n: &String| parts::parts(&Expr::Var(n.clone()), self).unwrap_or_default();
        self.names.iter().flat_map(|n| one(n).into_iter().map(|p| p.size())).collect()
    }
}

fn matching(text: &str, open: usize) -> Option<usize> {
    let mut depth = 0i32;
    let first = text[open..].chars().next()?;
    let (k, close) = text[open..].char_indices().find(|(_, c)| {
        depth += match c { '(' | '[' | '⦃' | '⟦' => 1, ')' | ']' | '⦄' | '⟧' => -1, _ => 0 };
        depth == 0
    })?;
    crate::views::paired(first, close).then_some(open + k)
}

/// 範囲: 次元（文字で書いた次元なら Err(文字)）・文字・条件
#[derive(Default)]
struct Region {
    size: Option<Result<usize, String>>,
    names: Vec<String>,
    conds: Vec<String>,
}

/// $\mathbb C$・$\mathbb C^2$・$\mathbb C\times\mathbb C$ の次元
fn space(text: &str) -> Option<Result<usize, String>> {
    let mut n = 0;
    let parts = cut(bare(text), |c| matches!(c, '×' | '*'));
    for p in &parts {
        let rest = bare(p).strip_prefix('ℂ')?.trim();
        if rest.is_empty() {
            n += 1;
            continue;
        }
        let up = bare(rest.strip_prefix('^')?.trim());
        match up.parse::<usize>() {
            Ok(v) => n += v,
            Err(_) if parts.len() == 1 && up.chars().all(char::is_alphanumeric) => return Some(Err(up.to_string())),
            Err(_) => return None,
        }
    }
    Some(Ok(n))
}

fn name(text: &str) -> Option<String> {
    match crate::parser::parse(text.trim()).ok()? {
        Expr::Var(v) => Some(v),
        _ => None,
    }
}

fn names(text: &str) -> Option<Vec<String>> {
    let t = text.trim();
    let t = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t);
    cut(t, |c| c == ',').into_iter().map(name).collect()
}

fn region(text: &str, sheet: &Sheet, depth: usize) -> Result<Region, String> {
    let t = bare(text);
    if let Some(size) = space(t) {
        return Ok(Region { size: Some(size), ..Region::default() });
    }
    if let Some(inner) = braced(t) {
        let sides = cut(inner, |c| c == '∣');
        let [point, cond] = sides[..] else { return Err("積分する範囲の集合は {z ∈ ℂ | 条件} の形で書いてください".into()) };
        let mut out = Region { names: names(point).ok_or("積分する範囲の点は、z か (z,w) の形で書いてください")?, ..Region::default() };
        for c in cut(cond, |c| matches!(c, ',' | '∧')) {
            let c = bare(c);
            match c.split_once('∈').and_then(|(a, b)| Some((names(a)?, space(b)?))) {
                Some((_, size)) => out.size = Some(size),
                None => out.conds.push(c.to_string()),
            }
        }
        return Ok(out);
    }
    // 名前を付けた範囲 D=⦃…⦄
    if let Some(n) = name(t).filter(|_| depth < 4) {
        let right = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name(h).as_ref() == Some(&n)).map(|p| p.1.trim().to_string()));
        return match right {
            Some(r) => region(&r, sheet, depth + 1),
            None => Err(format!("積分する範囲 {n} の行（{n} = {{z ∈ ℂ | …}}）がありません")),
        };
    }
    Ok(Region { conds: cut(t, |c| matches!(c, ',' | '∧')).into_iter().map(|c| bare(c).to_string()).collect(), ..Region::default() })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(HEAD) {
        return loops::read(line, sheet, notes);
    }
    // 決まっていない次元 n
    for (at, _) in line.match_indices(HEAD) {
        let Some(end) = matching(line, at + HEAD.len() - 1) else { continue };
        let (area, _) = line[at + HEAD.len()..end].split_once(';').unwrap_or((&line[at + HEAD.len()..end], ""));
        let Some(Err(n)) = region(area, sheet, 0)?.size else { continue };
        if let Some(v) = sheet.params.get(&n).map(|v| v.re) {
            if v.fract() == 0.0 && (1.0..=6.0).contains(&v) {
                super::depends(line, vec![n.clone()]);
                let one = put(line, &n, v as usize);
                notes.push(format!("{n} = {v} として計算しました"));
                return if one == line { Err("次元を読めません".into()) } else { read(&one, sheet, notes) };
            }
            return Err(format!("ℂ^{n} の {n} は、1 から 6 までの整数にしてください"));
        }
        if !line.contains('=') {
            return Err(format!("ℂ^{n} の {n} が決まっていません。{n} の行（{n} = 2 など）を足すか、「= π^{n}」のような等式にしてください"));
        }
        let mut all = Vec::new();
        for v in SIZES {
            let one = put(line, &n, v);
            all.push(format!("({})", read(&one, sheet, &mut Vec::new())?.unwrap_or(one)));
        }
        notes.push(format!("{n} = 1, 2, 3 のそれぞれで調べました（ほかの {n} は確かめていません）"));
        return Ok(Some(all.join(" ∧ ")));
    }
    let mut text = line.to_string();
    // 内側から
    while let Some(at) = text.rfind(HEAD) {
        let bad = || "複素数の範囲の積分を読めません。∫_{ℂ} f(z) dA(z) のように書いてください".to_string();
        let end = matching(&text, at + HEAD.len() - 1).ok_or_else(bad)?;
        let close = matching(&text, end + 1).filter(|_| text[end + 1..].starts_with('(')).ok_or_else(bad)?;
        // ∫_ℂ ∫_ℂ f dA(z) dA(w) は、1 つの範囲の積分に
        let before = text[..at].trim_end();
        let outer = before.strip_suffix('(').map(str::trim_end).filter(|b| b.ends_with(')')).and_then(|b| b.rfind(HEAD).filter(|o| matching(b, o + HEAD.len() - 1) == Some(b.len() - 1)).map(|o| (o, b.len() - 1)));
        let last = text[close + 1..].trim_start().starts_with(')').then(|| close + 1 + text[close + 1..].find(')').unwrap_or(0));
        let (head, body) = (text[at + HEAD.len()..end].to_string(), text[end + 2..close].to_string());
        if let (Some((o, e)), Some(last)) = (outer, last) {
            let first = text[o + HEAD.len()..e].to_string();
            let joined = join(&first, &head, sheet)?;
            text = format!("{}{HEAD}{joined})({body}){}", &text[..o], &text[last + 1..]);
            continue;
        }
        let new = solve(&head, &body, line, sheet, notes)?;
        text = format!("{}{new}{}", &text[..at], &text[close + 1..]);
    }
    Ok(Some(text))
}

/// 文の中の文字 `n` を数に（`ln`・`{nu}` の中の n は、別の名前）
fn put(line: &str, n: &str, v: usize) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() && !c.is_ascii_digit() || matches!(c, '_' | '{'));
    let mut out = String::new();
    let mut from = 0;
    for (k, _) in line.match_indices(n) {
        let next = line[k + n.len()..].chars().next();
        if word(line[..k].chars().next_back()) || word(next) || next.is_some_and(|c| c.is_ascii_digit()) {
            continue;
        }
        out += &line[from..k];
        out += &v.to_string();
        from = k + n.len();
    }
    out + &line[from..]
}

/// 入れ子の積分の範囲をまとめる
fn join(a: &str, b: &str, sheet: &Sheet) -> Result<String, String> {
    let ((ra, na), (rb, nb)) = (a.split_once(';').unwrap_or((a, "")), b.split_once(';').unwrap_or((b, "")));
    let (x, y) = (region(ra, sheet, 0)?, region(rb, sheet, 0)?);
    let letters = |r: &Region, n: &str| if n.trim().is_empty() { r.names.clone() } else { cut(n, |c| c == ',').iter().map(|s| s.trim().to_string()).collect() };
    let all: Vec<String> = letters(&x, na).into_iter().chain(letters(&y, nb)).collect();
    let size = |r: &Region, n: usize| r.size.clone().and_then(Result::ok).unwrap_or(n.max(1));
    let n = size(&x, letters(&x, na).len()) + size(&y, letters(&y, nb).len());
    if all.len() != n {
        return Err("内側と外側の積分の文字を、dA(z) dA(w) のように書いてください".into());
    }
    let written: Vec<String> = all.iter().map(|v| crate::views::written(v)).collect();
    let conds: Vec<String> = std::iter::once(format!("({})∈ℂ^({n})", written.join(","))).chain(x.conds).chain(y.conds).collect();
    Ok(format!("⦃({})∣{}⦄;{}", written.join(","), conds.join("∧"), written.join(",")))
}

/// ベクトル `head` の j 番目の成分の名前
fn part(head: &str, j: usize) -> String {
    name(&format!("{head}_{j}")).unwrap_or_else(|| format!("{head}_{j}"))
}

/// 番号を除いた文字（`z_1`・`z1` → z）
fn stem(v: &str) -> &str {
    v.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_')
}

/// 複素数に使う文字か
fn usual(v: &str) -> bool {
    matches!(stem(v), "z" | "w" | "u" | "v" | "zeta" | "xi")
}

fn solve(head: &str, body: &str, line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<String, String> {
    let (area, letters) = head.split_once(';').unwrap_or((head, ""));
    let area = region(area, sheet, 0)?;
    let far = |e: String| format!("積分の中身を読めません（{e}）");
    let known: Vec<String> = sheet.functions().keys().cloned().collect();
    let body = inlined(&crate::parser::parse_with(body, &known).map_err(|e| far(e.message))?, sheet, 0);
    let mut conds = Vec::new();
    for c in &area.conds {
        match crate::parser::parse_formula(c, &[]).map_err(|e| far(e.message))? {
            Formula::Chain(c) => conds.push(c),
            _ => return Err("積分する範囲の条件は、|z| < 1 のような不等式で書いてください".into()),
        }
    }
    if conds.iter().any(|c| c.rels.contains(&Rel::Eq)) {
        return Err("等式の条件 |z| = 1 の範囲は、面積が 0 です。経路の積分なら ∮_{|z|=1} f(z) dz、面積分なら |z| < 1 と書いてください".into());
    }
    // 積分する文字
    let mut seen = Vec::new();
    body.collect_vars(&mut seen);
    conds.iter().flat_map(|c| &c.exprs).for_each(|e| e.collect_vars(&mut seen));
    let mut own: Vec<String> = if letters.trim().is_empty() { area.names.clone() } else { names(letters).ok_or("積分の文字を読めません")? };
    if own.is_empty() {
        own = seen.iter().filter(|v| usual(v) && !sheet.params.contains_key(*v)).cloned().collect();
        own.sort_by_key(|v| (["z", "w", "u", "v"].iter().position(|h| stem(v) == *h).unwrap_or(9), v.clone()));
    }
    let size = match area.size { Some(Ok(n)) => n, _ => own.len().max(1) };
    if size == 0 || size > 6 {
        return Err("複素数の範囲の積分は、1 次元から 6 次元までです".into());
    }
    let mut vector = None;
    let names: Vec<String> = match own.as_slice() {
        [] if size == 1 => vec!["z".into()],
        [] => (1..=size).map(|j| part("z", j)).collect(),
        [z] if size > 1 && stem(z) == z => {
            vector = Some(z.clone());
            (1..=size).map(|j| part(z, j)).collect()
        }
        // ベクトル z と成分 z_1 の両方
        many if many.len() > 1 && size > 1 && many[1..].iter().all(|v| v != &many[0] && stem(v) == many[0]) => {
            vector = Some(many[0].clone());
            (1..=size).map(|j| part(&many[0], j)).collect()
        }
        // 成分 z_1 だけが出てくる ℂ^2
        many if many.len() < size && many.iter().all(|v| stem(v) != v) => {
            (1..=size).map(|j| part(stem(&many[0]), j)).collect()
        }
        // z だけでなく w の積分（ℂ^2 で、z と w）
        many if many.len() == size => many.to_vec(),
        many => return Err(format!("積分の文字が {} 個（{}）で、範囲は {size} 次元です。dA(z) のように、積分する文字を書いてください", many.len(), many.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join("・"))),
    };
    if own.len() == size && size > 1 && area.names.len() == 1 && vector.is_none() && letters.trim().is_empty() {
        return Err("範囲の点の書き方と、次元が合いません".into());
    }
    // 使っていない文字
    let mut used: Vec<String> = seen.iter().chain(&names).chain(sheet.params.keys()).cloned().collect();
    let mut fresh = |from: &[&str]| -> Result<String, String> {
        let v = from.iter().find(|v| !used.iter().any(|u| u == *v) && !line.contains(&format!("{v}("))).ok_or("文字が足りません")?;
        used.push(v.to_string());
        Ok(v.to_string())
    };
    let s = names.iter().map(|_| fresh(&["s", "t", "p", "q", "a", "b", "c", "k", "m", "h", "l", "o"])).collect::<Result<Vec<_>, _>>()?;
    let xy = names.len() == 1 && seen.iter().any(|v| matches!(v.as_str(), "x" | "y")) && !["x", "y"].iter().any(|v| sheet.params.contains_key(*v));
    let at = Letters { names, s, vector, params: sheet.params, xy };
    let low = |v: &String| match v.strip_prefix(stem(v)) {
        Some(d) if !d.is_empty() => stem(v).chars().chain(d.chars().filter_map(|c| char::from_u32('₀' as u32 + c.to_digit(10)?))).collect(),
        _ => crate::expand::screen_name(v),
    };
    let shown: Vec<String> = at.names.iter().map(low).collect();
    let polar = if let [z] = shown.as_slice() { format!("{z} = r e^(iθ) と置き、面積 dx dy を π d(r²) に直しました") } else { format!("{} をそれぞれ r e^(iθ) と置き、面積 dx dy を π d(r²) に直しました", shown.join("・")) };
    // 1. |z_j| だけで決まる範囲
    if let Some(out) = turning(&body, &conds, &at)? {
        notes.push(polar);
        return Ok(out);
    }
    // 2. |z−c|<R
    if let [z] = at.names.as_slice() {
        for c in conds.iter().flat_map(|c| &c.exprs).filter_map(|e| centre(e, z, &at)) {
            let moved = |e: &Expr| e.substitute(&|n| (n == z).then(|| add(Expr::Var(z.clone()), c.clone())));
            if at.plane() {
                break;
            }
            let there: Vec<Chain> = conds.iter().map(|k| Chain { exprs: k.exprs.iter().map(&moved).collect(), rels: k.rels.clone(), pos: k.pos.clone() }).collect();
            if let Some(out) = turning(&moved(&body), &there, &at)? {
                notes.push(format!("範囲の中心へずらし、{polar}"));
                return Ok(out);
            }
        }
    }
    // 3. 実部と虚部
    let to: Vec<(String, String)> = if at.names.len() == 1 {
        vec![("x".into(), "y".into())]
    } else {
        let pool = ["a", "b", "c", "d", "p", "q", "s", "t", "k", "m", "h", "l", "o", "n", "g", "f"];
        at.names.iter().map(|_| Ok((fresh(&pool)?, fresh(&pool)?))).collect::<Result<_, String>>()?
    };
    let hard = || "この積分は、まだ計算できません（中身を、z・z̄・|z| の四則と、指数関数・|z| の関数で書いてください）".to_string();
    let (re, im) = split::split(&body, &at, &to).ok_or_else(hard)?;
    let coords: Vec<&String> = to.iter().flat_map(|(x, y)| [x, y]).collect();
    let mut limits = Vec::new();
    for c in &conds {
        let sides = c.exprs.iter().map(|e| split::split(e, &at, &to).and_then(|p| text(&p.0))).collect::<Option<Vec<_>>>().ok_or_else(hard)?;
        limits.push(chain(&sides, &c.rels));
    }
    if limits.is_empty() {
        limits = coords.iter().map(|v| format!("-∞<={v}<=∞")).collect();
    }
    let point = coords.iter().map(|v| v.as_str()).collect::<Vec<_>>().join(",");
    let marks = coords.iter().map(|v| format!("{{d_{v}}}")).collect::<Vec<_>>().join(",");
    let one = |e: &Expr| Some(format!("@intset(({point}),{}; {marks})({})", limits.join(","), text(e)?));
    let out = match (matches!(re, Expr::Num(v) if v == 0.0), matches!(im, Expr::Num(v) if v == 0.0)) {
        (_, true) => one(&re).ok_or_else(hard)?,
        (true, _) => format!("i*{}", one(&im).ok_or_else(hard)?),
        _ => format!("{}+i*{}", one(&re).ok_or_else(hard)?, one(&im).ok_or_else(hard)?),
    };
    let pairs: Vec<String> = shown.iter().zip(&to).map(|(z, (x, y))| format!("{z} = {x} + i{y}")).collect();
    notes.push(format!("{} と置いて、実の積分に直しました", pairs.join("・")));
    Ok(format!("({out})"))
}

fn chain(sides: &[String], rels: &[Rel]) -> String {
    let sign = |r: &Rel| match r { Rel::Eq => "=", Rel::Lt => "<", Rel::Le => "<=", Rel::Gt => ">", Rel::Ge => ">=" };
    sides.iter().enumerate().map(|(k, s)| if k == 0 { s.clone() } else { format!("{}{s}", sign(&rels[k - 1])) }).collect()
}

/// 名前を付けた関数 `f(z)=…` を開く
fn inlined(e: &Expr, sheet: &Sheet, depth: usize) -> Expr {
    let go = |e: &Expr| inlined(e, sheet, depth);
    match e {
        Expr::Apply { name, primes, args } if depth < 8 => {
            let args: Vec<Expr> = args.iter().map(go).collect();
            let found = sheet.functions().get(name).filter(|f| f.0.len() == args.len() && !sheet.returns(name)).and_then(|(vars, right)| {
                let known: Vec<String> = sheet.functions().keys().cloned().collect();
                Some((vars, crate::parser::parse_with(right, &known).ok()?))
            });
            match found {
                // f'(z) は、微分してから値を入れる
                Some((vars, right)) if *primes > 0 && vars.len() == 1 => match crate::diff::diff_n(&inlined(&right, sheet, depth + 1), &vars[0], usize::from(*primes)) {
                    Ok(d) => d.substitute(&|n| (n == vars[0]).then(|| args[0].clone())),
                    Err(_) => Expr::Apply { name: name.clone(), primes: *primes, args },
                },
                Some((vars, right)) if *primes == 0 => {
                    inlined(&right.substitute(&|n| vars.iter().position(|v| v == n).map(|k| args[k].clone())), sheet, depth + 1)
                }
                _ => Expr::Apply { name: name.clone(), primes: *primes, args },
            }
        }
        Expr::Neg(a) => Expr::Neg(Box::new(go(a))),
        Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(go(a)), Box::new(go(b))),
        Expr::Call(f, v) => Expr::Call(*f, v.iter().map(go).collect()),
        Expr::Op { op, args } if op == "norm" && args.len() == 1 => Expr::Call(crate::functions::Func::Abs, args.iter().map(go).collect()),
        _ => e.clone(),
    }
}

/// $|z-c|$・$|z-c|^2$ の c
fn centre(e: &Expr, z: &str, at: &Letters) -> Option<Expr> {
    use crate::functions::Func;
    use crate::parser::BinOp;
    match e {
        Expr::Bin(BinOp::Pow, a, _) => centre(a, z, at),
        Expr::Call(Func::Abs, v) => match v.first()? {
            Expr::Bin(BinOp::Sub, a, c) if matches!(&**a, Expr::Var(v) if v == z) && !at.touches(c) => Some((**c).clone()),
            Expr::Bin(BinOp::Add, a, c) if matches!(&**a, Expr::Var(v) if v == z) && !at.touches(c) => Some(neg((**c).clone())),
            Expr::Bin(BinOp::Sub, c, a) if matches!(&**a, Expr::Var(v) if v == z) && !at.touches(c) => Some((**c).clone()),
            _ => None,
        },
        _ => None,
    }
}

/// ベクトルの大きさ $\|z\|<R$ は、両辺を 2 乗した $\sum|z_j|^2<R^2$ に（もう片方が 0 以上の数のとき）
fn rounded(c: &Chain, at: &Letters) -> Chain {
    use crate::functions::Func;
    let long = |e: &Expr| matches!(e, Expr::Call(Func::Abs, v) if v.first().is_some_and(|v| at.whole(v)));
    let plain = |e: &Expr| !at.touches(e) && value(e, at.params).is_some_and(|v| v >= 0.0);
    if !c.exprs.iter().any(long) || !c.exprs.iter().all(|e| long(e) || plain(e)) {
        return c.clone();
    }
    Chain { exprs: c.exprs.iter().map(|e| pow(e.clone(), num(2.0))).collect(), rels: c.rels.clone(), pos: c.pos.clone() }
}

/// 範囲も中身も $|z_j|$ と回転の重みで書けるとき、$s_j$ の積分（書けなければ None）
fn turning(body: &Expr, conds: &[Chain], at: &Letters) -> Result<Option<String>, String> {
    let n = at.names.len();
    let mut lo: Vec<Option<Expr>> = vec![None; n];
    let mut hi: Vec<Option<Expr>> = vec![None; n];
    let mut far = vec![true; n];
    let mut joint = Vec::new();
    let mut slopes: Vec<(Expr, Vec<Option<Expr>>)> = Vec::new();
    let squared: Vec<Chain> = conds.iter().map(|c| rounded(c, at)).collect();
    for c in &squared {
        let Some(sides) = c.exprs.iter().map(|e| parts::parts(e, at)).collect::<Option<Vec<_>>>() else { return Ok(None) };
        for (k, r) in c.rels.iter().enumerate() {
            // small < large の形に
            let (small, large) = if matches!(r, Rel::Lt | Rel::Le) { (&sides[k], &sides[k + 1]) } else { (&sides[k + 1], &sides[k]) };
            let flat = |p: &[parts::Part]| p.iter().all(parts::Part::constant);
            let single = |p: &[parts::Part]| if let [one] = p { one.single().filter(|(_, p, k)| *p > 0 && value(k, at.params).is_some_and(|v| v > 0.0)) } else { None };
            // k|z_j|^p < c → s_j < (c/k)^{2/p}
            let bound = |(j, p, k): (usize, i32, Expr), side: &[parts::Part]| -> Option<(usize, Expr)> {
                let c = div(parts::radial(side, &at.s)?, k);
                let c = if p == 2 { c } else if 2 % p == 0 { pow(c, num(f64::from(2 / p))) } else { pow(c, div(num(2.0), num(f64::from(p)))) };
                Some((j, c))
            };
            let negative = |side: &[parts::Part]| parts::radial(side, &at.s).and_then(|e| value(&e, at.params)).is_some_and(|v| v < 0.0);
            if let (Some(one), true) = (single(small), flat(large)) {
                if negative(large) {
                    return Ok(Some("0".into()));
                }
                let Some((j, c)) = bound(one, large) else { return Ok(None) };
                far[j] = false;
                hi[j] = Some(match hi[j].take() { None => c, Some(o) => Expr::Call(crate::functions::Func::Min, vec![o, c]) });
            } else if let (Some(one), true) = (single(large), flat(small)) {
                if negative(small) {
                    continue;
                }
                let Some((j, c)) = bound(one, small) else { return Ok(None) };
                lo[j] = Some(match lo[j].take() { None => c, Some(o) => Expr::Call(crate::functions::Func::Max, vec![o, c]) });
            } else {
                let (Some(a), Some(b)) = (parts::radial(small, &at.s), parts::radial(large, &at.s)) else { return Ok(None) };
                // Σ k_j|z_j|^{p_j} < c なら、出てくる文字はどれも有界
                if flat(large) && small.iter().all(|p| p.constant() || p.single().is_some_and(|(_, p, k)| p > 0 && value(&k, at.params).is_some_and(|v| v > 0.0))) {
                    small.iter().filter_map(parts::Part::single).for_each(|(j, _, _)| far[j] = false);
                }
                // Σ k_j s_j < c
                if flat(large) && small.iter().all(|p| p.single().is_some_and(|(_, p, k)| p == 2 && value(&k, at.params).is_some_and(|v| v > 0.0))) {
                    let mut own = vec![None; n];
                    small.iter().filter_map(parts::Part::single).for_each(|(j, _, k)| own[j] = Some(k));
                    slopes.push((b.clone(), own));
                }
                let (Some(a), Some(b)) = (text(&a), text(&b)) else { return Ok(None) };
                joint.push(format!("{a}<{b}"));
            }
        }
    }
    let Some(terms) = parts::parts(body, at) else { return Ok(None) };
    let (turns, still): (Vec<_>, Vec<_>) = terms.into_iter().partition(parts::Part::turns);
    // 回転の重みごとに分かれるので、1 つの重みの項がどれか絶対収束しなければ、全体も絶対収束しない
    let zero: Vec<bool> = lo.iter().map(|e| !e.as_ref().and_then(|e| value(e, at.params)).is_some_and(|v| v > 0.0)).collect();
    let near = n == 1 && joint.is_empty() && lo[0].is_none();
    if turns.iter().any(|p| turns.iter().filter(|q| q.m == p.m).count() == 1 && joint.is_empty() && p.diverges(near, far[0])) {
        return Err("この積分は絶対収束しないので、値が決まりません".into());
    }
    if !turns.iter().all(|p| p.settles(&zero, &far)) {
        return Ok(None);
    }
    // 消えた項だけにある、決まっていない文字（書きまちがいの g(z) など）を黙って落とさない
    let lost: Vec<String> = turns.iter().flat_map(parts::Part::letters).filter(|v| !at.s.contains(v) && !at.params.contains_key(v)).collect();
    if still.is_empty() {
        return Ok(Some(match lost.first() {
            None => "0".into(),
            Some(v) => format!("(0*{})", crate::views::written(v)),
        }));
    }
    let Some(g) = parts::radial(&still, &at.s).and_then(|g| text(&g)) else { return Ok(None) };
    let ends = |j: usize| -> Option<(String, String)> {
        Some((lo[j].as_ref().map_or(Some("0".into()), text)?, hi[j].as_ref().map_or(Some("∞".into()), text)?))
    };
    let Some(ends) = (0..n).map(ends).collect::<Option<Vec<_>>>() else { return Ok(None) };
    if n == 1 && joint.is_empty() {
        return Ok(Some(format!("(pi*@int({},{},{})({g}))", at.s[0], ends[0].0, ends[0].1)));
    }
    // 単体 Σ k_j s_j < c（c ≥ 0）は、残りを上の端にした累次積分
    if let ([(c, own)], 1, true) = (slopes.as_slice(), joint.len(), lo.iter().chain(&hi).all(Option::is_none)) {
        if value(c, at.params).is_some_and(|v| v >= 0.0) {
            let mut left = c.clone();
            let mut tops = Vec::new();
            for (j, k) in own.iter().enumerate() {
                tops.push(match k {
                    None => "∞".to_string(),
                    Some(k) => {
                        let top = text(&div(left.clone(), k.clone()));
                        left = add(left, neg(mul(k.clone(), Expr::Var(at.s[j].clone()))));
                        let Some(top) = top else { return Ok(None) };
                        top
                    }
                });
            }
            let inner = (0..n).rev().fold(g, |out, j| format!("@int({},0,{})({out})", at.s[j], tops[j]));
            return Ok(Some(format!("(pi^({n})*{inner})")));
        }
    }
    // 1 つずつの範囲が決まっていれば、累次積分。ほかは領域の積分
    if joint.is_empty() {
        let inner = (0..n).rev().fold(g, |out, j| format!("@int({},{},{})({out})", at.s[j], ends[j].0, ends[j].1));
        return Ok(Some(format!("(pi^({n})*{inner})")));
    }
    let limits = (0..n).flat_map(|j| {
        let s = &at.s[j];
        let mut out = vec![format!("{}<={s}", ends[j].0)];
        if hi[j].is_some() || far[j] {
            out.push(format!("{s}<={}", ends[j].1));
        }
        out
    });
    let limits: Vec<String> = limits.chain(joint).collect();
    let marks: Vec<String> = at.s.iter().map(|s| format!("{{d_{s}}}")).collect();
    Ok(Some(format!("(pi^({n})*@intset(({}),{}; {})({g}))", at.s.join(","), limits.join(","), marks.join(","))))
}
