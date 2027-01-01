//! 上の行で決めた名前: $e=\frac12$・$i=3$・$\Gamma=2$（定数・関数と同じ字の数）、$a'=3$・$a^*=3$（印の付いた数）、
//! $A'=\{5,6\}$・$\overline A=U\setminus A$（印の付いた集合）、$f^2=f\circ f$（合成の累乗）、$k=4$ の下の $a_k$（番号）。

use super::{constant, face, replaced, tight, Kind, Page};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};

/// 数の文を、かけ算・累乗の中でも 1 つのまとまりに
fn whole(text: &str) -> String {
    format!("({})", text.trim())
}

fn slider(v: num_complex::Complex64) -> String {
    format!("({})", v.re)
}

/// 字句 `k` を、番号・束縛の文字として動かす行か（$\sum_{i=1}^n$・$\{(i,0)\mid i\in\dots\}$・$a_i=\dots$）
fn moved(s: &Scan, t: &Tok, defines: bool) -> bool {
    let head = (defines && (s.tok(1) == Some(&Tok::Sub) || s.tok(1) == Some(&Tok::LParen))).then(|| s.close(if s.tok(1) == Some(&Tok::Sub) { 2 } else { 1 })).flatten().filter(|c| s.tok(c + 1) == Some(&Tok::Rel(Rel::Eq)));
    (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(t)).any(|k| {
        let binder = k > 1 && s.tok(k - 1) == Some(&Tok::LParen) && matches!(s.tok(k - 2), Some(Tok::Op(_)));
        binder || s.tok(k + 1) == Some(&Tok::Sym('∈')) || head.is_some_and(|c| k < c)
    })
}

/// $e=2$・$i=3$・$\pi=3$・$\Gamma=2$ と数を決めた下の行では、その数
pub(super) fn constants(p: &mut Page) {
    let letters = [(Tok::Const(Constant::E), "e"), (Tok::Const(Constant::I), "i"), (Tok::Const(Constant::Pi), "pi"), (Tok::Func(Func::Gamma), "Gamma")];
    for (tok, key) in letters {
        // 一覧に出てこない字は見ない
        let Some(own) = Scan::new(&p.row) else { return };
        let here = |s: &Scan| (0..s.len_tokens()).any(|k| s.tok(k) == Some(&tok));
        if own.tok(0) == Some(&tok) && own.tok(1) == Some(&Tok::Rel(Rel::Eq)) && settled(&own.from(2), p).is_some() && !p.above().iter().any(|l| defined(l, &tok, p)) {
            if let Tok::Const(c) = &tok {
                let usual = match key { "e" => 1f64.exp(), "pi" => std::f64::consts::PI, _ => f64::NAN };
                let differs = settled(&own.from(2), p).is_some_and(|v| (v - usual).abs() > 1e-9 || usual.is_nan());
                if let Some(f) = face(*c).filter(|_| differs) {
                    p.note(format!("この行の {0} は決まった定数と読みました。下の行では、{0} をこの行の値と読みます", f.1));
                }
            }
            continue;
        }
        let value = p.others().find(|l| defined(l, &tok, p)).and_then(|l| l.split_once('=')).map(|(_, r)| whole(r)).or_else(|| p.params.get(key).filter(|v| v.im == 0.0).map(|v| slider(*v)));
        let Some(value) = value else { continue };
        let Some(v) = settled(&value, p) else { continue };
        // 定義の式のとおりの e=\exp(1)・i=\sqrt{-1}・π=4\arctan 1 は、決まった定数のまま
        let same = match key {
            "e" => (v - std::f64::consts::E).abs() < 1e-9,
            "pi" => (v - std::f64::consts::PI).abs() < 1e-9,
            _ => false,
        };
        // 群・ベクトルの行の e は、単位元・基底
        let other = key == "e" && p.lines.iter().any(|l| l.contains("単位元") || l.contains("は群") || l.contains("可換群"));
        if same || other {
            continue;
        }
        let change = |l: &str, defines: bool| -> Option<(String, bool)> {
            let s = Scan::new(l).filter(|s| here(s) && !defined(l, &tok, p))?;
            if key != "Gamma" && moved(&s, &tok, defines) {
                return None;
            }
            let mut left = false;
            let mut spans = Vec::new();
            for k in (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&tok)) {
                // e^x・e^{iθ} は指数関数
                if key == "e" && s.tok(k + 1) == Some(&Tok::Caret) {
                    let end = if s.tok(k + 2) == Some(&Tok::LParen) { s.close(k + 2)? } else { k + 2 };
                    if (k + 2..=end).any(|j| matches!(s.tok(j), Some(Tok::Var(_) | Tok::Const(_)))) {
                        left = true;
                        continue;
                    }
                }
                spans.push((k, k + 1, value.clone()));
            }
            (!spans.is_empty()).then(|| (replaced(&s, &spans), left))
        };
        let (own, mine) = (p.own, p.row.clone());
        // a_i=6 は、a_i=2i の行が別にあれば、i 番の値についての主張
        let family = mine.split_once("_(").is_some_and(|(a, _)| !a.contains(['=', '(']) && p.others().any(|l| l.starts_with(&format!("{a}_("))));
        let lines: Vec<String> = p.lines.iter().enumerate().map(|(k, l)| if Some(k) == own { l.clone() } else { change(l, true).map_or_else(|| l.clone(), |t| t.0) }).collect();
        // 2 つ目の e=0.8 は、上の行の式で決まる e についての主張
        let now = match mine.split_once('=') {
            Some((_, r)) if defined(&mine, &tok, p) => Some((format!("{value}={r}"), false)),
            _ => change(&mine, !family),
        };
        p.lines = lines;
        if let Some((t, left)) = now {
            p.put(folded(&t).unwrap_or(t));
            let (shown, usual) = match &tok {
                Tok::Const(c) => face(*c).map_or((key, ""), |f| (f.1, f.2)),
                _ => ("Γ", "ガンマ関数は、Γ = … の行を消すと使えます"),
            };
            let short = (v * 1e6).round() / 1e6;
            let plain = format!("上の行で決めた数 {shown} = {}{short}", if (v - short).abs() > 1e-12 { "約 " } else { "" });
            p.note(format!("{shown} は、{plain} と読みました（{usual}{}）", if key == "Gamma" { "" } else { " と書いてください" }));
            if left {
                p.note("右上に文字のある eˣ は、自然対数の底の累乗と読みました");
            }
            if p.params.contains_key(key) {
                p.used.push(key.into());
            }
            p.used.extend(Scan::new(&value).map(|s| s.names()).unwrap_or_default());
        }
    }
}

/// 数の式の値: 文字が無いか、どの文字もスライダー（$e=\sqrt{1-\frac{b^2}{a^2}}$）
fn settled(t: &str, p: &Page) -> Option<f64> {
    constant(t).or_else(|| {
        let s = Scan::new(t)?;
        let names = s.names();
        let simple = (0..s.len_tokens()).all(|k| matches!(s.tok(k), Some(Tok::Num(_) | Tok::Var(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen | Tok::Func(Func::Sqrt))));
        (simple && !names.is_empty() && names.iter().all(|n| p.params.contains_key(n) && crate::equation::coord_index(n).is_none())).then(|| super::evaluated(t, p.params)).flatten()
    })
}

/// 行 `e=2`（右辺は数）か
fn defined(l: &str, tok: &Tok, p: &Page) -> bool {
    // 長い一覧のどの行でも呼ばれるので、先に頭の字を見る
    let key = match tok {
        Tok::Const(Constant::E) => "e",
        Tok::Const(Constant::I) => "i",
        Tok::Const(Constant::Pi) => "pi",
        _ => "{Gamma}",
    };
    let head = l.trim_start();
    let head = head.strip_prefix(key).or_else(|| head.strip_prefix(['π', 'Γ']));
    if !head.is_some_and(|r| r.trim_start().starts_with('=')) {
        return false;
    }
    // 数を並べた (1 2) は置換
    Scan::new(l).is_some_and(|s| (s.tok(0) == Some(tok) || *tok == Tok::Func(Func::Gamma) && s.tok(0) == Some(&Tok::Var("Gamma".into()))) && s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && !(2..s.len_tokens()).any(|k| matches!((s.tok(k), s.tok(k + 1)), (Some(Tok::Num(_)), Some(Tok::Num(_))))) && settled(&s.from(2), p).is_some())
}

/// 印の付いた名前（$a'$・$a^*$・$\overline A$）の、行の中の場所: 名前・印・始まり・終わりの次
fn marked(s: &Scan, k: usize) -> Option<(String, char, usize, usize)> {
    match s.tok(k)? {
        Tok::Var(v) if s.tok(k + 1) == Some(&Tok::Prime) && s.tok(k + 2) != Some(&Tok::Prime) => Some((v.clone(), '′', k, k + 2)),
        Tok::Var(v) if s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && matches!(s.tok(k + 3), Some(Tok::Var(x)) if x == "∗") && s.tok(k + 4) == Some(&Tok::RParen) => Some((v.clone(), '*', k, k + 5)),
        Tok::Func(Func::Conj) if s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::RParen) => match s.tok(k + 2)? {
            Tok::Var(v) => Some((v.clone(), '‾', k, k + 4)),
            _ => None,
        },
        _ => None,
    }
}

/// 行が、印の付いた名前を決める形 `a'=…` なら、名前・印・右辺
fn head(l: &str) -> Option<(String, char, String)> {
    let s = Scan::new(l)?;
    let (v, m, _, end) = marked(&s, 0)?;
    (s.tok(end) == Some(&Tok::Rel(Rel::Eq)) && !s.from(end + 1).contains('=')).then(|| (v, m, s.from(end + 1).trim().to_string()))
}

fn swap(l: &str, v: &str, m: char, new: &str) -> Option<String> {
    let s = Scan::new(l)?;
    let mut spans = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        match marked(&s, k) {
            // f'(x) の呼び出しは、値の積ではない
            Some((n, c, a, b)) if n == v && c == m => {
                spans.push((a, b, new.to_string()));
                k = b;
            }
            _ => k += 1,
        }
    }
    (!spans.is_empty()).then(|| replaced(&s, &spans))
}

/// 印の付いた数・点 $a'=3$・$a^*=3$・$P'=(1,2)$。印の無い名前も数か点なので、微分・共役ではない
pub(super) fn values(p: &mut Page) {
    if !p.row.contains(['\'', '∗']) {
        return;
    }
    let heads: Vec<(String, char, String)> = p.lines.iter().filter_map(|l| head(l)).collect();
    let own = head(&p.row);
    for (v, m, right) in heads.iter().cloned().chain(own.clone().filter(|o| !heads.contains(o))) {
        if m == '‾' {
            continue;
        }
        let point = Scan::new(&right).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).iter().all(|a| constant(a).is_some()) && s.arguments(0, s.len_tokens() - 1).len() > 1);
        if constant(&right).is_none() && !point {
            continue;
        }
        let base = p.value(&v).map(String::from);
        let number = p.params.contains_key(&v) || base.as_deref().is_some_and(|b| constant(b).is_some() || plain(p, b));
        let fits = match m {
            '′' if point => base.as_deref().is_some_and(|b| b.starts_with('(')),
            '′' => number,
            // z^* は、z が決まっていれば共役
            _ => base.is_none() && !p.params.contains_key(&v) && p.kind(&v).is_none(),
        };
        if !fits {
            continue;
        }
        let shown = format!("{}{}", crate::expand::screen_name(&v), if m == '′' { "′" } else { "*" });
        if own.as_ref() == Some(&(v.clone(), m, right.clone())) && !p.above().iter().any(|l| head(l).is_some_and(|h| h.0 == v && h.1 == m)) {
            p.answer(format!("{shown} の定義（{} とは別の名前です。下の行の {shown} は、この値です）", crate::expand::screen_name(&v)));
            return;
        }
        let new = if point { right.trim().to_string() } else { whole(&right) };
        let own = p.own;
        for k in 0..p.lines.len() {
            if Some(k) != own && !head(&p.lines[k]).is_some_and(|h| h.0 == v && h.1 == m) {
                if let Some(t) = swap(&p.lines[k], &v, m, &new) {
                    p.lines[k] = t;
                }
            }
        }
        if let Some(t) = swap(&p.row, &v, m, &new) {
            p.put(t);
            p.note(format!("{shown} は、上の行で決めた別の名前と読みました（{}ではありません）", if m == '′' { "微分" } else { "共役・随伴" }));
            p.used.push(v.clone());
        }
    }
}

/// 数の行の右辺 `a+1`（文字はどれもスライダーか、数を決めた名前）か
fn plain(p: &Page, right: &str) -> bool {
    Scan::new(right).is_some_and(|s| {
        let simple = (0..s.len_tokens()).all(|k| matches!(s.tok(k), Some(Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen)));
        simple && s.names().iter().all(|n| p.params.contains_key(n) || p.value(n).is_some_and(|r| constant(r).is_some()))
    })
}

/// 印の付いた集合 $A'=\{5,6\}$・$A'=X\setminus A$・$\overline A=U\setminus A$。別の名前 `{Aʹ}` にそろえる
pub(super) fn sets(p: &mut Page) {
    if !p.row.contains('\'') && !p.row.contains("conj") {
        return;
    }
    let listed = |t: &str| {
        let t = t.trim();
        let t = t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t);
        t.starts_with('⦃') && !t.contains('∣') && !t.contains('…') && t != "⦃0⦄" && t != "⦃⦄"
    };
    let mut done: Vec<(String, char)> = Vec::new();
    let heads: Vec<(String, char, String)> = p.lines.iter().cloned().chain([p.row.clone()]).filter_map(|l| head(&l)).collect();
    for (v, m, right) in heads {
        if m == '*' || done.contains(&(v.clone(), m)) || v.len() != 1 || !v.starts_with(|c: char| c.is_ascii_uppercase()) {
            continue;
        }
        let base = p.value(&v).map(String::from);
        // 右辺が A を除いた残りなら、いつも定義。並べた集合は、A が決まっていないか、並べた有限集合（導集合は空）のとき
        let rest = right.contains('∖') && right.trim_end_matches(')').trim_end().ends_with(v.as_str());
        let apart = m == '′' && listed(&right) && base.as_deref().is_none_or(listed);
        // 転置と違う行列 A'=⟦0,1;1,0⟧ を、上の行で決めてある
        let matrix = m == '′' && p.above().iter().filter_map(|l| head(l)).any(|h| h.0 == v && h.1 == m && h.2 == right) && base.as_deref().is_some_and(|b| apart_from_transpose(b, &right));
        if !(rest || apart || matrix) {
            // 転置と違う行列を書いた行そのもの: 転置についての等式と読み、下の行では別の行列
            let own = m == '′' && head(&p.row).is_some_and(|h| h.0 == v && h.1 == m && h.2 == right) && base.as_deref().is_some_and(|b| apart_from_transpose(b, &right));
            if own && !p.above().iter().filter_map(|l| head(l)).any(|h| h.0 == v && h.1 == m) {
                p.note(format!("この行の {v}′ は {v} の転置と読みました。下の行では、{v}′ をこの行の行列と読みます"));
            }
            continue;
        }
        done.push((v.clone(), m));
        let new = if m == '′' { format!("{{{v}ʹ}}") } else { format!("{{{v}ᶜ}}") };
        for k in 0..p.lines.len() {
            if let Some(t) = swap(&p.lines[k], &v, m, &new) {
                p.lines[k] = t;
            }
        }
        if let Some(t) = swap(&p.row, &v, m, &new) {
            let defines = head(&p.row).is_some_and(|h| h.0 == v && h.1 == m);
            let first = defines && !p.above().iter().any(|l| l.trim_start().starts_with(&new));
            // 2 つ目の A'=⦃2,3⦄ と、個数 |A'| は、決めた右辺で
            let right = format!("({})", right.trim());
            let t = if defines && !first { t.replacen(&new, &right, 1) } else { t };
            p.put(t.replace(&format!("abs({new})"), &format!("abs{right}")));
            if !first {
                let (shown, not) = if m == '′' { (format!("{v}′"), "導集合・転置") } else { (format!("{v}̅"), "閉包・共役") };
                p.note(format!("{shown} は、上の行で決めた{}と読みました（{not}ではありません）", if matrix { "別の行列" } else { "集合" }));
            }
        }
    }
}

/// 成分を書いた 2 つの行列が、互いに転置でないか
fn apart_from_transpose(a: &str, b: &str) -> bool {
    let grid = |t: &str| -> Option<Vec<Vec<String>>> {
        let t = tight(t);
        let inner = t.strip_prefix('⟦')?.strip_suffix('⟧')?;
        (!inner.contains(['⟦', '('])).then(|| inner.split(';').map(|r| r.split(',').map(String::from).collect()).collect())
    };
    let (Some(a), Some(b)) = (grid(a), grid(b)) else { return false };
    let turned: Vec<Vec<String>> = (0..a[0].len()).map(|j| a.iter().filter_map(|r| r.get(j).cloned()).collect()).collect();
    turned != b
}

/// 上の行 $f^2=f\circ f$・$f^2(x)=f(f(x))$・$f^{n+1}=f\circ f^n$ の下の $f^3(0)$ は、合成
pub(super) fn iterates(p: &mut Page) {
    if !p.row.contains("^(") {
        return;
    }
    let mut found: Vec<(String, String)> = Vec::new();
    for l in p.others() {
        let t = tight(l);
        let Some((h, r)) = t.split_once('=') else { continue };
        let Some(s) = Scan::new(h) else { continue };
        let Some(Tok::Var(f)) = s.tok(0) else { continue };
        if s.tok(1) != Some(&Tok::Caret) {
            continue;
        }
        let g = crate::generic::body::written(f);
        let forms = [format!("{g}∘{g}"), format!("{g}({g}(x))"), format!("({g}∘{g})(x)")];
        let step = [format!("{g}∘{g}^(n)"), format!("{g}^(n)∘{g}"), format!("{g}({g}^(n)(x))"), format!("{g}^(n)({g}(x))")];
        let two = h == format!("{g}^(2)") || h == format!("{g}^(2)(x)");
        let next = h == format!("{g}^(n+1)") || h == format!("{g}^(n+1)(x)");
        let back = (h == format!("{g}^(n)") || h == format!("{g}^(n)(x)")) && step.iter().any(|t| t.replace("^(n)", "^(n-1)") == r);
        if two && forms.iter().any(|t| t == r) || next && step.iter().any(|t| t == r) || back {
            found.push((f.clone(), l.clone()));
        }
    }
    for (f, line) in found {
        let g = crate::generic::body::written(&f);
        let mut now = p.row.clone();
        // 内側から 1 つずつ
        while let Some(t) = Scan::new(&now).and_then(|s| {
            let k = s.uses(&f).find(|&k| s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 4) == Some(&Tok::RParen) && s.tok(k + 5) == Some(&Tok::LParen))?;
            let Some(Tok::Num(n)) = s.tok(k + 3) else { return None };
            if n.fract() != 0.0 || !(1.0..=30.0).contains(n) {
                return None;
            }
            let e = s.close(k + 5)?;
            let inner = s.chars(s.end(k + 5), s.start(e));
            let n = *n as usize;
            Some(replaced(&s, &[(k, e + 1, format!("{}{}{}", format!("{g}(").repeat(n), inner.trim(), ")".repeat(n)))]))
        }) {
            now = t;
        }
        if now != p.row {
            p.put(now);
            // 読み方を決めた行は、関数の定義の行としては読めない
            p.lines.iter_mut().filter(|l| **l == line).for_each(|l| l.clear());
            let f = crate::expand::screen_name(&f);
            p.note(format!("{f}² は、上の行のとおり合成 {f} ∘ {f} と読みました（値の 2 乗なら {f}(x)² と書いてください）"));
        }
    }
}

/// 上の行（スライダー）で $k=4$ と決めてあるときの、番号 $a_k$・$a_{k+1}$。番号の文字を、その値に
pub(super) fn indices(p: &mut Page) {
    if !p.row.contains("_(") || p.params.is_empty() {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    // 図の行 D_k・(n,a_n) は、スライダーを動かして見る今までの道のまま。値についての主張だけ
    if !s.outside(|t| matches!(t, Tok::Rel(_))) || s.outside(|t| matches!(t, Tok::Sym('∈'))) || p.row.starts_with('@') || p.row.contains('⊗') {
        return;
    }
    let mut letters: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(a)) = s.tok(k) else { continue };
        if s.tok(k + 1) != Some(&Tok::Sub) || s.tok(k + 2) != Some(&Tok::LParen) {
            continue;
        }
        let Some(e) = s.close(k + 2) else { return };
        // 数列を決めた行 a_(n)=… が、別にある
        let family = p.others().any(|l| {
            let Some(d) = Scan::new(l) else { return false };
            d.tok(0) == Some(&Tok::Var(a.clone())) && d.tok(1) == Some(&Tok::Sub) && d.close(2).is_some_and(|c| c == 4 && matches!(d.tok(3), Some(Tok::Var(_))) && d.tok(5) == Some(&Tok::Rel(Rel::Eq)))
        });
        if !family {
            continue;
        }
        for j in k + 3..e {
            if let Some(Tok::Var(v)) = s.tok(j) {
                if p.params.get(v).is_some_and(|x| x.im == 0.0 && x.re.fract() == 0.0 && x.re >= 0.0) && !letters.contains(v) {
                    letters.push(v.clone());
                }
            }
        }
    }
    letters.retain(|v| !moved(&s, &Tok::Var(v.clone()), true) || s.tok(1) == Some(&Tok::Sub) && !binds(&s, v));
    if letters.is_empty() {
        return;
    }
    let spans: Vec<(usize, usize, String)> = (0..s.len_tokens()).filter_map(|k| match s.tok(k) {
        Some(Tok::Var(v)) if letters.contains(v) => Some((k, k + 1, format!("{}", p.params[v].re))),
        _ => None,
    }).map(|(a, b, t)| if s.tok(a.wrapping_sub(1)) == Some(&Tok::LParen) && s.tok(b) == Some(&Tok::RParen) { (a, b, t) } else { (a, b, format!("({t})")) }).collect();
    let now = replaced(&s, &spans);
    // a_(4+1) は a_(5)
    let now = folded(&now).unwrap_or(now);
    let told = letters.iter().map(|v| format!("{} = {}", crate::expand::screen_name(v), p.params[v].re)).collect::<Vec<_>>().join("、");
    p.put(now);
    p.note(format!("番号は、上の行の {told} と読みました"));
    p.used.extend(letters);
}

/// 和・積・量化が動かす文字か
fn binds(s: &Scan, v: &str) -> bool {
    s.uses(v).any(|k| k > 1 && s.tok(k - 1) == Some(&Tok::LParen) && matches!(s.tok(k - 2), Some(Tok::Op(_))) || s.tok(k + 1) == Some(&Tok::Sym('∈')))
}

/// 番号の中の数の式を、1 つの数に
fn folded(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let mut spans = Vec::new();
    for k in 0..s.len_tokens() {
        if s.tok(k) == Some(&Tok::Sub) {
            let e = s.close(k + 1)?;
            let inner = s.chars(s.end(k + 1), s.start(e));
            if let Some(v) = constant(&inner).filter(|v| v.fract() == 0.0) {
                spans.push((k, e + 1, if v >= 0.0 { format!("_{v}") } else { format!("_({v})") }));
            }
        }
    }
    (!spans.is_empty()).then(|| replaced(&s, &spans))
}

/// 名前 `v` が、行列・集合でない 1 文字の数か（[`super::signs`]）
pub(super) fn number(p: &Page, v: &str) -> bool {
    matches!(p.kind(v), Some(Kind::Whole | Kind::Real | Kind::Complex)) || p.value(v).is_some_and(|r| constant(r).is_some())
}

/// ハットの付いた名前 $\hat x=2$（数を決めてあれば、フーリエ変換ではない）と、座標の単位ベクトル $\hat{\mathbf x}\cdot\hat{\mathbf y}$
pub(super) fn hats(p: &mut Page) {
    if !p.row.contains("{hat_") {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    let hats: Vec<(usize, String)> = (0..s.len_tokens()).filter_map(|k| match s.tok(k) {
        Some(Tok::Var(v)) if v.starts_with("hat_") => Some((k, v.clone())),
        _ => None,
    }).collect();
    let defines = hats.first().is_some_and(|h| h.0 == 0) && s.tok(1) == Some(&Tok::Rel(Rel::Eq));
    if hats.is_empty() || defines || hats.iter().any(|(k, _)| s.tok(k + 1) == Some(&Tok::LParen) && !matches!(k.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Num(_)))) {
        return;
    }
    if hats.iter().all(|(_, v)| p.params.contains_key(v)) {
        let spans: Vec<(usize, usize, String)> = hats.iter().map(|(k, v)| (*k, k + 1, slider(p.params[v]))).collect();
        let now = replaced(&s, &spans);
        p.put(now);
        p.used.extend(hats.into_iter().map(|h| h.1));
        return;
    }
    let axis = |v: &str| match v {
        "hat_x" | "hat_i" => Some("(1,0,0)"),
        "hat_y" | "hat_j" => Some("(0,1,0)"),
        "hat_z" | "hat_k" => Some("(0,0,1)"),
        _ => None,
    };
    // 積の記号 · × があり、どの名前も x̂・ŷ・ẑ で、フーリエ変換を決める行も無い
    let multiplied = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Star | Tok::Cross)));
    if multiplied && s.names().iter().all(|n| axis(n).is_some()) && !p.others().any(|l| l.contains("{hat_")) {
        let spans: Vec<(usize, usize, String)> = hats.iter().filter_map(|(k, v)| Some((*k, k + 1, axis(v)?.to_string()))).collect();
        let now = replaced(&s, &spans);
        p.put(now);
        p.note("ハットの付いた x・y・z（i・j・k）は、座標の向きの単位ベクトルと読みました（フーリエ変換なら、x̂(ξ) のように変数を書いてください）");
    }
}

/// 上の行の式 $D=b^2-4ac$ で決まっている名前の、2 つ目の行 $D=1$・$D<0$: 上の行の値で比べた真偽を添える
pub(super) fn decided(p: &mut Page) {
    let Some(s) = Scan::new(&p.row) else { return };
    let (Some(Tok::Var(v)), Some(Tok::Rel(r))) = (s.tok(0), s.tok(1)) else { return };
    if s.len_tokens() < 3 || crate::equation::coord_index(v).is_some() {
        return;
    }
    let right = s.from(2);
    let first = v.chars().next();
    let Some(line) = p.above().iter().find(|l| l.chars().find(|c| *c != '{') == first && l.split_once('=').is_some_and(|(h, _)| super::name(h).as_deref() == Some(v.as_str()))) else { return };
    let Some(by) = line.split_once('=').map(|l| l.1.to_string()) else { return };
    // 数そのものの行（スライダー）は、決め直した行
    let letters = Scan::new(&by).map(|b| b.names()).unwrap_or_default();
    let number = by.trim().trim_start_matches(['-', '−']).chars().all(|c| c.is_ascii_digit() || c == '.');
    if number || !letters.iter().all(|n| p.params.contains_key(n) && crate::equation::coord_index(n).is_none()) || tight(&by) == tight(&right) {
        return;
    }
    let plain = |t: &str| !t.contains(['@', '⦃', '[', ',', '∈', '…']);
    if !plain(&by) || !plain(&right) || !Scan::new(&right).is_some_and(|r| r.names().iter().all(|n| p.params.contains_key(n))) {
        return;
    }
    let (Some(a), Some(b)) = (super::evaluated(&by, p.params), super::evaluated(&right, p.params)) else { return };
    let same = (a - b).abs() < 1e-9 * (1.0 + a.abs());
    let holds = match r {
        Rel::Eq => same,
        Rel::Lt => a < b && !same,
        Rel::Le => a < b || same,
        Rel::Gt => a > b && !same,
        Rel::Ge => a > b || same,
    };
    let shown = crate::expand::screen_name(v);
    let value = if (a - a.round()).abs() < 1e-9 { format!("{}", a.round()) } else { format!("約 {a:.4}") };
    let note = format!("{shown} は上の行の式で決まっていて {value} なので、この式は{}", if holds { "成り立つ（真）" } else { "成り立たない（偽）" });
    p.note(note);
    p.used.extend(letters);
}

/// 点の計算 $P'-P=(1,2)$・$(1,2)-P=(1,1)$ の中の、$P=(0,0)$ と決めた名前（区間とも読めるので、成分で）
pub(super) fn points(p: &mut Page) {
    if !p.row.contains('=') || !p.row.contains(',') || p.row.contains(['∈', '⊂', '⊆', '∪', '∩', '∖', '⦃', '⇒', '⇔', '@', '⟦', '[', '|']) {
        return;
    }
    let Some(s) = Scan::new(&p.row) else { return };
    let tuple = |r: &str| Scan::new(r).is_some_and(|r| r.tok(0) == Some(&Tok::LParen) && r.close(0) == Some(r.len_tokens() - 1) && r.arguments(0, r.len_tokens() - 1).len() > 1 && r.arguments(0, r.len_tokens() - 1).iter().all(|a| constant(a).is_some()));
    // 行が、点と数の + − の式だけ
    let plain = (0..s.len_tokens()).all(|k| matches!(s.tok(k), Some(Tok::Num(_) | Tok::Var(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Comma | Tok::LParen | Tok::RParen | Tok::Rel(Rel::Eq))));
    let literal = (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::LParen) && s.close(k).is_some_and(|e| s.arguments(k, e).len() > 1) && !matches!(k.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Var(_))));
    let summed = (1..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Plus | Tok::Minus)) && s.around(k).is_empty());
    let names = s.names();
    if !plain || !literal || !summed || names.is_empty() || !names.iter().all(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && p.value(n).is_some_and(tuple)) {
        return;
    }
    let spans: Vec<(usize, usize, String)> = (0..s.len_tokens()).filter_map(|k| match s.tok(k) {
        Some(Tok::Var(v)) if s.tok(k + 1) != Some(&Tok::LParen) => Some((k, k + 1, p.value(v)?.to_string())),
        _ => None,
    }).collect();
    let now = replaced(&s, &spans);
    p.put(now);
    p.used.extend(names);
}
