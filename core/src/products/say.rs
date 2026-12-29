//! 行の答えの文: 積を決めた行（表の要約と法則）・係数の行・元の値・番号の付いた等式の真偽

use super::calc::{advance, Env, Halt, Sheet, Value};
use super::table::{Element, Law, Table, Unit, Why};
use super::text::restored;
use super::{compile, free_letters, sides, unbracketed, verdict, Page, Picture, Shown, Verdict};
use crate::exact::latex::{to_latex, Style};
use crate::exact::term::Term;
use crate::exact::vanish;
use crate::parser::Expr;

/// 係数の文
fn coefficient(t: &Term) -> String {
    crate::textbook::hypercomplex::coefficient(t)
}

/// 元の文 $2e_1-e_3$（`latex` が偽なら画面の文）
pub(super) fn element(t: &Table, v: &[Term], latex: bool) -> String {
    let mut out = String::new();
    for (name, c) in t.names.iter().zip(v).filter(|x| !vanish::vanishes(x.1)) {
        let s = if latex { to_latex(c, &Style { decimal: false, input: false }) } else { coefficient(c) };
        let name = &name[usize::from(latex)];
        let minus = |s: &str| s.strip_prefix(['−', '-']).map(str::to_string);
        let sum = matches!(c, Term::Add(_));
        let (negative, size) = match minus(&s).filter(|_| !sum) {
            Some(r) => (true, r.trim().to_string()),
            None => (false, s),
        };
        let body = match (name.as_str(), size.as_str()) {
            ("1", s) if !sum || out.is_empty() => s.to_string(),
            ("1", s) => format!("({s})"),
            (n, "1") => n.to_string(),
            (n, s) if sum || !latex && s.contains([' ', '/']) => format!("({s}){n}"),
            (n, s) => format!("{s}{n}"),
        };
        out += match (out.is_empty(), negative) {
            (true, true) => if latex { "-" } else { "−" },
            (true, false) => "",
            (false, true) => if latex { "-" } else { " − " },
            (false, false) => if latex { "+" } else { " + " },
        };
        out += &body;
    }
    if out.is_empty() { "0".into() } else { out }
}

fn value(page: &Page, v: &Value, latex: bool) -> String {
    match v {
        Value::Number(t) if latex => to_latex(t, &Style { decimal: false, input: false }),
        Value::Number(t) => coefficient(t),
        Value::Element(v) => element(&page.table, v, latex),
    }
}

/// 文字の残った値の、スライダーの今の値での注
fn at_now(page: &Page, v: &Value) -> Option<String> {
    let p = &page.sheet.params;
    let (list, now) = match v {
        Value::Number(t) => (vec![t], Value::Number(vanish::at_sliders(t, p)?)),
        Value::Element(v) => (v.iter().collect(), Value::Element(v.iter().map(|t| vanish::at_sliders(t, p)).collect::<Option<_>>()?)),
    };
    let moving = list.iter().any(|t| {
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(t, &mut names);
        names.iter().any(|n| p.contains_key(n))
    });
    moving.then(|| format!("今の値では {}", value(page, &now, false)))
}

/// 使ったスライダー（積の表・式の中）
fn sliders(page: &Page, text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let all = std::iter::once(text).chain(page.products.iter().map(String::as_str)).chain(page.constants.iter().map(|c| c.0.as_str())).chain(page.named.iter().map(|n| n.0.as_str()));
    for l in all {
        for v in crate::generic::Scan::new(l).map(|s| s.names()).unwrap_or_default() {
            if page.sheet.params.contains_key(&v) && !out.contains(&v) {
                out.push(v);
            }
        }
    }
    out
}

/// 使った名前: 表を決めた文字・係数・元の名前・スライダー
fn uses(page: &Page, text: &str, own_name: Option<&str>) -> Vec<String> {
    let mut out = vec![page.basis.clone()];
    out.extend(page.constants.iter().map(|c| c.1.clone()));
    if let Some(s) = crate::generic::Scan::new(text) {
        out.extend(page.named.iter().filter(|n| s.uses(&n.1).next().is_some()).map(|n| n.1.clone()));
    }
    out.extend(sliders(page, text));
    out.retain(|n| Some(n.as_str()) != own_name);
    out.dedup();
    out
}

fn why(page: &Page, w: &Why) -> String {
    let t = &page.table;
    match w {
        Why::Missing(i, j) => format!("{}{} の値が決まっていないので、まだ言えません", t.names[*i][0], t.names[*j][0]),
        Why::Late => "時間の中で調べ終わりませんでした".into(),
        Why::Coefficient(_) => "係数の文字の値が決まらないので、まだ言えません".into(),
    }
}

fn units(page: &Page, t: &Table) -> (String, String) {
    let (l, r) = (t.unit(true), t.unit(false));
    let shown = |u: &Element| element(t, u, false);
    match (&l, &r) {
        (Unit::One(a), Unit::One(b)) if super::table::equal(a, b) == Some(true) => (format!("単位元 {}", shown(a)), format!("単位元: 左からも右からも {}", shown(a))),
        // 左右とも単位元があれば、u = uv = v で等しい。ここへは来ない
        _ => {
            let one = |u: &Unit, side: &str| match u {
                Unit::None => format!("{side}の単位元は無い"),
                Unit::One(a) => format!("{side}の単位元は {} だけ", shown(a)),
                Unit::Many(a, n) => format!("{side}の単位元は 1 つに決まらない（例 {}。自由に選べる数が {n} 個）", shown(a)),
                Unit::Open(w) => format!("{side}の単位元は、{}", why(page, w)),
            };
            let none = matches!((&l, &r), (Unit::None, Unit::None));
            let open = matches!((&l, &r), (Unit::Open(_), _) | (_, Unit::Open(_)));
            let head = if none { "単位元は無い" } else if open { "単位元は未定" } else if l == Unit::None { "右の単位元だけ" } else if r == Unit::None { "左の単位元だけ" } else { "単位元" };
            (head.into(), format!("単位元: {}、{}", one(&l, "左"), one(&r, "右")))
        }
    }
}

/// 積の表の法則の文と、囲む升。はじめの 3 つは、要約に使う短い文
fn laws(page: &Page) -> ([String; 3], Vec<String>, Vec<(usize, usize)>) {
    let whole = &page.table;
    // 文字のまま決まらなければ、スライダーの今の値で
    let now = whole.map(|c| vanish::at_sliders(c, &page.sheet.params)).unwrap_or_else(|| (**whole).clone());
    let moving = whole.coefficients().any(|c| !c.is_number());
    let fixed = if page.sheet.fixed.get() { "（スライダーの今の値で）" } else { "" };
    let place = if moving { "（スライダーの今の値で）" } else { "" };
    let mut marks = Vec::new();
    let (unit, unit_line) = units(page, &now);
    let name = |i: usize| now.names[i][0].clone();
    let both = |i: usize, j: usize, t: &Table| t.product(i, j).map_or("未定".into(), |v| element(t, &v, false));
    let (swap, swap_line) = match (whole.commutative(), now.commutative()) {
        (Law::Holds, _) => ("交換する".to_string(), format!("交換法則: 成り立つ（基底のどの 2 つでも）{fixed}")),
        (_, Law::Holds) => ("交換する".into(), format!("交換法則: 成り立つ{place}")),
        (_, Law::Fails((i, j))) => {
            marks.extend([(i, j), (j, i)]);
            ("交換しない".into(), format!("交換法則: 成り立たない。初めに壊れるのは {0}{1} = {2} と {1}{0} = {3}", name(i), name(j), both(i, j, &now), both(j, i, &now)))
        }
        (_, Law::Open(w)) => ("交換は未定".into(), format!("交換法則: {}", why(page, &w))),
    };
    let (group, group_line) = match (whole.associative(), now.associative()) {
        (Law::Holds, _) => ("結合する".to_string(), format!("結合法則: 成り立つ（基底のどの 3 つでも）{fixed}")),
        (_, Law::Holds) => ("結合する".into(), format!("結合法則: 成り立つ{place}")),
        (_, Law::Fails([i, j, k])) => {
            let unit = |k| now.unit_vector(k);
            let left = now.product(i, j).and_then(|p| now.times(&p, &unit(k)).ok()).map_or("未定".into(), |v| element(&now, &v, false));
            let right = now.product(j, k).and_then(|p| now.times(&unit(i), &p).ok()).map_or("未定".into(), |v| element(&now, &v, false));
            if marks.is_empty() {
                marks.extend([(i, j), (j, k)]);
            }
            ("結合しない".into(), format!("結合法則: 成り立たない。初めに壊れるのは ({0}{1}){2} = {left} と {0}({1}{2}) = {right}", name(i), name(j), name(k)))
        }
        (_, Law::Open(w)) => ("結合は未定".into(), format!("結合法則: {}", why(page, &w))),
    };
    ([unit, swap, group], vec![unit_line, swap_line, group_line], marks)
}

/// 括弧積の法則の文と、囲む升。はじめの 2 つは、要約に使う短い文
fn bracket_laws(page: &Page) -> ([String; 2], Vec<String>, Vec<(usize, usize)>) {
    let whole = &page.table;
    let now = whole.map(|c| vanish::at_sliders(c, &page.sheet.params)).unwrap_or_else(|| (**whole).clone());
    let place = if whole.coefficients().any(|c| !c.is_number()) { "（スライダーの今の値で）" } else { "" };
    let name = |i: usize| now.names[i][0].clone();
    let shown = |v: Element| element(&now, &v, false);
    let mut marks = Vec::new();
    let (flip, flip_line) = match (whole.alternating(), now.alternating()) {
        (Law::Holds, _) => ("交代".to_string(), "交代: 成り立つ（[x, x] = 0 と [y, x] = −[x, y]）".to_string()),
        (_, Law::Holds) => ("交代".into(), format!("交代: 成り立つ{place}")),
        (_, Law::Fails((i, j))) => {
            marks.extend([(i, j), (j, i)]);
            let both = |i, j| now.product(i, j).map_or("未定".into(), shown);
            ("交代でない".into(), format!("交代: 成り立たない。初めに壊れるのは [{0}, {1}] = {2} と [{1}, {0}] = {3}", name(i), name(j), both(i, j), both(j, i)))
        }
        (_, Law::Open(w)) => ("交代は未定".into(), format!("交代: {}", why(page, &w))),
    };
    let (jacobi, jacobi_line) = match (whole.jacobi(), now.jacobi()) {
        (Law::Holds, _) => ("ヤコビの恒等式が成り立つ".to_string(), "ヤコビの恒等式 [x, [y, z]] + [y, [z, x]] + [z, [x, y]] = 0: 成り立つ（基底のどの 3 つでも）".to_string()),
        (_, Law::Holds) => ("ヤコビの恒等式が成り立つ".into(), format!("ヤコビの恒等式: 成り立つ{place}")),
        (_, Law::Fails(at)) => {
            let left = now.jacobiator(at).map_or("未定".into(), shown);
            ("ヤコビの恒等式が壊れる".into(), format!("ヤコビの恒等式: 成り立たない。初めに壊れるのは x, y, z = {}, {}, {} で、左辺は {left}", name(at[0]), name(at[1]), name(at[2])))
        }
        (_, Law::Open(w)) => ("ヤコビの恒等式は未定".into(), format!("ヤコビの恒等式: {}", why(page, &w))),
    };
    ([flip, jacobi], vec![flip_line, jacobi_line], marks)
}

/// 基底 $1,e$ の $e^2=pe+q$
fn quadratic(page: &Page) -> Option<[Term; 2]> {
    page.sheet.letter.as_ref()?;
    let v = page.table.product(1, 1)?;
    Some([v[1].clone(), v[0].clone()])
}

/// $e^2=pe+q$ の種類（判別式 $p^2+4q$ の符号）
fn quadratic_kind(page: &Page, [p, q]: &[Term; 2]) -> (String, String) {
    use crate::exact::term::{add, mul, pow};
    let d = super::calc::tidy(add(vec![pow(p.clone(), Term::int(2)), mul(vec![Term::int(4), q.clone()])]));
    let now = vanish::at_sliders(&d, &page.sheet.params).filter(Term::is_number);
    let sign = now.as_ref().and_then(|d| if vanish::vanishes(d) { Some(0) } else { crate::exact::ball::eval(d, 128).ok().filter(|b| !b.contains_zero()).map(|b| if b.to_f64().0 > 0.0 { 1 } else { -1 }) });
    // e² = s なら、共役は a − be
    let conjugate = if vanish::vanishes(p) { format!("(a + be)(a − be) = a² − {}b²", match coefficient(q) {
        s if s.chars().all(char::is_alphanumeric) => s,
        s => format!("({s})"),
    }) } else { "(a + be)(a + pe − be)".into() };
    let conjugate = if vanish::vanishes(p) { conjugate } else { format!("a + be と、e を {} − e に替えたものの積", coefficient(p)) };
    match sign {
        Some(-1) => ("複素数と同じ種類".into(), format!("0 でない元どうしの積は 0 にならない: {conjugate} が 0 になるのは a = b = 0 だけ")),
        Some(0) => ("二重数と同じ種類".into(), format!("零因子がある: {conjugate} が 0 になる直線が、重なって 1 本")),
        Some(_) => ("分かれる（分解型複素数と同じ種類）".into(), format!("零因子がある: {conjugate} が 0 になる直線が 2 本。その上の元には逆元が無い")),
        None => ("種類は、文字の値で変わる".into(), format!("{conjugate} が 0 になる所は、文字の値が決まらないので言えません")),
    }
}

/// 自分が決める行（積・係数・元の名前）
pub(super) fn defined(page: &Page, line: &str) -> Result<Shown, String> {
    if let Some((_, n)) = page.named.iter().find(|n| n.0 == line) {
        let v = page.element(&page.sheet.elements[n], &Env::new()).map_err(|h| h.text())?;
        let shown = crate::expand::screen_name(n);
        let picture = quadratic(page).map(|q| Picture::Plane(q, Some(v.clone())));
        return Ok(Shown {
            kind: format!("{shown} の定義。{shown} = {}", element(&page.table, &v, false)),
            latex: Some(element(&page.table, &v, true)),
            notes: at_now(page, &Value::Element(v.clone())).into_iter().collect(),
            name: Some(n.clone()),
            uses: uses(page, line, Some(n)),
            picture,
            ..Default::default()
        });
    }
    let t = &page.table;
    let n = t.dim();
    if let Some((_, c)) = page.constants.iter().find(|c| c.0 == line) {
        let known = t.coefficients().count();
        let zero = t.coefficients().filter(|x| !vanish::vanishes(x)).count();
        let shown = crate::expand::screen_name(c);
        let mut notes = vec![format!("{shown}^k_ij は、積 {0}_i {0}_j の {0}_k の係数（下の 2 つが掛ける順、上が答えの向き）", page.basis)];
        if known < n * n * n {
            notes.push("書いていない係数は未定で、0 ではありません。ほかが 0 なら、行の終わりに「ほかは 0」と書いてください".into());
        }
        return Ok(Shown { kind: format!("{shown} の定義。構造定数 {} 個のうち、決まっているのは {known} 個、0 でないのは {zero} 個", n * n * n), notes, name: Some(c.clone()), uses: uses(page, line, Some(c)), ..Default::default() });
    }
    let missing = t.missing();
    let first = page.products.first().is_some_and(|p| p == line);
    let known = n * n - missing.len();
    if !first {
        return Ok(Shown { kind: format!("積の表の続き（{} 個の組のうち {known} 個が決まっています）", n * n), name: Some(page.basis.clone()), uses: uses(page, line, Some(&page.basis)), ..Default::default() });
    }
    let (short, mut notes, marks) = if page.bracket {
        let (short, notes, marks) = bracket_laws(page);
        (short.to_vec(), notes, marks)
    } else {
        let (short, notes, marks) = laws(page);
        (short.to_vec(), notes, marks)
    };
    let title = if page.bracket { "括弧積の表" } else { "積の表" };
    let mut kind = format!("{title}（{n} 次元）: {}", short.join("・"));
    let mut picture = Picture::Table(page.table.clone(), marks);
    if let Some(q) = quadratic(page) {
        let (name, zero) = quadratic_kind(page, &q);
        kind = format!("基底 1, e の積: {name}。{}", short[1..].join("・"));
        notes.push(zero);
        picture = Picture::Plane(q, None);
    }
    if known < n * n {
        let gone: Vec<String> = missing.iter().take(4).map(|(i, j)| format!("{}{}", t.names[*i][0], t.names[*j][0])).collect();
        kind = format!("{title}（{n} 次元）: {} 個の組のうち {known} 個が決まっています。{}", n * n, short.join("・"));
        notes.push(match (&page.outside, &page.why) {
            (Some(o), _) => format!("この範囲では閉じていません（{o}）"),
            (_, Some(w)) => format!("まだ決まっていない積があります（{w}）"),
            _ => format!("まだ決まっていない積: {}{}。0 とは限りません。ほかが 0 なら、行の終わりに「ほかは 0」と書いてください", gone.join("・"), if missing.len() > 4 { " など" } else { "" }),
        });
    }
    notes.push("この積は 2 つの引数のどちらについても線形なので、法則は基底で確かめればすべての元で成り立ちます".into());
    Ok(Shown { kind, notes, name: Some(page.basis.clone()), uses: uses(page, line, Some(&page.basis)), picture: Some(picture), latex: None })
}

/// 番号の文の組「(i, j) = (1, 2)」
fn places(letters: &[String], at: &[i64]) -> String {
    let names: Vec<String> = letters.iter().map(|v| crate::expand::screen_name(&restored(v))).collect();
    let values: Vec<String> = at.iter().map(i64::to_string).collect();
    if letters.len() == 1 { format!("{} = {}", names[0], values[0]) } else { format!("({}) = ({})", names.join(", "), values.join(", ")) }
}

/// 積・係数を使う行
pub(super) fn used(page: &Page, line: &str) -> Result<Shown, String> {
    if line.contains(['⇔', '⇒', '∃', '∨', '⦃']) || line.contains("@exists") {
        return Err("基底の元の式は、値か等式 1 つの形で書いてください".into());
    }
    let (mut text, mut tail) = (line.to_string(), Vec::new());
    // `∀i,j` は、番号の付いた等式ではいつもの読み方
    while let Some(rest) = text.trim_start().strip_prefix("@forall(") {
        let end = crate::views::set_of_sets::matching(&format!("({rest}")).ok_or("∀ の括弧が閉じていません")?;
        tail.push(rest[..end - 1].to_string());
        text = rest[end..].trim_start().trim_start_matches(',').trim().to_string();
    }
    let parts: Vec<String> = crate::views::set_of_sets::split(&text, |c| c == ',').iter().map(|t| t.to_string()).collect();
    let body = parts[0].trim_start_matches('(').to_string();
    let body = if body.len() < parts[0].len() && crate::views::set_of_sets::matching(&parts[0]) == Some(parts[0].len() - 1) { parts[0][1..parts[0].len() - 1].to_string() } else { parts[0].clone() };
    tail.extend(parts[1..].iter().cloned());
    if !page.bracket && page.table.associative() != Law::Holds && unbracketed(&body, &page.basis) {
        return Err("この積は結合法則が確かめられていないので、3 つ以上の積は括弧の付け方で値が変わりえます。(ab)c か a(bc) と書いてください".into());
    }
    let read = |t: &str| compile(t, &page.basis, &page.tables, &[], &page.sheet).map(|x| x.0);
    let picture = |v: &Value| match (quadratic(page), v) {
        (Some(q), Value::Element(v)) => Some(Picture::Plane(q, Some(v.clone()))),
        _ => None,
    };
    let base = Shown { uses: uses(page, line, None), ..Default::default() };
    let Some((l, r)) = sides(&body) else {
        if body.contains(['=', '≠', '<', '>']) {
            return Err("基底の元の式は、値か等式 1 つの形で書いてください".into());
        }
        let e = read(&body)?;
        if let Some(v) = free_letters(&e, &page.sheet).first() {
            return Err(format!("番号 {} の値が決まっていません。等式にするか、Σ で動かしてください", restored(v)));
        }
        let v = page.sheet.value(&e, &Env::new()).map_err(|h| h.text())?;
        let notes = at_now(page, &v).into_iter().collect();
        return Ok(Shown { kind: format!("値 {}", value(page, &v, false)), notes, latex: Some(value(page, &v, true)), picture: picture(&v), ..base });
    };
    let (a, b) = (read(l)?, read(r)?);
    let mut letters = free_letters(&a, &page.sheet);
    letters.extend(free_letters(&b, &page.sheet).into_iter().filter(|v| !letters.contains(v)).collect::<Vec<_>>());
    let plain: Vec<String> = letters.iter().map(|v| restored(v)).collect();
    let range = super::range(&tail, &plain, &page.sheet)?.unwrap_or(page.sheet.range);
    if letters.is_empty() {
        return equation(page, &a, &b, base);
    }
    let (kind, notes) = compared(&page.sheet, &a, &b, &letters, &vec![range; letters.len()], &|v| value(page, v, false));
    Ok(Shown { kind, notes, ..base })
}

/// 番号を動かした比べ: 種類の文と注。`show` は値の書き方
pub(super) fn compared(sheet: &Sheet, a: &Expr, b: &Expr, letters: &[String], ranges: &[(i64, i64)], show: &dyn Fn(&Value) -> String) -> (String, Vec<String>) {
    let mut at: Vec<i64> = ranges.iter().map(|r| r.0).collect();
    let (mut count, mut now, mut open): (usize, bool, Option<String>) = (0, false, None);
    let job = crate::timing::job();
    loop {
        if job.out_of_time() {
            open = Some(Halt::Late.text());
            break;
        }
        let env: Env = letters.iter().cloned().zip(at.iter().copied()).collect();
        count += 1;
        match sheet.value(a, &env).and_then(|x| Ok((x, sheet.value(b, &env)?))).and_then(|(x, y)| Ok((sheet.differences(x.clone(), y.clone())?, x, y))) {
            Ok((d, x, y)) => match verdict(&d, &sheet.params) {
                Verdict::Always => {}
                Verdict::Now => now = true,
                Verdict::Fails(p) => {
                    let place = if p.is_empty() { String::new() } else { format!("、{}", vanish::point_text(&p)) };
                    let first = if letters.is_empty() { String::new() } else { format!("{}{place} で、", places(letters, &at)) };
                    return (format!("成り立たない（偽）。{first}左 {}、右 {}", show(&x), show(&y)), vec!["番号の小さい順に調べて、初めに外れた所です".into()]);
                }
                Verdict::Unknown => {
                    open.get_or_insert(format!("{} で、差が 0 かを決められません", places(letters, &at)));
                }
            },
            Err(h) => {
                open.get_or_insert(format!("{} で、{}", places(letters, &at), h.text()));
            }
        }
        if !advance(&mut at, ranges) {
            break;
        }
    }
    let kind = match open {
        Some(w) => format!("真か偽か、まだ言えません（{w}）"),
        None if now || sheet.fixed.get() => "成り立つ（真）。スライダーの今の値で".into(),
        None => "成り立つ（真）".into(),
    };
    let names: Vec<String> = letters.iter().map(|v| crate::expand::screen_name(&restored(v))).collect();
    let same = ranges.windows(2).all(|w| w[0] == w[1]);
    let place = match ranges.first() {
        Some(r) if same => format!("番号 {} を {} から {} まで動かした", names.join(", "), r.0, r.1),
        _ => format!("番号 {} を、それぞれの範囲で動かした", names.join(", ")),
    };
    (kind, if letters.is_empty() { Vec::new() } else { vec![format!("{place} {count} 通りを調べました")] })
}

/// 番号の文字の無い等式
fn equation(page: &Page, a: &Expr, b: &Expr, base: Shown) -> Result<Shown, String> {
    let x = page.sheet.value(a, &Env::new()).map_err(|h| h.text())?;
    let y = page.sheet.value(b, &Env::new()).map_err(|h| h.text())?;
    let d = page.sheet.differences(x.clone(), y.clone()).map_err(|h| h.text())?;
    // スライダーでない文字は、どの実数でも
    let mut free: Vec<String> = Vec::new();
    d.iter().chain(match (&x, &y) { (Value::Element(v), _) | (_, Value::Element(v)) => v.iter(), _ => [].iter() }).for_each(|t| {
        let mut v = Vec::new();
        crate::exact::solve::collect_syms(t, &mut v);
        v.into_iter().filter(|n| !page.sheet.params.contains_key(n) && !free.contains(n)).collect::<Vec<_>>().into_iter().for_each(|n| free.push(n));
    });
    free.sort();
    let any = if free.is_empty() { String::new() } else { format!("。どの実数 {} でも", free.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", ")) };
    let both = format!("左は {}、右は {}", value(page, &x, false), value(page, &y, false));
    let kind = match verdict(&d, &page.sheet.params) {
        Verdict::Always => format!("成り立つ（真）{any}"),
        Verdict::Now => format!("成り立つ（真）{any}。スライダーの今の値で"),
        Verdict::Fails(p) if p.is_empty() => "成り立たない（偽）".into(),
        Verdict::Fails(p) => format!("成り立たない（偽）。{} のとき外れる", vanish::point_text(&p)),
        Verdict::Unknown => "真か偽か、この方法では決められません".into(),
    };
    let mut notes = vec![both];
    if page.bracket {
        notes.push("括弧積は [y, x] = −[x, y] とします。書いていない順の積は、ここから決まります".into());
    }
    Ok(Shown { kind, notes, ..base })
}
