//! 上の行の言葉: 「$A$ は 3 次正方行列」・「$X,Y$ は独立」・「$A,B$ は排反」を、もう読める条件の行に。
//! 「$\varphi\colon G\to H$ は準同型」・「$T\colon V\to W$ は線型写像」の下の主張を、値の側の群・数の文に。

use super::{name, replaced, Kind, Page};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 「… は 言葉」の名前の並びと言葉
fn said(l: &str) -> Option<(Vec<String>, String)> {
    let (n, w) = l.split_once('は')?;
    let n = n.replace('と', ",").replace("確率変数", "").replace("事象", "");
    let names: Option<Vec<String>> = n.split([',', '、']).map(name).collect();
    let w = w.trim().trim_end_matches('。').trim_end_matches("である").trim_end_matches("とする").trim_end_matches("な確率変数").trim_end_matches("な事象").trim();
    Some((names?, w.to_string()))
}

/// 言葉の行を、もう読める条件の行に
pub(super) fn sheet(p: &mut Page) {
    let own = p.own;
    for k in 0..p.lines.len() {
        if Some(k) == own || !p.lines[k].contains('は') {
            continue;
        }
        let Some((names, word)) = said(&p.lines[k]) else { continue };
        let capital = names.iter().all(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()));
        if !capital || !names.iter().any(|n| crate::generic::uses(&p.row, n)) {
            continue;
        }
        let size = word.strip_suffix("正方行列").map(|s| s.trim().trim_end_matches("の").trim().trim_end_matches("次").trim().to_string());
        let t = if let Some(size) = size {
            match size.as_str() {
                "" => format!("{}∈M_(n)(ℝ)", names.join(",")),
                s if s.parse::<u32>().is_ok_and(|n| n > 0) => format!("{}∈M_{s}(ℝ)", names.join(",")),
                _ => continue,
            }
        } else if let [a, b] = names.as_slice() {
            // 事象か確率変数かは、行で P(…)・E[…] のどちらの中にあるかで
            let inside = |h: &[&str]| h.iter().any(|h| p.row.contains(h));
            let chance = inside(&["P("]) && !p.known("P");
            let mean = inside(&["E[", "V[", "E (", "V ("]) || p.row.contains("Cov") || p.row.contains("Var");
            match word.as_str() {
                "独立" | "互いに独立" if chance && !mean => format!("P({a}∩{b})=P({a})P({b})"),
                "独立" | "互いに独立" if mean => format!("{a}⊥{b}"),
                "排反" | "互いに排反" | "互いに素" if chance => format!("{a}∩{b}=∅"),
                _ => continue,
            }
        } else {
            continue;
        };
        p.lines[k] = t;
    }
    // 条件の行と同じ主張は、条件からそのまま出る
    let same = super::tight(&p.row);
    let independent = same.starts_with("P(") && same.matches("P(").count() == 3;
    if independent && p.above().iter().any(|l| super::tight(l) == same) {
        p.answer("成り立つ（真）。上の行の条件そのものです".into());
        return;
    }
    // 条件 [A,B]=O の下の AB=BA
    let letters: Vec<char> = same.chars().collect();
    if let [a, b, '=', c, d] = letters[..] {
        let zero = |l: &String| {
            let t = super::tight(l);
            [format!("[{a},{b}]"), format!("[{b},{a}]")].iter().any(|h| t == format!("{h}=0") || t == format!("{h}=O"))
        };
        if a == d && b == c && a != b && a.is_ascii_uppercase() && b.is_ascii_uppercase() && p.above().iter().any(zero) {
            p.answer(format!("成り立つ（真）。上の行の条件 [{a}, {b}] = {a}{b} − {b}{a} = O と同じことです"));
        }
    }
}

/// 写像の宣言 `{phi}:G→H は準同型` の、写像・始域・終域・言葉
fn declared(l: &str) -> Option<(String, String, String, String)> {
    let (left, word) = l.split_once('は')?;
    let (f, arrow) = left.split_once(':')?;
    let (g, h) = arrow.split_once('→')?;
    let word = word.trim().trim_end_matches('。').trim_end_matches("である").trim_end_matches("とする").trim().to_string();
    let place = |t: &str| {
        let t = t.trim();
        (!t.is_empty() && !t.contains('⦃')).then(|| t.to_string())
    };
    Some((name(f)?, place(g)?, place(h)?, word))
}

/// 準同型の下の主張
pub(super) fn homomorphisms(p: &mut Page) {
    let Some((f, _, h, word)) = p.others().find_map(|l| declared(l)).filter(|d| {
        ["準同型", "群準同型", "準同型写像", "群の準同型", "群準同型写像", "単射な準同型", "単射準同型", "同型", "同型写像", "群同型"].contains(&d.3.as_str())
    }) else { return };
    let Some(g) = name(&h) else { return };
    // 可換群・名前の決まった群への写像は、ほかの段に
    let group = |t: &str| t.len() == 1 && t.starts_with(|c: char| c.is_ascii_uppercase());
    if !group(&g) || p.lines.iter().any(|l| crate::generic::uses(l, &g) && l.contains('=')) || p.value(&f).is_some() {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    // φ(x)=φ(y) ⇒ x=y は、単射と書いてあるときだけ真
    let t = super::tight(&p.row);
    let w = crate::generic::body::written(&f);
    if let Some((a, b)) = t.split_once('⇒') {
        let one = |x: &str| x.len() == 1 && x.starts_with(|c: char| c.is_ascii_lowercase());
        let pair = a.split_once('=').and_then(|(l, r)| {
            let l = l.strip_prefix(w.as_str()).or_else(|| l.strip_prefix(f.as_str()))?.strip_prefix('(')?.strip_suffix(')')?;
            let r = r.strip_prefix(w.as_str()).or_else(|| r.strip_prefix(f.as_str()))?.strip_prefix('(')?.strip_suffix(')')?;
            (one(l) && one(r) && l != r).then(|| (l.to_string(), r.to_string()))
        });
        if let Some((l, r)) = pair.filter(|(l, r)| b == format!("{l}={r}") || b == format!("{r}={l}")) {
            let shown = crate::expand::screen_name(&f);
            p.answer(if word.contains("単射") || word.contains("同型") && !word.contains("準同型") {
                format!("成り立つ（真）。{shown} は単射です")
            } else {
                format!("成り立たない（偽）。反例: どの元も単位元に写す準同型では、{l} ≠ {r} でも {shown}({l}) = {shown}({r}) です。{shown} が単射なら成り立ちます")
            });
        }
        return;
    }
    if !s.outside(|t| *t == Tok::Rel(Rel::Eq)) || s.outside(|t| matches!(t, Tok::Sym(_) | Tok::Comma)) {
        return;
    }
    // φ の値の外に、始域の文字が裸で出てくる行は読まない
    let fresh = ["p", "q", "r", "s", "t", "u"];
    let mut letters: Vec<String> = Vec::new();
    let Some(now) = opened(&p.row, &f, &mut letters, &fresh) else { return };
    let outside: Vec<String> = Scan::new(&now).map(|s| s.names()).unwrap_or_default();
    if letters.len() > fresh.len() || outside.iter().any(|n| !fresh[..letters.len()].contains(&n.as_str()) && n != "e") {
        return;
    }
    let mut rows = [now];
    let mut src = vec![format!("{g} は群")];
    if !letters.is_empty() {
        src.push(format!("{}∈{g}", fresh[..letters.len()].join(",")));
    }
    let shown = crate::expand::screen_name(&f);
    if super::tight(&rows[0]).replace(['(', ')'], "") == "e=e" {
        p.answer(format!("成り立つ（真）。準同型 {shown} は、単位元を単位元に写します"));
        return;
    }
    // 群の文を判定する段に聞く
    let sheet = crate::textbook::Sheet::new(p.params, &src, &rows);
    let Some(a) = crate::textbook::any_group::read(&rows[0], &sheet, &mut Vec::new()).ok().flatten().and_then(|t| crate::derivatives::answered(&t)) else { return };
    let named = |t: &str| {
        let mut t = t.to_string();
        for (k, l) in letters.iter().enumerate() {
            t = t.replace(&format!("{} = ", fresh[k]), &format!("{shown}({l}) = "));
        }
        t
    };
    rows[0].clear();
    if a.kind.starts_with("成り立つ（真）") {
        p.answer(format!("成り立つ（真）。{shown} は準同型なので、{shown}(ab) = {shown}(a){shown}(b) でそろえると、両辺は {g} の同じ元です"));
    } else if let Some((_, e)) = a.kind.split_once("反例: ").or_else(|| a.kind.split_once("満たさない例: ")) {
        let e = e.split('）').next().unwrap_or(e).split('（').next().unwrap_or(e);
        p.answer(format!("成り立たない（偽）。反例: {shown} が {g} からそれ自身への恒等写像のとき、{}", named(e)));
    }
}

/// $\varphi(ab)$ を $\varphi(a)\varphi(b)$ に分けて、$\varphi(a)$ を文字に
fn opened(text: &str, f: &str, letters: &mut Vec<String>, fresh: &[&str]) -> Option<String> {
    let s = Scan::new(text)?;
    let mut spans = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        if matches!(s.tok(k), Some(Tok::Var(v)) if v == f) {
            let e = s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen))?;
            let inner = s.chars(s.end(k + 1), s.start(e));
            let w = Scan::new(&inner)?;
            // 中は、文字・べき・積・括弧・単位元だけ
            let plain = (0..w.len_tokens()).all(|j| matches!(w.tok(j), Some(Tok::Var(_) | Tok::Num(_) | Tok::Minus | Tok::Caret | Tok::Star | Tok::LParen | Tok::RParen | Tok::Const(crate::parser::Constant::E))));
            if !plain || w.uses(f).next().is_some() {
                return None;
            }
            let mut put = Vec::new();
            for j in 0..w.len_tokens() {
                if let Some(Tok::Var(v)) = w.tok(j) {
                    let at = letters.iter().position(|l| l == v).unwrap_or_else(|| {
                        letters.push(v.clone());
                        letters.len() - 1
                    });
                    put.push((j, j + 1, format!(" {} ", fresh.get(at)?)));
                }
            }
            spans.push((k, e + 1, format!("({})", replaced(&w, &put).trim())));
            k = e + 1;
        } else {
            k += 1;
        }
    }
    (!spans.is_empty()).then(|| replaced(&s, &spans))
}

/// 名前がベクトルか
pub(super) fn vector(p: &Page, v: &str) -> bool {
    p.kind(v) == Some(Kind::Vector)
}

/// 線型写像の宣言の、写像の名前
pub(super) fn linear(p: &Page) -> Option<String> {
    // 画面は、関数の等式の行では、自分の行を先に・条件の行を後に渡すので、並びは見ない
    p.others().find_map(|l| {
        let word = |w: &str| ["線型写像", "線形写像", "線型変換", "線形変換", "線型", "線形"].contains(&w);
        if let Some((f, _, _, w)) = declared(l) {
            return word(&w).then_some(f);
        }
        let (n, w) = said(l)?;
        (word(&w) && n.len() == 1).then(|| n[0].clone())
    })
}
