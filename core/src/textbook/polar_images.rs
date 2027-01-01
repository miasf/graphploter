//! 円・円環を動く複素数の、対数と偏角の集合 $\{\operatorname{Log}z\mid|z|=1\}$・$\{\operatorname{Arg}z\mid1<|z|<2\}$ を、極形式の文字の集合に。
//!
//! $z=re^{i\theta}$（$r>0$、$-\pi<\theta\le\pi$）はどの $z\ne0$ にもちょうど 1 組なので、$\operatorname{Log}z=\ln r+i\theta$・$\operatorname{Arg}z=\theta$・$\lvert z\rvert=r$ と
//! 書き直しても同じ集合。$s=\ln r$ を文字にする（$\lvert z\rvert=R$ なら $s=\ln R$ の数）。$z$ が対数・偏角・絶対値の外にも残る式は、そのまま

use super::{Read, Sheet};
use crate::exact::term::call;
use crate::functions::Func;
use crate::generic::Scan;
use crate::views::set_of_sets::{bare, matching, name_of, split};

const LOG: &str = "{Log}";
const ARG: &str = "{Arg}";

/// $\ln R$ の文（$R>0$ の数だけ）
fn log(text: &str, sheet: &Sheet) -> Option<String> {
    let page = crate::complex_rows::Page { lines: sheet.others.iter().filter(|l| !l.contains(['@', '⦃'])).cloned().collect(), params: sheet.params };
    let t = page.term(text, &[]).ok()?;
    (crate::exact::values::real_sign(&t)? > 0).then_some(())?;
    let l = crate::complex_rows::neat(&call(Func::Ln, vec![t]));
    Some(crate::complex_rows::text(&l))
}

/// 点の式の中の $\operatorname{Log}z$・$\operatorname{Arg}z$・$\lvert z\rvert$ を、$s$ と $\theta$ の式に
fn turned(point: &str, z: &str, s: &str) -> Option<String> {
    let mut out = point.to_string();
    let w = crate::views::written(z);
    for (head, to) in [(LOG, format!("({s}+i theta)")), (ARG, "( theta)".to_string())] {
        while let Some(k) = out.find(head) {
            let rest = &out[k + head.len()..];
            let gap = rest.len() - rest.trim_start().len();
            let rest = rest.trim_start();
            let used = if rest.starts_with('(') {
                let e = crate::views::set_of_sets::thin(rest)?;
                (name_of(&rest[1..e])? == z).then_some(e + 1)?
            } else {
                rest.starts_with(&w).then_some(w.len())?
            };
            out.replace_range(k..k + head.len() + gap + used, &to);
        }
    }
    // z が残れば、読まない
    (!Scan::new(&out)?.names().iter().any(|n| n == z)).then_some(out)
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains('⦃') || !line.contains(LOG) && !line.contains(ARG) {
        return Ok(None);
    }
    let mut out = line.to_string();
    let mut from = 0;
    let mut changed = false;
    while let Some(k) = out[from..].find('⦃').map(|k| k + from) {
        from = k + '⦃'.len_utf8();
        let Some(end) = matching(&out[k..]).map(|e| e + k) else { break };
        let Some(t) = set(&out[from..end], sheet) else { continue };
        out.replace_range(from..end, &t);
        from += t.len();
        changed = true;
    }
    Ok(changed.then_some(out))
}

fn set(inner: &str, sheet: &Sheet) -> Option<String> {
    let [point, cond] = split(inner, |c| c == '∣')[..] else { return None };
    if !point.contains(LOG) && !point.contains(ARG) || Scan::new(inner)?.names().iter().any(|n| n == "theta") || sheet.params.contains_key("theta") {
        return None;
    }
    // 動く文字は、条件の中の名前 1 つ
    let names = Scan::new(point)?.names();
    let z = names.iter().find(|n| matches!(n.as_str(), "z" | "w" | "zeta") && !sheet.params.contains_key(*n))?.clone();
    let w = crate::views::written(&z);
    // s = ln|z| の範囲（下・上と、開いているか）か、値
    let (mut value, mut lo, mut hi) = (None, None, None);
    for part in split(cond, |c| matches!(c, ',' | '∧')) {
        let t: String = bare(part).chars().filter(|c| !c.is_whitespace()).collect();
        if t == format!("{w}∈ℂ") || t == format!("{w}≠0") || t == format!("{w}∈ℂ∖⦃0⦄") || t == format!("{w}∈(ℂ∖⦃0⦄)") {
            continue;
        }
        let size = format!("abs({w})");
        if let [a, b] = split(&t, |c| c == '=')[..] {
            if !t.contains(['<', '>']) {
                let r = if a == size { b } else if b == size { a } else { return None };
                if value.is_some() { return None }
                value = Some(log(r, sheet)?);
                continue;
            }
        }
        // 円環・円板 a<|z|<b・0<|z|≤b
        let t = t.replace("<=", "≤").replace(">=", "≥");
        let parts = split(&t, |c| matches!(c, '<' | '≤' | '>' | '≥'));
        let signs: Vec<char> = t.chars().filter(|c| matches!(c, '<' | '≤' | '>' | '≥')).collect();
        let at = parts.iter().position(|p| *p == size)?;
        for (j, sign) in signs.iter().enumerate() {
            let (other, small) = if j + 1 == at { (parts[j], matches!(sign, '<' | '≤')) } else if j == at { (parts[j + 1], matches!(sign, '>' | '≥')) } else { return None };
            let open = matches!(sign, '<' | '>');
            if small && other == "0" {
                // |z| > 0（≥ 0 は、対数の無い 0 が入るので読まない）
                open.then_some(())?;
                continue;
            }
            let slot = if small { &mut lo } else { &mut hi };
            if slot.is_some() { return None }
            *slot = Some((log(other, sheet)?, open));
        }
    }
    let angle = "- pi < theta<= pi";
    if let Some(v) = value {
        if lo.is_some() || hi.is_some() {
            return None;
        }
        let zero = v.chars().all(|c| matches!(c, '(' | ')' | '0'));
        let p = turned(point, &z, &v)?;
        let p = if zero { p.replace(&format!("({v}+i theta)"), "(i theta)") } else { p };
        return Some(format!("{}∣{angle}", tidy(&p)));
    }
    let uses = point.contains(LOG);
    let p = tidy(&turned(point, &z, "s")?);
    if !uses {
        return Some(format!("{p}∣{angle}"));
    }
    if sheet.params.contains_key("s") {
        return None;
    }
    let range = match (lo, hi) {
        (None, None) => "s∈ℝ".to_string(),
        (Some((a, o)), None) => format!("s{}{a}", if o { ">" } else { ">=" }),
        (None, Some((b, o))) => format!("s{}{b}", if o { "<" } else { "<=" }),
        (Some((a, p)), Some((b, q))) => format!("{a}{}s{}{b}", if p { "<" } else { "<=" }, if q { "<" } else { "<=" }),
    };
    Some(format!("{p}∣({range})∧({angle})"))
}

/// 全体をくくる括弧だけなら外す
fn tidy(p: &str) -> String {
    bare(p.trim()).trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_outside_the_logarithm_stay() {
        assert_eq!(turned("{Log} z", "z", "s").as_deref(), Some("(s+i theta)"));
        assert_eq!(turned("{Arg}(z)+1", "z", "s").as_deref(), Some("( theta)+1"));
        assert_eq!(turned("z {Log} z", "z", "s"), None);
    }
}
