//! 数で生成する群 $\langle6,10,15\rangle_{\mathbb Z}$・$\langle4,6\rangle$（整数倍の和の全部）を、最大公約数の倍数の集合 $\mathbb Z$・$2\mathbb Z$ に。
//!
//! ⟨a, b⟩ は内積の記号でもあるので、下付きの $\mathbb Z$ があるか、中身が全部数のとき（内積にならない）だけ読む。ほかの群の行
//! （$G=\mathbb Z/12\mathbb Z$ など）があるときの $\langle4\rangle$ は、その群の中の部分群（`groups.rs`）

use super::super::{float, negative, rational, zero};
use super::{quietly, Answer, Page};
use crate::exact::num::{gcd, lcm, Int, Rat};
use crate::exact::term::{div, neg, Term};
use crate::views::set_of_sets::{matching, split};

/// `ℤ/12ℤ`・`S_3` のような、有限の群の行があるか
fn grouped(page: &Page, line: &str) -> bool {
    page.lines.iter().any(|l| {
        l != line && {
            let digit = |w: &str| l.match_indices(w).any(|(k, _)| l[k + w.len()..].starts_with(|c: char| c.is_ascii_digit() || c == '('));
            l.contains("ℤ/") || l.contains("^(×)") || ["S_", "A_", "D_", "Q_", "V_"].iter().any(|w| digit(w))
        }
    })
}

/// 数だけの群の文（最大公約数の倍数）。数でない生成元なら None
fn group(items: &[&str], page: &Page) -> Result<Option<(String, String)>, String> {
    let mut values: Vec<Term> = Vec::new();
    for t in items {
        let v = quietly(page, t, |row| super::super::values(row, t, "生成元"));
        match v {
            Ok((v, _)) if v.len() == 1 && zero(&v[0].1) => values.push(v[0].0.clone()),
            _ => return Ok(None),
        }
    }
    values.retain(|v| !zero(v));
    let Some(first) = values.first().cloned() else { return Ok(Some(("⦃0⦄".into(), "{0}".into()))) };
    // 1 つ目で割った比が全部分数なら、1 つの数の倍数の全部
    let mut ratios: Vec<Rat> = Vec::new();
    for v in &values {
        match rational(&div(v.clone(), first.clone())) {
            Ok(Some(r)) => ratios.push(r),
            Ok(None) => return Err("生成元の比が無理数なので、整数倍の和は数直線に詰まっていて、1 つの数の倍数になりません".into()),
            Err(()) => return Err("生成元の比が分数かを決められません".into()),
        }
    }
    let d = ratios.iter().fold(Int::ONE, |l, r| lcm(&l, &Int::from(r.denominator().clone())));
    // gcd(p/q の並び) = gcd(分子を通分したもの)/分母
    let whole = ratios.iter().fold(Int::ZERO, |g, r| gcd(&g, &(r.numerator() * (&d / Int::from(r.denominator().clone())))));
    let step = crate::exact::term::mul(vec![Term::Num(Rat::from(whole) / Rat::from(d)), first]);
    let step = if negative(&step) { neg(step) } else { step };
    let text = match step.as_rat() {
        Some(q) if *q == Rat::ONE => "ℤ".into(),
        Some(q) if *q.denominator() == crate::exact::num::Nat::ONE => format!("{}ℤ", q.numerator()),
        _ if float(&step).is_finite() => format!("({})ℤ", crate::exact::latex::to_engine(&step)),
        _ => return Ok(None),
    };
    let shown = Some(super::space::number(&step)).map(|n| if n == "1" { "ℤ".into() } else if n.contains('/') { format!("({n})ℤ") } else { format!("{n}ℤ") });
    Ok(shown.map(|s| (text, s)))
}

pub(super) fn read(line: &str, page: &Page) -> Result<Option<Answer>, String> {
    let named = line.replace("{gen}_(ℤ)(", "@zspan(");
    let line = named.as_str();
    if !["@zspan(", "@dot(", "@gen("].iter().any(|w| line.contains(w)) || line.contains("^(×)") {
        return Ok(None);
    }
    // ⟨4⟩ ∩ ⟨6⟩ = {0}・⟨4⟩ = {4k ∣ k ∈ G} は、どの群の中かが決まらないと読めない
    if line.contains("@gen(") && line.contains('⦃') && !line.contains("∈ℤ⦄") {
        return Ok(None);
    }
    // ⟨4⟩ だけの行も、群の行を足すように言う今までの道
    if line.trim().strip_prefix("@gen").is_some_and(|t| t.starts_with('(') && matching(t).is_some_and(|e| e + 1 == t.len())) {
        return Ok(None);
    }
    let mut text = line.to_string();
    let mut notes: Vec<String> = Vec::new();
    for word in ["@zspan", "@dot", "@gen"] {
        let mut from = 0;
        while let Some(k) = text[from..].find(&format!("{word}(")).map(|k| k + from) {
            let open = k + word.len();
            let Some(end) = matching(&text[open..]).map(|e| open + e) else { break };
            from = open;
            let named = word == "@zspan";
            // 商の割る側 ℤ/⟨4,6⟩ は、商の行が読む
            if text[..k].trim_end().ends_with('/') || !named && grouped(page, line) {
                continue;
            }
            let inner = text[open + 1..end].to_string();
            let items: Vec<&str> = split(&inner, |c| c == ',').into_iter().map(str::trim).collect();
            // 巡回置換 (1 2 3 4) の生成する群は、群の行が読む
            let cycle = |t: &str| t.starts_with('(') && !t.contains(',') && t.split_whitespace().count() > 1;
            if items.iter().any(|t| t.is_empty() || !named && cycle(t)) {
                continue;
            }
            // 点の生成元
            let points = named && items.iter().all(|t| t.starts_with('(') && t.ends_with(')') && split(&t[1..t.len() - 1], |c| c == ',').len() > 1);
            let new = if points { Some((items.iter().map(|t| format!("ℤ{t}")).collect::<Vec<_>>().join("+"), String::new())) } else { group(&items, page)? };
            let Some((new, value)) = new else {
                if named {
                    return Err("⟨ ⟩_ℤ の中には、数か、同じ成分の数の点を並べてください".into());
                }
                continue;
            };
            page.reads(&inner);
            let shown = format!("⟨{}⟩", items.iter().map(|t| super::space::shown(t)).collect::<Vec<_>>().join(", "));
            notes.push(if points { format!("{shown} は、点の整数倍の和の全部です") } else { format!("{shown} は、整数倍の和の全部です。{shown} = {value}") });
            let new = if points { format!("({new})") } else { new };
            text.replace_range(k..=end, &new);
            from = k + new.len();
        }
    }
    // 片側だけの ℤ は「ℤ を決める行」と読まれるので、等しいかを問う行の形に
    if text != line {
        for sign in ['=', '≠'] {
            if let [l, r] = split(&text, |c| c == sign).as_slice() {
                let (l, r) = (l.trim().to_string(), r.trim().to_string());
                if l == "ℤ" {
                    text = format!("1ℤ{sign}{r}");
                }
            }
        }
    }
    Ok((text != line).then(|| Answer::Text(text, notes)))
}
