//! 印と演算の記号: 補集合の $A'$・否定／閉包／平均の上線・共役の $z^*$・単元の $\mathbb R^*$・数の $a\times b$・
//! 彩色数の $\chi(K_4)$・ルジャンドルの記号 $\left(\frac2p\right)$・分母に並べた $1/2a$。

use super::{constant, names, replaced, tight, Kind, Page};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

fn capital(v: &str) -> bool {
    v.len() == 1 && v.starts_with(|c: char| c.is_ascii_uppercase())
}

/// 位相の言葉のある行か
fn topological(l: &str) -> bool {
    ["位相空間", "距離空間", "集積点", "導集合", "閉包", "閉集合", "開集合", "@interior", "@cl(", "@cl ("].iter().any(|w| l.contains(w))
}

/// 決めていない集合の演算・確率の中の $A'$ は補集合
pub(super) fn complements(p: &mut Page) {
    if !p.row.contains('\'') {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    let sets = |t: &Tok| matches!(t, Tok::Sym('∪' | '∩' | '∖' | '∅' | '⊆' | '⊂' | '⊇' | '⊃'));
    let has = (0..s.len_tokens()).any(|k| s.tok(k).is_some_and(sets));
    // P(…) の括弧
    let chance: Vec<(usize, usize)> = (0..s.len_tokens()).filter(|&k| matches!(s.tok(k), Some(Tok::Var(v)) if v == "P") && s.tok(k + 1) == Some(&Tok::LParen)).filter_map(|k| Some((k + 1, s.close(k + 1)?))).collect();
    let chance = if p.known("P") { Vec::new() } else { chance };
    if !has && chance.is_empty() || p.lines.iter().any(|l| topological(l)) {
        return;
    }
    // どのプライムも、決めていない大文字か、集合の演算の括弧に付く
    let mut primes = Vec::new();
    for k in (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Prime)) {
        let inside = chance.iter().any(|(a, b)| (*a..*b).contains(&k));
        if !has && !inside {
            return;
        }
        let fits = match k.checked_sub(1).and_then(|j| s.tok(j)) {
            Some(Tok::Var(v)) => capital(v) && v != "P" && !p.known(v) && s.tok(k + 1) != Some(&Tok::LParen),
            Some(Tok::RParen) => {
                let open = (0..k).rev().find(|&o| s.tok(o) == Some(&Tok::LParen) && s.close(o) == Some(k - 1));
                open.is_some_and(|o| !matches!(o.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_))) && (o..k).all(|j| !matches!(s.tok(j), Some(Tok::Var(v)) if !capital(v) || p.known(v))) && (o..k).any(|j| s.tok(j).is_some_and(sets) || s.tok(j) == Some(&Tok::Prime)))
            }
            Some(Tok::Prime) => true,
            _ => false,
        };
        if !fits {
            return;
        }
        primes.push((k, k + 1, "ᶜ".to_string()));
    }
    let now = replaced(&s, &primes);
    p.put(now);
    p.note(if has && chance.is_empty() { "′ は補集合と読みました（導集合なら、X は位相空間 のような行を足してください）" } else { "′ は余事象（補集合）と読みました" });
}

/// 名前 `v` を、点とも区間とも読める `v=(0,1)` で決めた行の、2 つの端
fn interval(p: &Page, v: &str) -> Option<(String, String)> {
    let r = p.value(v)?;
    let s = Scan::new(r)?;
    let e = s.close(0).filter(|e| s.tok(0) == Some(&Tok::LParen) && s.tok(*e) == Some(&Tok::RParen) && e + 1 == s.len_tokens())?;
    let args = s.arguments(0, e);
    let [a, b] = args.as_slice() else { return None };
    let (x, y) = (constant(a)?, constant(b)?);
    (x < y).then(|| (a.clone(), b.clone()))
}

fn open_interval((a, b): &(String, String)) -> String {
    format!("⦃x∣{a}<x<{b}⦄")
}

/// 上線: ∧・∨ の上は否定、区間の名前の上は閉包、データの上は平均
pub(super) fn overlines(p: &mut Page) {
    if !p.row.contains("conj") && !p.row.contains("@cl") {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    let bars: Vec<(usize, usize)> = (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Func(Func::Conj)) && s.tok(k + 1) == Some(&Tok::LParen)).filter_map(|k| Some((k, s.close(k + 1)?))).collect();
    // 「X は位相空間」の下の、集合の文字の上線は閉包
    let sets = |t: &Tok| matches!(t, Tok::Sym('∪' | '∩' | '∖' | '∅' | '⊆' | '⊂' | '⊇' | '⊃'));
    if !bars.is_empty() && p.above().iter().any(|l| l.contains("位相空間") || l.contains("距離空間")) && s.names().iter().all(|n| capital(n)) && (0..s.len_tokens()).any(|k| s.tok(k).is_some_and(sets)) {
        let now = replaced(&s, &bars.iter().map(|(a, _)| (*a, a + 1, "{cl}".to_string())).collect::<Vec<_>>());
        p.put(now);
        return;
    }
    let logic = |t: &Tok| matches!(t, Tok::Sym('∧' | '∨'));
    // \overline{p\land q}: 中に ∧・∨ があり、文字はどれも決めていない小文字
    if bars.iter().any(|(a, b)| (*a..*b).any(|k| s.tok(k).is_some_and(logic))) {
        let free = s.names().iter().all(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_alphabetic()) && p.kind(n).is_none());
        let only = (0..s.len_tokens()).all(|k| matches!(s.tok(k), Some(Tok::Var(_) | Tok::LParen | Tok::RParen | Tok::Func(Func::Conj) | Tok::Rel(Rel::Eq) | Tok::Sym('∧' | '∨' | '⇔' | '⇒' | '¬' | '⊕')) | None));
        if free && only {
            let now = replaced(&s, &bars.iter().map(|(a, _)| (*a, a + 1, "¬".to_string())).collect::<Vec<_>>());
            p.put(now);
            p.note("上線は否定 ¬ と読みました");
        }
        return;
    }
    // 両辺のどちらかが区間 (0,1) の、閉包の等式
    let cl = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "cl"));
    let equal = s.find_outside(|t| *t == Tok::Rel(Rel::Eq)).or_else(|| s.find_outside(|t| *t == Tok::Sym('≠')));
    let side = |t: &str| -> Option<(String, String)> {
        let r = Scan::new(t)?;
        let e = r.close(0).filter(|e| r.tok(0) == Some(&Tok::LParen) && r.tok(*e) == Some(&Tok::RParen) && e + 1 == r.len_tokens())?;
        let args = r.arguments(0, e);
        let [a, b] = args.as_slice() else { return None };
        (constant(a)? < constant(b)?).then(|| (a.clone(), b.clone()))
    };
    // \overline A（A=(0,1) の行がある）。点の共役ではない
    let named: Vec<(usize, usize, (String, String))> = bars.iter().filter_map(|(a, b)| match s.tok(a + 2) {
        Some(Tok::Var(v)) if *b == a + 3 && capital(v) => Some((*a, b + 1, interval(p, v)?)),
        _ => None,
    }).collect();
    if equal.is_some() && (cl && bars.is_empty() || !named.is_empty() && named.len() == bars.len()) {
        let mut spans: Vec<(usize, usize, String)> = named.iter().map(|(a, b, i)| (*a, *b, format!("@cl({})", open_interval(i)))).collect();
        if let Some(e) = equal {
            if let Some(i) = side(&s.from(e + 1)) {
                spans.push((e + 1, s.len_tokens(), open_interval(&i)));
            }
            if let Some(i) = side(&s.until(e)) {
                spans.insert(0, (0, e, open_interval(&i)));
            }
        }
        if !spans.is_empty() {
            let used: Vec<String> = named.iter().filter_map(|(a, ..)| match s.tok(a + 2) { Some(Tok::Var(v)) => Some(v.clone()), _ => None }).collect();
            let now = replaced(&s, &spans);
            p.put(now);
            p.note("上線は閉包、(a, b) は開区間と読みました");
            p.used.extend(used);
        }
        return;
    }
    // \overline x（x=(1,2,6) の行がある）は平均
    let means: Option<Vec<(usize, usize, String, String)>> = bars.iter().map(|(a, b)| {
        let Some(Tok::Var(v)) = s.tok(a + 2).filter(|_| *b == a + 3) else { return None };
        if capital(v) {
            return None;
        }
        let r = Scan::new(p.value(v)?)?;
        let e = r.close(0).filter(|e| r.tok(0) == Some(&Tok::LParen) && e + 1 == r.len_tokens())?;
        let args = r.arguments(0, e);
        (args.len() > 1 && args.iter().all(|a| constant(a).is_some())).then(|| (*a, b + 1, format!("(({})/{})", args.iter().map(|a| format!("({a})")).collect::<Vec<_>>().join("+"), args.len()), v.clone()))
    }).collect();
    if let Some(means) = means.filter(|m| !m.is_empty()) {
        let now = replaced(&s, &means.iter().map(|(a, b, t, _)| (*a, *b, t.clone())).collect::<Vec<_>>());
        p.put(now);
        for (.., v) in means {
            let x = crate::expand::screen_name(&v);
            p.note(format!("{x}̅ は、データ {x} の成分の平均と読みました"));
            p.used.push(v);
        }
    }
}

/// `^(∗)` の始まりの字句か
fn starred(s: &Scan, k: usize) -> bool {
    s.tok(k) == Some(&Tok::Caret) && s.tok(k + 1) == Some(&Tok::LParen) && matches!(s.tok(k + 2), Some(Tok::Var(v)) if v == "∗") && s.tok(k + 3) == Some(&Tok::RParen)
}

/// 複素数の文字の $z^*$・$(zw)^*$ は共役
pub(super) fn conjugates(p: &mut Page) {
    if !p.row.contains('∗') {
        return;
    }
    let mut found = false;
    while let Some(now) = Scan::new(&p.row).and_then(|s| {
        // 大文字（行列・作用素）のある行は、随伴
        if s.names().iter().any(|n| capital(n)) {
            return None;
        }
        let complex = |v: &str| match p.kind(v) {
            Some(k) => k == Kind::Complex,
            None => matches!(v, "z" | "w") && p.value(v).is_none() && !p.row.contains("ℂ^"),
        };
        let k = (1..s.len_tokens()).find(|&k| starred(&s, k))?;
        let a = match s.tok(k - 1)? {
            Tok::Var(v) => complex(v).then_some(k - 1)?,
            Tok::RParen => {
                let o = (0..k).rev().find(|&o| s.tok(o) == Some(&Tok::LParen) && s.close(o) == Some(k - 1))?;
                if matches!(o.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Var(v)) if p.kind(v).is_none()) && o > 0 || matches!(o.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Func(_) | Tok::Op(_))) {
                    return None;
                }
                let inner: Vec<&String> = (o..k).filter_map(|j| if let Some(Tok::Var(v)) = s.tok(j) { Some(v) } else { None }).filter(|v| *v != "∗").collect();
                let numbers = inner.iter().all(|v| names::number(p, v) || complex(v));
                (numbers && inner.iter().any(|v| complex(v))).then_some(o)?
            }
            _ => return None,
        };
        let inner = s.chars(s.start(a), s.end(k - 1));
        let inner = if s.tok(a) == Some(&Tok::LParen) { inner } else { format!("({inner})") };
        Some(replaced(&s, &[(a, k + 4, format!(" conj{inner}"))]))
    }) {
        found = true;
        p.put(now);
    }
    if found {
        p.note("z* は共役 z̅ と読みました");
    }
}

/// $\mathbb R^*$・$(\mathbb Z/8\mathbb Z)^*$ は、掛け算で逆元のある元の全体
pub(super) fn units(p: &mut Page) {
    // 基本群 π₁(ℂ^*) は homotopy.rs
    if !p.row.contains('∗') || p.row.contains(['≅', '≃']) {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    let spans: Vec<(usize, usize, String)> = (1..s.len_tokens()).filter(|&k| starred(&s, k)).filter(|&k| match s.tok(k - 1) {
        Some(Tok::Sym('ℝ' | 'ℚ' | 'ℂ')) => true,
        Some(Tok::RParen) => (0..k).rev().find(|&o| s.tok(o) == Some(&Tok::LParen) && s.close(o) == Some(k - 1)).is_some_and(|o| {
            let t = tight(&s.chars(s.start(o), s.end(k - 1)));
            t.starts_with("(ℤ/") && t.ends_with("ℤ)")
        }),
        _ => false,
    }).map(|k| (k, k + 4, "^(×)".to_string())).collect();
    if !spans.is_empty() {
        let now = replaced(&s, &spans);
        p.put(now);
        p.note("* は、掛け算で逆元をもつ元の全体（ℝ* = ℝ ∖ {0}）と読みました");
    }
}

/// 両側が数の文字の $a\times b$ は積
pub(super) fn products(p: &mut Page) {
    if !p.row.contains('×') {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    // 数と点の 3×(1,2) は、数の倍
    let tuple = |k: usize| s.tok(k) == Some(&Tok::LParen) && s.close(k).is_some_and(|e| s.arguments(k, e).len() > 1);
    let scaled: Vec<(usize, usize, String)> = (1..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Cross) && matches!(s.tok(k - 1), Some(Tok::Num(_))) && (k == 1 || !matches!(s.tok(k - 2), Some(Tok::Caret | Tok::Sub | Tok::Cross | Tok::Slash))) && tuple(k + 1)).map(|k| (k, k + 1, "*".into())).collect();
    if !scaled.is_empty() && !p.row.contains(['∈', '⊂', '⊆', '∪', '∩', '⦃']) {
        let now = replaced(&s, &scaled);
        p.put(now);
        return;
    }
    // 行の文字が、どれも数と決まっているとき
    let letters = s.names();
    if letters.len() < 2 || !letters.iter().all(|v| names::number(p, v)) || (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Sym(c)) if !matches!(c, '⇒' | '⇔' | '∧' | '∨' | '≠'))) || (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Comma | Tok::LMat))) {
        return;
    }
    let spans: Vec<(usize, usize, String)> = (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Cross)).map(|k| (k, k + 1, "*".into())).collect();
    if !spans.is_empty() {
        let now = replaced(&s, &spans);
        p.put(now);
    }
}

/// 完全グラフ $K_4$・$K_{3,3}$・閉路 $C_5$ の $\chi$ は彩色数（図形としての行があれば、オイラー標数）
pub(super) fn graphs(p: &mut Page) {
    if !p.row.contains("{chi}") || p.lines.iter().any(|l| ["K_", "C_"].iter().any(|h| l.trim_start().starts_with(h)) || tight(l).starts_with("{chi}(x)=")) || p.known("chi") || p.known("{chi}") {
        return;
    }
    let mut t = p.row.clone();
    let mut told = Vec::new();
    let mut from = 0;
    while let Some(k) = t[from..].find("{chi}").map(|k| k + from) {
        let rest = t[k + 5..].trim_start();
        let lead = t[k + 5..].len() - rest.len();
        let Some(e) = crate::views::set_of_sets::matching(rest).filter(|_| rest.starts_with('(')) else { return };
        let inner = tight(&rest[1..e]);
        let index = inner.get(2..).unwrap_or("").trim_matches(['(', ')']).to_string();
        let parts: Option<Vec<u64>> = index.split(',').map(|n| n.parse().ok().filter(|n| *n > 0)).collect();
        let colors = match (inner.get(..2), parts.as_deref()) {
            (Some("K_"), Some([n])) => *n,
            (Some("K_"), Some([_, _])) => 2,
            (Some("C_"), Some([n])) if *n >= 3 => 2 + n % 2,
            _ => return,
        };
        let shown = format!("{}{}", &inner[..1], index.chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32(0x2080 + d)).unwrap_or(c)).collect::<String>());
        let value = format!("({colors})");
        t.replace_range(k..k + 5 + lead + e + 1, &value);
        from = k + value.len();
        let what = if inner.starts_with('C') { "閉路" } else { "完全グラフ" };
        told.push(format!("χ({shown}) = {colors} は、{what} {shown} の彩色数と読みました（オイラー標数は、頂点の数 − 辺の数 + 面の数 で書いてください）"));
    }
    if !told.is_empty() {
        p.put(t);
        told.into_iter().for_each(|n| p.note(n));
    }
}

/// 上の行で素数 $p=7$ と決めた $\left(\frac2p\right)=1$ は、ルジャンドルの記号（右辺が ±1 のとき）
pub(super) fn fractions(p: &mut Page) {
    let t = tight(&p.row);
    let Some((l, r)) = t.split_once('=') else { return };
    if !matches!(r, "1" | "-1" | "(-1)") || !l.starts_with("((") || !l.ends_with("))") {
        return;
    }
    let Some(s) = Scan::new(l) else { return };
    // (((a)/(p))) の p
    let n = s.len_tokens();
    if n != 11 || !l.starts_with("(((") || !l.ends_with(")))") {
        return;
    }
    let Some(Tok::Var(v)) = s.tok(n - 4) else { return };
    if s.tok(n - 5) != Some(&Tok::LParen) || s.tok(n - 6) != Some(&Tok::Slash) {
        return;
    }
    let Some(q) = p.params.get(v).filter(|x| x.im == 0.0 && x.re.fract() == 0.0 && (3.0..1e9).contains(&x.re)).map(|x| x.re as u64) else { return };
    let prime = q % 2 == 1 && (3..).step_by(2).take_while(|d| d * d <= q).all(|d| q % d != 0);
    let top = s.chars(s.end(1), s.start(n - 6));
    if !prime || !s.names().iter().all(|n| n == v) || constant(&top).is_none_or(|a| a.fract() != 0.0) {
        return;
    }
    let now = format!("{}{q})))={r}", s.chars(0, s.start(n - 4)));
    let v = v.clone();
    p.put(now);
    p.used.push(v);
}

/// $1/2a=\frac1{2a}$: 左の決まりどおりの $\frac12a$ では等しくなく、並べた全部を分母と読むと等しい行
pub(super) fn slashes(p: &mut Page) {
    if !p.row.contains('/') || p.row.contains(['⇒', '⇔', '∧', '∨', '∀', '∈', '⦃', '@']) {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    let piece = |j: usize| matches!(s.tok(j), Some(Tok::Num(_) | Tok::Var(_) | Tok::Const(_)));
    let mut spans = Vec::new();
    for k in (1..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Slash)) {
        // 分数 ((a)/(b)) の線は、両側が括弧
        let last = (k + 1..s.len_tokens()).take_while(|j| piece(*j)).last().filter(|j| *j > k + 1);
        if let (true, Some(j)) = (piece(k - 1) || s.tok(k - 1) == Some(&Tok::RParen), last) {
            spans.push((k + 1, j + 1, format!("({})", s.chars(s.start(k + 1), s.end(j)))));
        }
    }
    if spans.is_empty() {
        return;
    }
    let now = replaced(&s, &spans);
    // 両辺の値が、文字を変えてもいつも等しいか
    let same = |t: &str| -> Option<bool> {
        let (l, r) = t.split_once('=').filter(|(_, r)| !r.contains('='))?;
        let free: Vec<String> = s.names().into_iter().filter(|n| !p.params.contains_key(n)).collect();
        let mut all = true;
        for step in 0..4 {
            let mut at = p.params.clone();
            for (j, n) in free.iter().enumerate() {
                at.insert(n.clone(), num_complex::Complex64::new(1.37 + 0.71 * step as f64 + 0.53 * j as f64, 0.0));
            }
            let (a, b) = (super::evaluated(l, &at)?, super::evaluated(r, &at)?);
            all &= (a - b).abs() < 1e-9 * (1.0 + a.abs());
        }
        Some(all)
    };
    if same(&p.row) == Some(false) && same(&now) == Some(true) {
        p.put(now);
        p.note("/ の後ろに並べた文字は、全部が分母と読みました（1/2a は 1/(2a)）。分数で書けば、読み方が 1 つに決まります");
    }
}

/// $e_1\cdot e_2=0$ だけの行は、標準の単位ベクトルの内積（ほかに $e_i$ の積の行があれば、その積の決まり）
pub(super) fn basis(p: &mut Page) {
    let t = tight(&p.row);
    let plain = t.replace("{vec_e}", "e");
    let Some((l, "0")) = plain.split_once('=') else { return };
    let Some((a, b)) = l.split_once('*') else { return };
    let index = |x: &str| x.strip_prefix("e_").and_then(|n| n.trim_matches(['(', ')']).parse::<usize>().ok()).filter(|n| (1..=9).contains(n));
    let (Some(i), Some(j)) = (index(a), index(b)) else { return };
    if p.others().any(|l| l.contains("e_")) {
        return;
    }
    let size = i.max(j).max(2);
    let unit = |k: usize| format!("({})", (1..=size).map(|n| if n == k { "1" } else { "0" }).collect::<Vec<_>>().join(","));
    p.put(format!("@dot({},{})=0", unit(i), unit(j)));
    p.note(format!("e_{i}・e_{j} は標準の単位ベクトル、· は内積と読みました（代数の積の決まりなら、· を書かずに e_{i} e_{j} = 0 と書いてください）"));
}
