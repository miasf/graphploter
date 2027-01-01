//! 行列の写像の微分に名前を付けた行: $L(H)=Df(X)[H]$・$L=Df(X)$・$Y=Df(X)[H]$ と、その名前を使う行（$X,H$ は決めていなくてもよい）。
//!
//! 決めていない行列の式 $Y=XH+HX$ も、一覧に行列の写像の微分があるときだけ、行列の式と読む（$V=IR$ のような数の式と区別する）。
//! 名前は、右辺を計算した式（積の順を保つ）に開いてから、[`super::read`] と同じに両辺を比べる

use super::*;

/// 名前を決める行 1 つ
struct Rule {
    name: String,
    /// $L(H)$ の H。無ければ式の名前
    arg: Option<String>,
    body: String,
    /// もとの行
    line: String,
    /// 行列の写像の微分を開いた
    derived: bool,
}

fn undecided_name(sheet: &Sheet, n: &str) -> bool {
    n.chars().count() == 1 && n.chars().all(|c| c.is_ascii_uppercase()) && !taken(sheet, n) && !sheet.params.contains_key(n) && !matches!(n, "D" | "T" | "I")
}

/// 文の中の行列の写像の微分を、計算した式に
fn derived(text: &str, sheet: &Sheet) -> Option<String> {
    let round = parenthesized(text, sheet);
    let text = round.as_deref().unwrap_or(text);
    let mut left = text.to_string();
    let mut found = false;
    // 1 か所ずつ
    for _ in 0..16 {
        let Some(s) = Scan::new(&left) else { return None };
        let Some((f, t)) = (0..s.len_tokens()).find_map(|k| {
            let f = super::found(&s, k)?;
            let piece = s.chars(s.start(f.from), s.end(f.to));
            // 微分だけの文は、計算した式か、式のままの答え
            let t = valued(&piece, sheet)?;
            Some((f, t))
        }) else { break };
        left = format!("{}({t}){}", s.chars(0, s.start(f.from)), s.chars(s.end(f.to), s.len()));
        found = true;
    }
    found.then_some(left)
}

/// 微分 1 つの式の文
fn valued(piece: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(piece)?;
    let f = super::found(&s, 0).filter(|f| !f.along.is_empty() && f.more.is_empty())?;
    let open = |n: &str| undecided_name(sheet, n);
    let matrices = |n: &str| defined(sheet, n) || open(n);
    let matrix = |t: &str| Scan::new(t).is_some_and(|s| s.names().iter().any(|n| matrices(n)));
    if !matrix(&f.at) || !matrix(&f.along) || [&f.at, &f.along].iter().any(|t| t.contains('⟦')) {
        return None;
    }
    let names = names(sheet);
    let parse = |t: &str| crate::parser::parse_with(t, &names).ok();
    let reader = Reader { sheet, matrices: &matrices };
    let (letter, body) = match &f.body {
        Map::Named(n) => {
            let (v, b) = function(sheet, n)?;
            let [v] = v.as_slice() else { return None };
            (v.clone(), parse(&b)?)
        }
        Map::Arrow(v, b) => (v.clone(), parse(b)?),
        Map::Op(o) => ("X".to_string(), Expr::Op { op: o.clone(), args: vec![Expr::Var("X".into())] }),
        Map::Body => return None,
    };
    let at = |t: &str| reader.both(&parse(t)?, &[], 0).ok().map(|p| p.v);
    let d = reader.both(&body, &[(letter, Pair { v: at(&f.at)?, d: at(&f.along)? })], 0).ok()?.d;
    Some(shown(&d, Style::Engine))
}

/// 一覧の行を読む
fn rule(line: &str, sheet: &Sheet) -> Option<Rule> {
    let (head, right) = line.split_once('=')?;
    if right.contains(['=', '⦃', '∈', '∀', '∃', '⇒', '⇔']) {
        return None;
    }
    let h = Scan::new(head)?;
    let Tok::Var(name) = h.tok(0)? else { return None };
    let mut arg = match (h.len_tokens(), h.tok(1), h.tok(2)) {
        (1, ..) => None,
        (4, Some(Tok::LParen), Some(Tok::Var(a))) if a.chars().all(|c| c.is_ascii_uppercase()) => Some(a.clone()),
        _ => return None,
    };
    // L=Df(X) は、L(H)=Df(X)[H]
    let mut text = right.trim().to_string();
    if arg.is_none() {
        if let Some(t) = unapplied(&text, sheet) {
            let new = ["H", "K", "V", "W"].into_iter().find(|h| !generic_uses(line, h))?;
            text = format!("{t} @gauss({new})");
            arg = Some(new.into());
        }
    }
    let own = Sheet::new(sheet.params, &sheet.lines.iter().filter(|l| arg.as_ref().is_none_or(|a| l.split_once('=').is_none_or(|(h, _)| h.trim() != a))).cloned().collect::<Vec<_>>(), &[]);
    let new = derived(&text, &own);
    let body = new.clone().unwrap_or(text);
    Some(Rule { name: name.clone(), arg, body, line: line.trim().into(), derived: new.is_some() })
}

/// 名前を使う行・決める行。どちらでもなければ None
pub(super) fn early(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if taken(sheet, "D") || line.contains(['⦃', '∈', '∀', '∃', '⇒', '⇔', '⟦']) || !sheet.lines.iter().any(|l| l.contains('D')) {
        return Ok(None);
    }
    let line = line.trim();
    let mut rules: Vec<Rule> = Vec::new();
    for l in &sheet.lines {
        if let Some(r) = rule(l.trim(), sheet) {
            // 初めの行が名前を決め、後の行は等式
            if !rules.iter().any(|x| x.name == r.name) {
                rules.push(r);
            }
        }
    }
    let here = derived(line, sheet).is_some();
    if !here && !rules.iter().any(|r| r.derived) {
        return Ok(None);
    }
    let open_in = |t: &str, but: Option<&String>| Scan::new(t).map(|s| s.names()).unwrap_or_default().into_iter().any(|n| Some(&n) != but && undecided_name(sheet, &n));
    rules.retain(|r| r.derived || r.arg.is_none() && open_in(&r.body, None));
    let used = Scan::new(line).map(|s| s.names()).unwrap_or_default();
    let own = rules.iter().position(|r| r.line == line);
    if own.is_none() && !rules.iter().any(|r| used.contains(&r.name)) {
        return Ok(None);
    }
    // 名前を開いた一覧: 写像は L(H)=式、式の名前は (式) に
    let lines: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != line).map(|l| {
        rules.iter().find(|r| r.line == l.trim()).and_then(|r| r.arg.as_ref().map(|a| format!("{}({a})={}", crate::views::written(&r.name), r.body))).unwrap_or_else(|| l.clone())
    }).collect();
    let now = Sheet::new(sheet.params, &lines, &[]);
    let inlined = |t: &str, but: &str| {
        let mut t = t.to_string();
        for _ in 0..8 {
            let new = rules.iter().filter(|r| r.arg.is_none() && r.name != but && !sheet.returns(&r.name)).fold(t.clone(), |t, r| super::super::direction::renamed(&t, &r.name, &format!("({})", r.body)));
            if new == t {
                break;
            }
            t = new;
        }
        t
    };
    let names = names(&now);
    let matrices = |n: &str| defined(sheet, n) || undecided_name(sheet, n);
    let value = |t: &str, arg: Option<&String>| -> Option<Val> {
        let matrices = |n: &str| arg.is_some_and(|a| a == n) || matrices(n);
        let reader = Reader { sheet: &now, matrices: &matrices };
        let t = derived(t, &now).unwrap_or_else(|| t.to_string());
        reader.both(&crate::parser::parse_with(t.trim(), &names).ok()?, &[], 0).ok().map(|p| p.v)
    };
    let text = |v: &Val| super::super::show::words(&shown(v, Style::Latex)).unwrap_or_else(|| "右下の式".into());
    super::super::remember(used.into_iter().filter(|n| taken(sheet, n)).collect());
    if let Some(r) = own.map(|k| &rules[k]) {
        let Some(v) = value(&inlined(&r.body, &r.name), r.arg.as_ref()) else { return Ok(None) };
        let name = crate::expand::screen_name(&r.name);
        let kind = match &r.arg {
            Some(a) => format!("{name} は、行列の写像 {a} ↦ {}（積の順を保って計算しました）", text(&v)),
            // 値の決まる行列は、ふつうの行列の行
            None if !open_in(&r.body, None) => {
                let Some((t, _)) = super::super::with_definitions(&now, || crate::exact::evaluate_term(&shown(&v, Style::Engine), sheet.params).ok()) else { return Ok(None) };
                return Ok(Some(format!("{}={}", crate::views::written(&r.name), crate::exact::latex::to_engine(&t))));
            }
            None => format!("{name} は、決めていない行列の式 {}（積の順を保って計算しました）", text(&v)),
        };
        notes.push(kind.clone());
        let mark = super::super::answer(Answer { kind, latex: String::new() });
        crate::textbook::hypercomplex::define(&mark, &r.name);
        return Ok(Some(mark));
    }
    let Some(sides) = line.split('=').map(|t| value(&inlined(t.trim(), ""), None)).collect::<Option<Vec<Val>>>() else { return Ok(None) };
    if !sides.iter().any(|v| { let mut l = Vec::new(); letters_of(v, &mut l); l.iter().any(|(n, _)| undecided_name(sheet, n)) }) {
        // どの行列も決まっている
        return Ok(Some(sides.iter().map(|v| format!("({})", shown(v, Style::Engine))).collect::<Vec<_>>().join("=")));
    }
    notes.push("名前を、行列の写像の微分の式に開いて計算しました（積の順を保つ）".into());
    judged(&sides).map(Some)
}
