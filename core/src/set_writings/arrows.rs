//! 名前の無い写像の定義域・値域 $\operatorname{dom}(x\mapsto\sqrt{4-x^2})$・$\operatorname{im}(x\in[0,2]\mapsto x^2)$。
//!
//! 写像に、一覧で使っていない名前 $f$ を付けた行 $f(x)=\sqrt{4-x^2}$ を足して、$\operatorname{dom}f$・$\operatorname{im}f$ にする。
//! 動く範囲 $D$ を書いた写像の定義域は $D$（式に値がある所だけ）、値域は像 $f(D)$

use super::{matching, name_of, placed, split, tuple, Page, Told};

const DOMAIN: [&str; 4] = ["{dom}", "{Dom}", "{domain}", "{Domain}"];
const IMAGE: [&str; 7] = ["Im", "{ran}", "{Ran}", "{range}", "{Range}", "{im}", "{image}"];

/// 写像 `x↦式`・`x∈D↦式`・`x↦式, x∈D` の、引数・範囲・式
fn arrow(text: &str) -> Option<(&str, Option<&str>, &str)> {
    let (left, right) = text.split_once('↦')?;
    let left = left.trim();
    let (mut right, mut range) = (right.trim(), None);
    let parts = split(right, |c| c == ',');
    if let [body, cond] = parts[..] {
        range = Some(cond.split_once('∈').filter(|(v, _)| v.trim() == left)?.1.trim());
        right = body;
    } else if parts.len() > 2 {
        return None;
    }
    let left = match left.split_once('∈') {
        Some((v, d)) if range.is_none() => {
            range = Some(d.trim());
            v.trim()
        }
        Some(_) => return None,
        None => left,
    };
    let own = tuple(left).map_or_else(|| vec![left], |v| v);
    let plain = own.iter().enumerate().all(|(k, v)| name_of(v).as_deref() == Some(*v) && !own[..k].contains(v));
    (plain && !right.is_empty() && !right.contains('↦')).then_some((left, range, right))
}

/// 写像の名前（同じ写像には、同じ名前）
fn name(args: &str, body: &str, page: &Page, told: &mut Told) -> Option<String> {
    let key = format!("({})={body}", args.trim_matches(['(', ')']));
    if let Some((_, n)) = page.named.borrow().iter().find(|n| n.0 == key) {
        return Some(n.clone());
    }
    let mut named = page.named.borrow_mut();
    let n = ["f", "g", "h", "p", "q", "F", "G", "H", "φ", "ψ"].iter().find(|n| page.free(n) && !named.iter().any(|x| x.1 == **n))?.to_string();
    told.more.push(format!("{n}{key}"));
    named.push((key, n.clone()));
    Some(n)
}

pub(super) fn read(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    if !line.contains('↦') {
        return Ok(None);
    }
    let mut out = line.to_string();
    let (mut from, mut changed) = (0, false);
    while let Some((k, head)) = DOMAIN.iter().chain(&IMAGE).filter_map(|h| out[from..].find(h).map(|k| (k + from, *h))).min_by_key(|m| (m.0, std::cmp::Reverse(m.1.len()))) {
        from = k + head.len();
        let rest = &out[from..];
        let lead = rest.len() - rest.trim_start().len();
        let Some(end) = rest[lead..].starts_with('(').then(|| matching(&rest[lead..])).flatten() else { continue };
        if out[..k].chars().last().is_some_and(char::is_alphanumeric) {
            continue;
        }
        let Some((args, range, body)) = arrow(&rest[lead + 1..lead + end]) else { continue };
        let Some(f) = name(args, body, page, told) else { continue };
        let new = match (DOMAIN.contains(&head), range) {
            (true, None) => format!("{{dom}} {f}"),
            (true, Some(d)) => format!("({d})∩{{dom}} {f}"),
            // 引数が 2 つ以上なら、平面・空間の全体の像（線型写像の Im と読まれないように）
            (false, None) if tuple(args).is_some() => format!("{f}({})", vec!["[-∞,∞]"; tuple(args).map_or(1, |v| v.len())].join("×")),
            (false, None) => format!("Im {f}"),
            (false, Some(d)) => format!("{f}({d})"),
        };
        let to = from + lead + end + 1;
        told.note(format!("{} は、矢印の写像に付けた名前です", crate::expand::pretty_name(&f)));
        let (a, b) = (out[..k].to_string(), out[to..].to_string());
        out = placed(&a, &new, &b);
        from = a.len() + new.len();
        changed = true;
    }
    Ok(changed.then_some(out))
}
