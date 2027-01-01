//! 関数解析の言葉の行: 完備・バナッハ空間・ヒルベルト空間、$\ell^p$・$L^p$ どうしの包含、稠密、弱収束と強収束、$\ell^2$ の全部の元での主張。
//!
//! 空間の名前（[`Room`]）について知られている定理（リース–フィッシャー・ハイネ–ボレル・ヘルダー・リーマン–ルベーグ）から答え、理由に定理の名前か反例を書く。
//! 数直線の集合・極限になる文は、今までの道が読む文に直す

use super::page::{shown, Page};
use super::space::{bare, split, tight, World};
use super::{Answer, Shown};

/// 指数 p
#[derive(Debug, Clone, Copy, PartialEq)]
enum Power {
    Finite(f64),
    Infinite,
}

impl Power {
    fn read(t: &str, page: &Page) -> Option<Power> {
        let t = bare(t);
        if t == "∞" {
            return Some(Power::Infinite);
        }
        page.number(t).filter(|p| *p > 0.0).map(Power::Finite)
    }

    fn size(self) -> f64 {
        if let Power::Finite(p) = self { p } else { f64::INFINITY }
    }

    fn text(self) -> String {
        if let Power::Finite(p) = self { format!("{p}") } else { "∞".into() }
    }
}

/// 名前で呼ぶ空間
#[derive(Debug, Clone, PartialEq)]
enum Room {
    /// $\ell^p$
    Seq(Power),
    /// $L^p(D)$: D の文と、長さ（有限なら Some）
    Fun(Power, String, Option<f64>),
    /// $C(D)$・$C([a,b])$: D がコンパクトか
    Cont(String, Option<bool>),
    /// 0 に近づく数列の空間 $c_0$
    Null,
    /// 有限個だけ 0 でない数列の空間 $c_{00}$
    Few,
    /// $\mathbb R^n$・$\mathbb C^n$
    Flat(String),
}

/// 区間 D の長さと、コンパクトか
fn domain(t: &str, page: &Page) -> (Option<f64>, Option<bool>) {
    let t = bare(t);
    if t == "ℝ" || t.contains('∞') {
        return (Some(f64::INFINITY), Some(false));
    }
    let inner = t.strip_prefix(['[', '(']).and_then(|r| r.strip_suffix([']', ')'])).unwrap_or_default();
    if let [a, b] = split(inner, |c| c == ',')[..] {
        if let (Some(a), Some(b)) = (page.number(a), page.number(b)) {
            return ((b > a).then_some(b - a), Some(t.starts_with('[') && t.ends_with(']')));
        }
    }
    (None, None)
}

fn room(t: &str, page: &Page) -> Option<Room> {
    let t = tight(t);
    let t = bare(&t);
    let taken = |n: &str| page.defined(n);
    if let Some(p) = t.strip_prefix("{ell}^").or_else(|| t.strip_prefix("l^").filter(|_| !taken("l"))) {
        return Power::read(p, page).map(Room::Seq);
    }
    match t {
        "c_0" if !taken("c_0") => return Some(Room::Null),
        "c_00" | "c_(00)" if !taken("c_00") => return Some(Room::Few),
        _ => {}
    }
    if t == "ℝ" || t == "ℂ" || t.strip_prefix(['ℝ', 'ℂ']).and_then(|r| r.strip_prefix('^')).is_some_and(|n| bare(n).chars().all(char::is_alphanumeric)) || t.starts_with("[-∞,∞]") && t.split('×').all(|f| f == "[-∞,∞]") {
        return Some(Room::Flat(t.into()));
    }
    let call = |r: &str| -> Option<String> {
        let end = r.ends_with([')', ']']);
        let one = r.starts_with('(') || r.starts_with('[');
        (end && one && r.len() > 2).then(|| if r.starts_with('(') && split(&r[1..r.len() - 1], |c| c == ',').len() == 1 { r[1..r.len() - 1].to_string() } else { r.to_string() })
    };
    if let Some(r) = t.strip_prefix("L^").filter(|_| !taken("L")) {
        let e = if r.starts_with('(') { r.find(')')? + 1 } else { r.chars().next()?.len_utf8() };
        let d = call(&r[e..])?;
        let (size, _) = domain(&d, page);
        return Power::read(&r[..e], page).map(|p| Room::Fun(p, d, size));
    }
    if let Some(r) = t.strip_prefix('C').filter(|_| !taken("C") && !page.function("C")) {
        let r = r.strip_prefix("^(0)").unwrap_or(r);
        let d = call(r)?;
        if d == "ℝ" || d.starts_with(['[', '(']) {
            let (_, compact) = domain(&d, page);
            return Some(Room::Cont(d, compact));
        }
    }
    None
}

fn own(v: Option<bool>, not: bool, why: &str) -> Option<Answer> {
    Some(Answer::Own(Shown::truth(v.map(|v| v != not), why)))
}

/// 言葉の終わりの「でない」「です」を外す
fn plain(t: &str) -> (String, bool) {
    let mut t = tight(t);
    for e in ["です", "である", "だ", "."] {
        t = t.strip_suffix(e).map_or(t.clone(), str::to_string);
    }
    for e in ["ではありません", "ではない", "でない"] {
        if let Some(r) = t.strip_suffix(e) {
            return (r.into(), true);
        }
    }
    match t.strip_prefix("isnot") {
        Some(r) => (format!("is{r}"), true),
        None => (t, false),
    }
}

/// 行を、主語と言葉に分ける
fn said(line: &str) -> Option<(&str, String)> {
    if let Some(k) = split_at(line, 'は') {
        return Some((line[..k].trim(), line[k + 'は'.len_utf8()..].trim().to_string()));
    }
    let k = line.find(" is")?;
    Some((line[..k].trim(), line[k..].trim().to_string()))
}

/// 括弧の外の、初めの字
fn split_at(t: &str, c: char) -> Option<usize> {
    let first = split(t, |x| x == c)[0];
    (first.len() < t.trim_start().len() && split(t, |x| x == c).len() > 1).then(|| t.find(first).unwrap_or(0) + first.len()).and_then(|k| t[k..].find(c).map(|j| j + k))
}

/// 完備・バナッハ空間・ヒルベルト空間
fn complete(line: &str, page: &Page) -> Option<Answer> {
    let (subject, tail) = said(line)?;
    let (tail, not) = plain(&tail);
    // (X, ‖·‖_p) は完備・X は ‖·‖_p で完備
    let (mut subject, mut norm) = (subject.to_string(), None);
    if let Some(inner) = subject.strip_prefix('(').and_then(|t| t.strip_suffix(')')) {
        if let [x, n] = split(inner, |c| c == ',')[..] {
            if tight(n).contains("norm(*") {
                norm = Some(tight(n));
                subject = x.to_string();
            }
        }
    }
    let mut word = tail.clone();
    if let Some(k) = tail.starts_with('@').then(|| tail.find(')')).flatten() {
        norm = Some(tail[..=k].to_string());
        word = ["に関して", "について", "のノルムで", "で"].iter().find_map(|w| tail[k + 1..].strip_prefix(w))?.to_string();
    }
    let hilbert = matches!(word.as_str(), "ヒルベルト空間" | "Hilbert空間" | "isaHilbertspace" | "isHilbertspace");
    let banach = matches!(word.as_str(), "バナッハ空間" | "Banach空間" | "isaBanachspace" | "isBanachspace");
    if !(hilbert || banach || matches!(word.as_str(), "完備" | "完備距離空間" | "完備な距離空間" | "iscomplete")) {
        return None;
    }
    let power = match &norm {
        None => None,
        Some(n) => Some(Power::read(n.strip_prefix("@lpnorm(*,").and_then(|r| r.strip_suffix(')')).unwrap_or(if n.starts_with("@norm(") { "2" } else { "" }), page)?),
    };
    let x = shown(&subject);
    const PARALLEL: &str = "平行四辺形の等式 ‖f+g‖² + ‖f−g‖² = 2‖f‖² + 2‖g‖² が、交わらない所だけで 0 でない 2 つの元で成り立たないので、ノルムが内積から決まりません";
    let Some(room) = room(&subject, page) else {
        if hilbert || banach || norm.is_some() {
            return None;
        }
        // 数直線・平面の集合: 完備なのは閉集合のとき、そのときだけ
        let words = format!("{} は {}", subject, if not { "閉 でない" } else { "閉" });
        return Some(Answer::Text(words, vec!["ℝⁿ の部分集合が（ふつうの距離で）完備なのは、閉集合のとき、そのときだけです".into()]));
    };
    match room {
        Room::Flat(_) => own(Some(true), not, "有限次元の空間では、どのコーシー列も座標ごとに収束します（ノルムの取り方によりません）").filter(|_| power.is_none() || !hilbert || power == Some(Power::Finite(2.0))),
        Room::Seq(p) | Room::Fun(p, _, _) => {
            if power.is_some_and(|q| q != p) {
                return own(None, not, &format!("{x} の、ほかのノルムでの完備性は、まだ決められません"));
            }
            if p.size() < 1.0 {
                return own(None, not, &format!("p = {} < 1 では ‖·‖_p がノルムになりません", p.text()));
            }
            if hilbert {
                return own(Some(p == Power::Finite(2.0)), not, if p == Power::Finite(2.0) { "内積 ⟨f, g⟩ のノルムで完備です（リース–フィッシャーの定理）" } else { PARALLEL });
            }
            own(Some(true), not, &format!("{x} は、p = {} のノルムで完備です（リース–フィッシャーの定理）", p.text()))
        }
        Room::Null if power.is_none_or(|p| p == Power::Infinite) => own(Some(!hilbert), not, if hilbert { PARALLEL } else { "ℓ^∞ の閉じた部分空間なので、上限のノルムで完備です" }),
        Room::Few => own(Some(false), not, "初めの n 項だけを取った (1, 1/2, 1/4, …) の列はコーシー列ですが、近づく先は 0 でない項が限りなくあります"),
        Room::Cont(_, compact) => match (power.unwrap_or(Power::Infinite), compact) {
            (_, None) => own(None, not, &format!("{x} の範囲を読めません")),
            (Power::Infinite, Some(true)) => own(Some(!hilbert), not, if hilbert { PARALLEL } else { "一様収束する連続関数の列の極限は連続なので、上限のノルムで完備です" }),
            (Power::Finite(p), Some(true)) if p >= 1.0 => own(Some(false), not, &format!("真ん中の幅 1/n の所だけで 0 から 1 へ上がる連続関数の列は ‖·‖_{p} のコーシー列ですが、近づく先は連続でない段の関数です")),
            _ => own(None, not, "コンパクトでない範囲では、‖f‖ が有限でない連続関数があります。[a, b] の上で書いてください"),
        },
        Room::Null => own(None, not, "上限のノルムのほかは、まだ決められません"),
    }
}

/// $\ell^p\subseteq\ell^q$・$L^p(D)\subseteq L^q(D)$・$C([a,b])\subseteq L^p([a,b])$
fn inclusion(line: &str, page: &Page) -> Option<Answer> {
    let [l, r] = split(line, |c| "⊆⊂⊊⊈".contains(c))[..] else { return None };
    let sign = line[line.find(l)? + l.len()..].trim_start().chars().next()?;
    let (a, b) = (room(l, page)?, room(r, page)?);
    let not = sign == '⊈';
    let proper = sign == '⊊';
    let known = |v: bool, why: String| own(Some(if proper && a == b { false } else { v }), not, &why);
    match (&a, &b) {
        (Room::Seq(p), Room::Seq(q)) => {
            let (s, t) = (p.size(), q.size());
            if s <= t {
                known(true, "Σ|xₙ|^p が有限なら |xₙ| は 0 に近づき、|xₙ| ≤ 1 の所では |xₙ|^q ≤ |xₙ|^p です（p ≤ q）".into())
            } else {
                let e = if let Power::Infinite = p { "xₙ = 1".to_string() } else { format!("xₙ = n^(−1/{})", q.text()) };
                known(false, format!("{e} は {} に入りますが、{} に入りません", shown(l), shown(r)))
            }
        }
        (Room::Seq(p), Room::Null) => known(*p != Power::Infinite, if *p == Power::Infinite { "xₙ = 1 は 0 に近づきません".into() } else { "Σ|xₙ|^p が有限なら、xₙ は 0 に近づきます".into() }),
        (Room::Null, Room::Seq(q)) => known(*q == Power::Infinite, if *q == Power::Infinite { "収束する数列は有界です".into() } else { "xₙ = 1/log(n + 1) は 0 に近づきますが、どの有限の p でも Σ|xₙ|^p は発散します".into() }),
        (Room::Few, Room::Seq(_) | Room::Null) => known(true, "有限個の項だけの和です".into()),
        (Room::Fun(p, d, size), Room::Fun(q, e, _)) => {
            let (s, t) = (p.size(), q.size());
            if d != e {
                return own(None, not, "範囲の違う L^p どうしは、比べられません");
            }
            if s == t {
                return known(true, "同じ空間です".into());
            }
            match size {
                None => own(None, not, "範囲の長さが有限かが分かりません"),
                Some(m) if m.is_finite() && s > t => known(true, format!("長さが有限（{}）の範囲では、ヘルダーの不等式から ‖f‖_{} ≤ |D|^(1/{} − 1/{}) ‖f‖_{} です", round(*m), q.text(), q.text(), p.text(), p.text())),
                Some(_) if s < t => known(false, format!("1 点 c の近くだけで |x − c|^(−1/{}) の関数は、{} に入りますが {} に入りません", if let Power::Finite(q) = q { format!("{q}") } else { format!("{}", 2.0 * s) }, shown(l), shown(r))),
                Some(_) => known(false, format!("遠くで |x|^(−1/{}) の関数は、{} に入りますが {} に入りません", q.text(), shown(l), shown(r))),
            }
        }
        (Room::Cont(d, Some(true)), Room::Fun(_, e, _)) if d == e => known(true, "閉区間の上の連続関数は有界です".into()),
        (Room::Fun(_, d, _), Room::Cont(e, _)) if d == e => known(false, "段のある関数は連続ではありません".into()),
        _ => None,
    }
}

fn round(v: f64) -> String {
    crate::views::table::number_text(v)
}

/// $A$ は $X$ で稠密 → $\overline A=X$
fn dense(line: &str, page: &Page) -> Option<Answer> {
    let (subject, tail) = said(line)?;
    let (tail, not) = plain(&tail);
    let of = if let Some(t) = ["で稠密", "において稠密", "の中で稠密", "の稠密な部分集合", "の稠密部分集合"].iter().find_map(|w| tail.strip_suffix(w)) {
        t.to_string()
    } else if let Some(t) = tail.strip_prefix("isdensein") {
        t.to_string()
    } else if matches!(tail.as_str(), "稠密" | "isdense") {
        "ℝ".into()
    } else {
        return None;
    };
    if room(subject, page).is_some_and(|r| !matches!(r, Room::Flat(_))) || room(&of, page).is_some_and(|r| !matches!(r, Room::Flat(_))) {
        return own(None, not, "関数・数列の空間の中で稠密かは、まだ決められません");
    }
    // 並べた有限個の点は、それだけで閉集合（番号の文字の入った {cos n} は、数列の値の集合）
    let indexed = crate::generic::Scan::new(subject).is_some_and(|s| s.names().iter().any(|n| matches!(n.as_str(), "n" | "m" | "k") && !crate::expand::is_defined(n)));
    if !indexed && (tight(subject).starts_with('⦃') || subject.starts_with("@fracpart(")) && !subject.contains('∣') && split(&of, |c| c == ',').len() == 1 && (of == "ℝ" || domain(&of, page).0.is_some_and(|m| m > 0.0)) {
        return own(Some(false), not, "有限個の点の集合は閉集合なので、閉包を取っても増えません");
    }
    let text = if of == "ℝ" { format!("@cl({subject}){}ℝ", if not { '≠' } else { '=' }) } else { format!("{}{of}⊆ @cl({subject}){}", if not { "¬(" } else { "" }, if not { ")" } else { "" }) };
    Some(Answer::Text(text, vec![format!("{} が {} で稠密なのは、閉包が {} を含むことです", shown(subject), shown(&of), shown(&of))]))
}

/// 後ろの空間 ` in L^(2)([0,1])`・`(L^(2)([0,1]))`
fn placed(t: &str, page: &Page) -> Option<(String, Option<Room>)> {
    let t = t.trim();
    if let Some((x, r)) = t.split_once(" in ").or_else(|| t.split_once(" in")) {
        return Some((x.trim().into(), Some(room(r, page)?)));
    }
    if let Some(k) = t.rfind(" (").filter(|_| t.ends_with(')')) {
        if let Some(r) = room(&t[k + 1..], page) {
            return Some((t[..k].trim().into(), Some(r)));
        }
    }
    Some((t.into(), None))
}

/// $x_n\rightharpoonup x$・$x_n\to x$（空間を書いたものか、$\ell^2$ の標準の基底 $e_n$）
fn weakly(line: &str, page: &Page) -> Option<Answer> {
    let (l, r, weak) = if let [l, r] = split(line, |c| c == '⇀')[..] {
        (l.to_string(), r.to_string(), true)
    } else {
        let inner = line.trim().strip_prefix("@tends(")?.strip_suffix(')')?;
        let [l, r] = split(inner, |c| c == ',')[..] else { return None };
        (bare(l).to_string(), bare(r).to_string(), false)
    };
    let f = tight(&l);
    let (name, n) = f.split_once("_(").and_then(|(a, b)| Some((a.to_string(), b.strip_suffix(')')?.to_string())))?;
    if !n.chars().all(char::is_alphabetic) || !name.chars().all(char::is_alphanumeric) {
        return None;
    }
    let (to, place) = placed(&r, page)?;
    let head = format!("{name}_({n})");
    let given = page.right(&head);
    let ruled = page.lines.iter().find_map(|l| {
        let (h, b) = l.split_once('=')?;
        let v = tight(h).strip_prefix(&format!("{head}("))?.strip_suffix(')')?.to_string();
        Some((v, b.trim().to_string()))
    });
    // 標準の基底
    if name == "e" && given.is_none() && ruled.is_none() && place.as_ref().is_none_or(|p| matches!(p, Room::Seq(_) | Room::Null)) {
        if place.is_none() && !weak && !page.lines.iter().any(|l| l.contains("{ell}")) && page.number(&to).is_none() {
            return None;
        }
        let p = if let Some(Room::Seq(p)) = place { p } else { Power::Finite(2.0) };
        let zero = page.number(&to)? == 0.0;
        let room = if matches!(place, Some(Room::Null)) { "c₀".to_string() } else { format!("ℓ^{}", p.text()) };
        let read = format!("eₙ は、{room} の標準の基底（n 番だけ 1）と読みました");
        let (v, why) = if !weak {
            (false, format!("どの n でも ‖eₙ‖ = 1、m ≠ n なら ‖eₘ − eₙ‖ ≥ 1 なので、ノルムでは収束しません。{read}"))
        } else if p == Power::Finite(1.0) && !matches!(place, Some(Room::Null)) {
            (false, format!("有界な数列 y = (1, 1, 1, …) で決まる ℓ^1 の上の汎関数の値が、いつも 1 です。{read}"))
        } else if p == Power::Infinite {
            return own(None, false, &format!("ℓ^∞ の双対は数列では表せないので、弱収束はまだ決められません。{read}"));
        } else {
            (zero, if zero { format!("どの y でも ⟨eₙ, y⟩ = yₙ → 0 です。{read}") } else { format!("弱い極限は 0 だけです。{read}") })
        };
        return own(Some(v), false, &why);
    }
    let Some(Room::Fun(p, d, size)) = place else {
        if weak {
            return own(None, false, &format!("どの空間での弱収束かと、{} の式が要ります。後ろに in L^2([0, 1]) と書き、f_n(x) = … の行を足してください", shown(&l)));
        }
        return None;
    };
    let Some((x, body)) = ruled else { return own(None, false, &format!("{}(x) = … の行がありません", shown(&l))) };
    page.right(&head);
    if weak {
        // 振動する関数 c·sin(nx + …)・cos(nx) の弱い極限は 0（リーマン–ルベーグの補題）
        if !(waves(&body, &n, &x) && size.is_some_and(f64::is_finite) && p.size() > 1.0 && p != Power::Infinite) {
            return own(None, false, &format!("弱収束を決められるのは、有限の区間の上の、sin(nx)・cos(nx) の数の倍だけです。強収束なら弱収束もするので、{} → {} の行で確かめてください", shown(&l), shown(&to)));
        }
        let Some(v) = page.number(&to) else { return own(None, false, &format!("{} が 0 と同じ関数かが分かりません", shown(&to))) };
        return own(Some(v == 0.0), false, "細かく振動する sin(nx)・cos(nx) は、どの g を掛けて積分しても 0 に近づきます（リーマン–ルベーグの補題）。弱い極限は 1 つだけです");
    }
    let Power::Finite(q) = p else { return own(None, false, "L^∞ での収束は、sup の極限の行 lim sup |f_n(x) − f(x)| = 0 で書いてください") };
    // 極限の関数 f は f(x) に
    let to = if page.number(&to).is_some() { to } else if page.function(&to) { format!("{to}({x})") } else { return own(None, false, &format!("極限 {} を決める行がありません", shown(&to))) };
    let inner = d.strip_prefix(['[', '(']).and_then(|r| r.strip_suffix([']', ')'])).unwrap_or_default();
    let (a, b) = match split(inner, |c| c == ',')[..] {
        _ if d == "ℝ" => ("-∞".to_string(), "∞".to_string()),
        [a, b] => (a.to_string(), b.to_string()),
        _ => return own(None, false, &format!("範囲 {} を読めません", shown(&d))),
    };
    // 偶数乗なら絶対値は要らない（式の計算で決めやすい）
    let whole = if page.number(&to) == Some(0.0) { format!("{head}({x})") } else { format!("{head}({x})-({to})") };
    let size = if (q / 2.0).fract() == 0.0 { format!("({whole})^({q})") } else { format!("(abs({whole}))^({q})") };
    Some(Answer::Text(format!("@lim({n},∞) @int({x},{a},{b})({size}) =0"), vec![format!("{} での収束は、差の {q} 乗の積分が 0 に近づくことです", shown(&format!("L^({})({d})", p.text())))]))
}

/// 引数を書かない関数の列のノルム $\lVert f_n\rVert_{L^p([a,b])}$・$\lVert f_n-f\rVert_{L^2([0,1])}$ を、定義の積分に
fn lengths(line: &str, page: &Page) -> Option<Answer> {
    const HEAD: &str = "@lpnormon(";
    if !line.contains(HEAD) || !line.contains("_(") {
        return None;
    }
    let (mut out, mut rest) = (String::new(), line);
    while let Some(k) = rest.find(HEAD) {
        let inner = &rest[k + HEAD.len()..];
        let end = inner.char_indices().scan(1i32, |d, (j, c)| {
            *d += i32::from("([".contains(c)) - i32::from(")]".contains(c));
            Some((j, *d))
        }).find(|x| x.1 == 0)?.0;
        let [f, p, d @ ..] = &split(&inner[..end], |c| c == ',')[..] else { return None };
        let d = d.join(",");
        let (d, p) = (bare(&d).to_string(), page.number(p).filter(|p| *p >= 1.0)?);
        let ends = split(d.strip_prefix(['[', '('])?.strip_suffix([']', ')'])?, |c| c == ',');
        let [a, b] = ends[..] else { return None };
        // 1 次の和の、関数の名前ごとに (x) を付ける
        let mut body = String::new();
        let mut from = 0;
        let f = tight(f);
        for (k, _) in f.match_indices(['+', '-']).chain(std::iter::once((f.len(), ""))) {
            let part = &f[from..k];
            let known = page.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| tight(h) == format!("{part}(x)")));
            if part.is_empty() && from == 0 && k == 0 {
            } else if known {
                body.push_str(&format!("{part}(x)"));
            } else if page.number(part).is_some() {
                body.push_str(part);
            } else {
                return None;
            }
            if k < f.len() {
                body.push_str(&f[k..k + 1]);
            }
            from = k + 1;
        }
        let size = if (p / 2.0).fract() == 0.0 { format!("({body})^({p})") } else { format!("(abs({body}))^({p})") };
        out.push_str(&rest[..k]);
        out.push_str(&if p == 1.0 { format!("(@int(x,{a},{b})({size}))") } else { format!("(@int(x,{a},{b})({size}))^(1/{p})") });
        rest = &inner[end + 1..];
    }
    out.push_str(rest);
    Some(Answer::Text(out, vec!["L^p のノルムは、定義の (∫|f|^p dx)^(1/p) で計算しました".into()]))
}

/// 英語で書いた位相空間の言葉 `(X,T) isnotHausdorff` を、日本語の行に
fn english(line: &str, _: &Page) -> Option<Answer> {
    let k = line.find(" is")?;
    let subject = line[..k].trim();
    if !(subject.starts_with('(') && subject.ends_with(')') && split(&subject[1..subject.len() - 1], |c| c == ',').len() == 2) {
        return None;
    }
    let (t, not) = plain(&line[k..]);
    let word = match t.as_str() {
        "isHausdorff" => "ハウスドルフ",
        "isconnected" => "連結",
        "iscompact" => "コンパクト",
        "isT_0" => "T_0",
        "isT_1" => "T_1",
        "isdiscrete" => "離散",
        "isatopologicalspace" => "位相空間",
        _ => return None,
    };
    Some(Answer::Text(format!("{subject} は{word}{}", if not { "でない" } else { "" }), Vec::new()))
}

/// 像の書き方 $f([-1,2])\text{ はコンパクト}$ を、集合 $\{f(x)\mid x\in[-1,2]\}$ の言葉に
fn image(line: &str, page: &Page) -> Option<Answer> {
    let k = split_at(line, 'は')?;
    let subject = line[..k].trim();
    let (f, r) = subject.split_once('(')?;
    let set = r.strip_suffix(')')?.trim();
    if !(f.chars().count() == 1 && f.starts_with(char::is_lowercase)) || !page.function(f) || set.strip_prefix(['[', '(']).and_then(|s| s.strip_suffix([']', ')'])).is_none_or(|s| split(s, |c| c == ',').len() != 2) {
        return None;
    }
    Some(Answer::Text(format!("⦃{f}(x)∣x∈{set}⦄ {}", &line[k..]), vec![format!("{} は、像 {{{f}(x) ∣ x ∈ {}}} です", shown(subject), shown(set))]))
}

/// もう決めた集合の名前と、その名前を右辺に使う集合の行 $A=\{x\in A\mid\dots\}$ は、定義でなく等号の主張
fn again(line: &str, page: &Page) -> Option<Answer> {
    let (l, r) = line.split_once('=')?;
    let n = super::space::name(l)?;
    let r = r.trim();
    let used = r.match_indices(n.as_str()).any(|(k, _)| !r[..k].ends_with(|c: char| c.is_alphanumeric() || "_{@".contains(c)) && !r[k + n.len()..].starts_with(|c: char| c.is_alphanumeric() || c == '_'));
    let given = page.lines.iter().filter(|x| x.as_str() != line.trim()).any(|x| x.split_once('=').is_some_and(|(h, _)| super::space::name(h).as_deref() == Some(n.as_str())));
    (n.starts_with(char::is_uppercase) && r.starts_with('⦃') && r.contains('∣') && used && given).then(|| Answer::Text(format!("{r}={n}"), vec![format!("{n} はほかの行で決めてあるので、この行は等号の主張と読みました")]))
}

/// `sin(nx)`・`sqrt(2) sin(n pi x)`: 数の倍の sin・cos で、中が n と x の積
fn waves(body: &str, n: &str, x: &str) -> bool {
    let t = body.trim();
    let Some(k) = t.find("sin").or_else(|| t.find("cos")) else { return false };
    let (front, inner) = (t[..k].trim(), t[k + 3..].trim());
    let inner = bare(inner);
    let letters: String = inner.replace("pi", "").chars().filter(|c| c.is_alphabetic()).collect();
    let product = !inner.contains(['+', '-', '^', '/', '(']) && (letters == format!("{n}{x}") || letters == format!("{x}{n}"));
    let number = !front.contains(n) && !front.contains(x) && !front.ends_with(|c: char| c.is_alphabetic()) && !front.contains(['+', '/']);
    product && (number || front.replace("sqrt", "").chars().all(|c| !c.is_alphabetic() && c != '+' && c != '/'))
}

/// $\forall x\in\ell^2\ \lVert Tx\rVert=\lVert x\rVert$・$\le c\lVert x\rVert$・$\forall y\in\ell^2\ \lim_n\langle e_n,y\rangle=0$
fn everywhere(line: &str, page: &Page) -> Option<Answer> {
    let t = tight(line);
    let r = t.strip_prefix("@forall(")?;
    let (x, r) = r.split_once("∈{ell}^(2))")?;
    if !x.chars().all(char::is_alphanumeric) {
        return None;
    }
    let r = bare(r);
    if let Some(rest) = r.strip_prefix("@lim(").and_then(|r| r.split_once(",∞)")) {
        let (n, b) = rest;
        if [format!("@dot(e_({n}),{x})=0"), format!("@dot({x},e_({n}))=0")].iter().any(|w| w == b) && page.right(&format!("e_({n})")).is_none() {
            return own(Some(true), false, "⟨eₙ, y⟩ = yₙ で、Σ|yₙ|² が有限なので yₙ → 0 です（eₙ は ℓ² の標準の基底と読みました）");
        }
        return None;
    }
    let r = r.strip_prefix("@norm(")?;
    let (image, rest) = r.split_once(')').map(|(a, b)| if a.contains('(') { (format!("{a})"), b.strip_prefix(')').unwrap_or(b)) } else { (a.to_string(), b) })?;
    let op = [format!("({x})"), x.to_string()].iter().find_map(|e| image.strip_suffix(e.as_str())).map(str::to_string)?;
    if op.is_empty() || !op.chars().all(char::is_alphanumeric) {
        return None;
    }
    let size = format!("@norm({x})");
    if rest == format!("={size}") {
        return Some(Answer::Text(format!("@norm({op}({x})) = @norm({x})"), vec!["ℓ² のどの元でも成り立つかを確かめました".into()]));
    }
    let c = rest.strip_prefix("<=")?.strip_suffix(size.as_str())?;
    Some(Answer::Text(format!("@norm({op}) <={}", if c.is_empty() { "1" } else { c.trim_end_matches('*') }), vec![format!("どの {x} でも成り立つのは、作用素のノルム ‖{op}‖ がこの数以下のとき、そのときだけです")]))
}

/// 部分和で決めた数列のコーシーの条件は、級数の収束と同じ
fn partial_sums(line: &str, page: &Page) -> Option<Answer> {
    let t = tight(line);
    let r = t.strip_prefix("@forall(")?;
    let (e, r) = r.split_once("∈(0,∞))@exists(")?;
    let (big, r) = r.split_once("∈ℕ)@forall(")?;
    let (m, r) = r.split_once(&format!("∈ℤ∩[{big},∞))@forall("))?;
    let (n, r) = r.split_once(&format!("∈ℤ∩[{big},∞))"))?;
    let inner = bare(r).strip_prefix("abs(")?.strip_suffix(&format!(")<{e}"))?;
    let (a, b) = inner.split_once('-')?;
    let x = a.strip_suffix(&format!("_({m})")).filter(|x| b == format!("{x}_({n})")).or_else(|| a.strip_suffix(&format!("_({n})")).filter(|x| b == format!("{x}_({m})")))?;
    // x_n=Σ_{k=1}^n a_k
    let (k, body) = page.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let k = tight(h).strip_prefix(&format!("{x}_("))?.strip_suffix(')')?.to_string();
        Some((k, r.trim().to_string()))
    })?;
    let rest = body.strip_prefix("@sum(")?;
    let e = rest.find(')')?;
    let [v, from, to] = split(&rest[..e], |c| c == ',')[..] else { return None };
    let term = rest[e + 1..].trim();
    // 足す項が n によらず、和のほかに何も無いとき
    if to != k || term.contains(&k) && !term.replace("sin", "").replace("ln", "").replace("tan", "").contains(&k) || !(term.starts_with('(') && split(term, |c| "+-*/".contains(c)).len() == 1) {
        return None;
    }
    page.right(&format!("{x}_({k})"));
    Some(Answer::Text(format!("@sum({v},{from},∞) {term} は収束する"), vec![format!("部分和の列 {x}ₙ がコーシー列なのは、級数が収束するとき、そのときだけです（ℝ の完備性）")]))
}

/// $\{T\subseteq\mathcal P(X)\mid T\text{ は位相}\}$ → 位相の全部 `{Top}(X)`
fn topologies(line: &str, _: &Page) -> Option<Answer> {
    let k = line.find('⦃')?;
    let inner = &line[k + '⦃'.len_utf8()..];
    let e = inner.find('⦄')?;
    let t = tight(&inner[..e]);
    let (head, cond) = t.split_once('∣')?;
    let (name, x) = head.split_once("⊆{cal_P}(")?;
    let x = x.strip_suffix(')')?;
    [format!("{name}は位相"), format!("{name}は{x}の位相"), format!("{name}は{x}上の位相")].contains(&cond.to_string()).then(|| Answer::Text(format!("{}{{Top}}({x}){}", &line[..k], &inner[e + '⦄'.len_utf8()..]), Vec::new()))
}

pub(super) fn read(line: &str, page: &Page) -> Option<Answer> {
    [topologies, english, again, image, lengths, complete, dense, inclusion, weakly, everywhere, partial_sums].iter().find_map(|f| f(line, page))
}

/// 字の並びだけの見分け
pub(super) fn maybe(line: &str) -> bool {
    // A=⦃x∣(x∈A)…⦄・f([-1,2]) はコンパクト
    if line.starts_with(|c: char| c.is_uppercase()) && (line.contains("=⦃") || line.contains("= ⦃")) && line.contains('∣') || line.starts_with(|c: char| c.is_lowercase()) && line.contains('は') {
        return true;
    }
    ["完備", "位相", "@lpnormon(", " is", "空間", "isa", "稠密", "isdense", "⇀", "@tends(", "@forall("].iter().any(|w| line.contains(w)) || line.contains(['⊆', '⊂', '⊊', '⊈']) && ["{ell}", "L^", "C(", "C[", "c_0", "l^"].iter().any(|w| line.contains(w))
}
