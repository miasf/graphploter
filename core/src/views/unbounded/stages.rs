//! 段の共通部分 $C=\bigcap_nC_n$ の行（文書 42 の ST9）。計算は `views/recursion/limit.rs`。
//!
//! - $C$ だけの行・定義の行: 段の図に、長さ・内部・コンパクト・孤立点の有無を添える
//! - 集合どうしの文 $C^\circ=\varnothing$・$C+C=[0,2]$・$C\subseteq[0,1]$・$\{0,1\}\subseteq C$・$C=\frac C3\cup(\frac23+\frac C3)$: 写像から示せるときだけ
//!   真偽を言い、示せなければ「決められません」
//! - 所属 $\frac14\in C$ と、∧・∀ の中は `belongs.rs` の道（ここでは見ない）

use super::{open, truth};
use crate::views::recursion::{self, limit::{self, Attractor, Side}};
use crate::views::set_of_sets::{bare, matching, name_of, outside, split};
use crate::views::{Row, Shaped};

/// 文の中の `@bigcap(…) C_(n)` の範囲（全部の終わりまで）
fn big(text: &str) -> Option<(usize, usize)> {
    let from = text.find("@bigcap(")?;
    let open = from + "@bigcap".len();
    let mut end = open + matching(&text[open..])? + 1;
    end += text[end..].len() - text[end..].trim_start().len();
    end += text[end..].find("_(")? + 1;
    end += matching(&text[end..])? + 1;
    Some((from, end))
}

/// 片側の集合
fn side(text: &str) -> Option<Side> {
    let t = bare(text);
    if let Some(inner) = t.strip_suffix("^(°)").or_else(|| t.strip_prefix("@interior")) {
        return side(inner)?.interior();
    }
    // 極限の集合は閉じているので、閉包は自分
    if let Some(inner) = t.strip_prefix("conj").map(str::trim).filter(|i| i.starts_with('(') && matching(i) == Some(i.len() - 1)) {
        return side(inner);
    }
    if big(t).is_none() {
        return limit::pieces(t);
    }
    let parts = split(t, |c| c == '∪');
    if parts.len() > 1 {
        return limit::joined(parts.into_iter().map(side).collect::<Option<_>>()?);
    }
    let (mut rest, mut out, mut limits) = (t, String::new(), Vec::<Attractor>::new());
    while let Some((from, to)) = big(rest) {
        let stages = crate::views::limits::stages(&crate::parser::parse_set(&rest[from..to], &crate::expand::names()).ok()?)?;
        out.push_str(&rest[..from]);
        out.push_str(&format!("{{{}}}", limit::limit_letter(limits.len())));
        limits.push(limit::system(&stages.recursion)?.attractor()?);
        rest = &rest[to..];
        if limits.len() > 6 {
            return None;
        }
    }
    limit::combined(&(out + rest), &limits)
}

const UNSURE: &str = "段の写像からは示せません。段を途中まで並べても、極限のことは言えません";

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !text.contains("@bigcap(") || !recursion::in_use() {
        return Ok(Shaped::No);
    }
    // 定義の行 C=⋂C_n と、⋂C_n だけの行
    let (name, body) = match text.split_once('=') {
        Some((l, r)) if name_of(l).is_some() && r.trim().starts_with("@bigcap(") => (name_of(l), r.trim()),
        _ => (None, text),
    };
    if big(body).is_some_and(|b| b == (0, body.len())) {
        return alone(row, name, body);
    }
    let at = outside(text, |c| "=≠∈∉⊆⊇⊂⊃⊊⊋⊄⊈∧∨⇒⇔<>≤≥∣".contains(c));
    let [(k, sign)] = at[..] else { return Ok(Shaped::No) };
    if !"=≠⊆⊇⊂⊃⊊⊋⊄⊈".contains(sign) || crate::views::measure::value_row(text) {
        return Ok(Shaped::No);
    }
    let (l, r) = (&text[..k], &text[k + sign.len_utf8()..]);
    if [l, r].iter().any(|s| s.contains("abs(") || s.contains("mu ") || s.contains("{lambda}")) {
        return Ok(Shaped::No);
    }
    let (Some(a), Some(b)) = (side(l), side(r)) else {
        // 段の行が縮める 1 次の写像でないときは、今までの道へ
        return Ok(if big(l).or_else(|| big(r)).is_some() { Shaped::Scene(open(UNSURE)) } else { Shaped::No });
    };
    let answer = match sign {
        '=' => a.equals(&b),
        '≠' => a.equals(&b).map(|(v, w)| (!v, w)),
        '⊆' | '⊂' => a.within(&b),
        '⊇' | '⊃' => b.within(&a),
        '⊈' | '⊄' => a.within(&b).map(|(v, w)| (!v, w)),
        '⊊' | '⊋' => {
            let (small, large) = if sign == '⊊' { (&a, &b) } else { (&b, &a) };
            match (small.within(large), large.within(small)) {
                (Some((false, w)), _) => Some((false, w)),
                (_, Some((true, _))) => Some((false, "同じ集合です".into())),
                (Some((true, _)), Some((false, w))) => Some((true, w)),
                _ => None,
            }
        }
        _ => None,
    };
    let mut s = match answer {
        Some((v, why)) => truth(v, &why),
        None => open(UNSURE),
    };
    for (t, side) in [(l, &a), (r, &b)] {
        if t.contains('+') || t.contains('-') {
            if let Side::Pieces(_) = side {
                s.note("和・差も、段の写像どうしを足した写像の合併で決まる集合です。両端の間を写した区間が、すき間なくつながります");
            }
        }
        if t.contains('°') || t.contains("@interior") {
            s.note("長さ 0 の閉集合は区間を含まないので、内部は空です");
        }
    }
    Ok(Shaped::Scene(s))
}

/// 集合だけの行の図と、分かること
fn alone(row: &Row, name: Option<String>, body: &str) -> Result<Shaped, String> {
    let inner = Row { source: body, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings };
    let Shaped::Scene(mut s) = recursion::endless_row(&inner)? else { return Ok(Shaped::No) };
    let stages = crate::parser::parse_set(body, &crate::expand::names()).ok().and_then(|e| crate::views::limits::stages(&e)).filter(|s| !s.or);
    if let Some((sys, a)) = stages.and_then(|s| limit::system(&s.recursion)).and_then(|s| s.attractor().map(|a| (s, a))) {
        let one = a.hull().is_some_and(|(lo, hi)| lo == hi);
        s.note("閉じた有界な集合の列の共通部分なので、空でないコンパクト集合です");
        if a.length() == Some(crate::exact::num::Rat::ZERO) {
            s.note(match sys.rate().zip(sys.length()) {
                Some((q, l)) => format!("長さ 0（段の長さは {} × ({})ⁿ）。内部は空です", limit::shown(&l), limit::shown(&q)),
                None => "長さ 0。内部は空です".into(),
            });
        }
        if one {
            s.note("1 点だけの集合です");
        } else {
            s.note("どの点のいくらでも近くにも、この集合のほかの点があります（孤立点が無い）");
        }
    }
    if let Some(n) = name {
        let kind = s.kind.clone();
        crate::expand::mark_def_line(&n, Some(kind));
    }
    Ok(Shaped::Scene(s))
}
