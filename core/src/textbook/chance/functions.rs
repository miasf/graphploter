//! 決めていない関数の入った条件つき平均: $E[g(Y)E[X\mid Y]]=E[g(Y)X]$・$E[h(Y)X\mid Y]=h(Y)E[X\mid Y]$。
//!
//! - 真: $g(Y)$ を新しい確率変数 $W$ に置き、条件 $\mid Y$ を $\mid Y,W$ にする（$W$ は $Y$ で決まるので、条件は変わらない）。
//!   どの $X,Y,W$ でも成り立てば、どの関数 $g$ でも成り立つ。$X\perp Y$ の下では $X\perp W$ でもある
//! - 偽: $g(y)=y,\ y^2,\ y+1$ を入れて、[`super::claims`] が反例を見つけたとき

use super::claims;
use super::tree::random;
use super::{Told, UNSURE};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;
use crate::views::set_of_sets::{name_of, split};

const FUNCTIONS: [&str; 8] = ["f", "g", "h", "u", "phi", "varphi", "psi", "k"];

/// 関数の値 $g(Y)$: 関数の名前・確率変数・字の範囲
struct Value {
    name: String,
    of: String,
    at: (usize, usize),
}

fn values(s: &Scan) -> Option<Vec<Value>> {
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(n)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1)) else { continue };
        if !FUNCTIONS.contains(&n.as_str()) {
            continue;
        }
        let end = s.close(k + 1)?;
        let (Some(Tok::Var(x)), true) = (s.tok(k + 2), end == k + 3) else { return None };
        random(x).then_some(())?;
        out.push(Value { name: n.clone(), of: x.clone(), at: (s.start(k), s.end(end)) });
    }
    Some(out)
}

/// 値を `by` の文に置き換えた行
fn put(s: &Scan, all: &[Value], by: &dyn Fn(&Value) -> String) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for v in all {
        out += &s.chars(from, v.at.0);
        out += &by(v);
        from = v.at.1;
    }
    out + &s.chars(from, s.len())
}

/// 条件 `∣Y]` を `∣Y,W]` に
fn widened(text: &str, more: &[(String, String)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('∣') {
        let from = at + '∣'.len_utf8();
        out += &rest[..from];
        rest = &rest[from..];
        let end = rest.find([']', ')']).unwrap_or(rest.len());
        let by: Vec<String> = split(&rest[..end], |c| c == ',').into_iter().filter_map(name_of).collect();
        out += &rest[..end];
        for (_, w) in more.iter().filter(|(y, _)| by.contains(y)) {
            out += &format!(",{w}");
        }
        rest = &rest[end..];
    }
    out + rest
}

pub(super) fn maybe(row: &str) -> bool {
    (row.contains("E[") || row.contains("V[")) && row.contains('∣') && FUNCTIONS.iter().any(|f| row.contains(&format!("{f}(")) || row.contains(&format!("{f} (")) || row.contains(&format!("{{{f}}}")))
}

pub(super) fn read(t: &str, sheet: &Sheet) -> Told {
    if !maybe(t) || t.contains(['⇒', '⇔', '∀', '∃', '⦃', '⟦', ';', '@']) {
        return None;
    }
    if crate::views::set_of_sets::outside(t, |c| "=<>≤≥".contains(c)).is_empty() {
        return None;
    }
    let s = Scan::new(t)?;
    let all = values(&s).filter(|v| !v.is_empty())?;
    let lines: Vec<&String> = sheet.lines.iter().filter(|l| l.trim() != t).collect();
    // 中身を決めた関数 g(y)=y² は、式を入れて
    let defined: Vec<(String, String, String)> = lines.iter().filter_map(|l| crate::parser::definition_head(l.trim()).map(|h| (l, h))).filter(|(_, (n, _))| all.iter().any(|v| v.name == *n)).filter_map(|(l, (n, args))| Some((n, args.first().filter(|_| args.len() == 1)?.clone(), l.split_once('=')?.1.to_string()))).collect();
    if !defined.is_empty() {
        if !all.iter().all(|v| defined.iter().filter(|d| d.0 == v.name).count() == 1) {
            return None;
        }
        let body = |v: &Value| -> Option<String> {
            let d = defined.iter().find(|d| d.0 == v.name)?;
            super::transforms::text(&crate::parser::parse(&d.2).ok()?.substitute(&|n| (*n == d.1).then(|| crate::parser::Expr::Var(v.of.clone()))))
        };
        all.iter().all(|v| body(v).is_some()).then_some(())?;
        let row = put(&s, &all, &|v| format!("({})", body(v).unwrap_or_default()));
        let (kind, mut used) = claims::read(&row, &row, &Sheet::new(sheet.params, &sheet.lines.iter().filter(|l| l.trim() != t && !defined.iter().any(|d| crate::parser::definition_head(l.trim()).is_some_and(|h| h.0 == d.0))).cloned().collect::<Vec<_>>(), &[row.clone()]))?;
        used.extend(defined.into_iter().map(|d| d.0));
        return Some((kind, used));
    }
    let mut kinds: Vec<(String, String)> = all.iter().map(|v| (v.name.clone(), v.of.clone())).collect();
    kinds.sort();
    kinds.dedup();
    (kinds.len() <= 2).then_some(())?;
    // 使っていない大文字
    let text = sheet.lines.join("\n") + t;
    let mut spare = ["W", "Q", "R", "S", "T", "G", "H", "K"].iter().filter(|n| !text.contains(**n));
    let fresh: Vec<(String, String, String)> = kinds.iter().map(|(f, y)| Some((f.clone(), y.clone(), spare.next()?.to_string()))).collect::<Option<_>>()?;
    let run = |row: &str, more: Vec<String>| {
        let list: Vec<String> = lines.iter().map(|l| l.to_string()).chain(more).collect();
        claims::read(row, row, &Sheet::new(sheet.params, &list, &[row.to_string()]))
    };
    let of = |v: &Value| fresh.iter().find(|f| f.0 == v.name && f.1 == v.of).map_or(String::new(), |f| format!(" {} ", f.2));
    let wide = widened(&put(&s, &all, &of), &fresh.iter().map(|f| (f.1.clone(), f.2.clone())).collect::<Vec<_>>());
    // X⟂Y なら X⟂g(Y)
    let apart: Vec<String> = lines.iter().filter_map(|l| l.split_once(['⟂', '⊥'])).filter_map(|(a, b)| Some((name_of(a)?, name_of(b)?))).flat_map(|(a, b)| {
        fresh.iter().filter_map(|(_, y, w)| if *y == a { Some(format!("{b}⟂{w}")) } else if *y == b { Some(format!("{a}⟂{w}")) } else { None }).collect::<Vec<_>>()
    }).collect();
    let mut seen: Vec<String> = s.names().into_iter().filter(|n| random(n)).collect();
    seen.sort();
    seen.dedup();
    let list = |v: &mut dyn Iterator<Item = &String>| v.map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let mut names: Vec<&String> = kinds.iter().map(|k| &k.0).collect();
    names.dedup();
    if let Some((kind, used)) = run(&wide, apart.clone()) {
        if kind.starts_with("成り立つ（真）") {
            let tied = if apart.is_empty() { "" } else { "（上の行の独立のもとで）" };
            let why = fresh.iter().map(|(f, y, _)| format!("{}({y})", crate::expand::screen_name(f))).collect::<Vec<_>>().join("・");
            let known = fresh.iter().map(|f| f.1.clone()).collect::<Vec<_>>().join("・");
            return Some((format!("成り立つ（真）。平均のある、どの確率変数 {} と、どの関数 {} でも{tied}（{why} は {known} の値で決まるので、{known} を決めた条件つき平均の外に出せます）", list(&mut seen.iter()), list(&mut names.into_iter())), used.into_iter().filter(|n| !fresh.iter().any(|f| f.2 == *n)).collect()));
        }
    }
    for (rule, told) in [("", "y"), ("^(2)", "y²"), ("+1", "y + 1")] {
        let row = put(&s, &all, &|v| format!("({}{rule})", v.of));
        if let Some((kind, used)) = run(&row, Vec::new()).filter(|k| k.0.starts_with("成り立たない（偽）")) {
            let with = names.iter().map(|n| format!("{}(y) = {told}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
            return Some((kind.replacen("反例: ", &format!("反例: {with} と、"), 1), used));
        }
    }
    Some((UNSURE.into(), Vec::new()))
}
