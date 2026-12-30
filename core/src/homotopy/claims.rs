//! 群と図形の行: $\pi_1(X)$・$H_k(X)$ の答え、$\cong$・$\simeq$ の主張、「単連結」などの言葉

use super::groups::{lowered, presented, same, Ab, Word, G};
use super::invariants::{equivalent, fundamental, higher, homeomorphic, homology, listed, pieces, shape, with, Coef};
use super::numbers::{argument, coefficients, index};
use super::page::{drawn, ours, shown, sides, Page};
use super::space::{bare, name, read as space, split, tight, Space, World};
use super::{complex, Shown};
use dashu::integer::IBig as Int;

/// $\mathbb Z/n\mathbb Z$・$\mathbb Z/n$・$\mathbb Z_n$ の n
pub(super) fn residue(t: &str) -> Option<String> {
    let t = tight(bare(t));
    let t = t.strip_prefix("((ℤ)/(").and_then(|r| r.strip_suffix("))")).map_or(t.clone(), |n| format!("ℤ/{n}"));
    if let Some(n) = t.strip_prefix("@adic(ℤ,").and_then(|r| r.strip_suffix(')')) {
        return Some(n.into());
    }
    let r = bare(t.strip_prefix("ℤ/")?);
    let r = r.strip_suffix('ℤ').unwrap_or(r);
    (!r.is_empty() && !r.contains(['ℤ', '×', '⊕', '/', '*'])).then(|| r.to_string())
}

/// 群の式の値と、どう求めたか
pub(super) struct Group {
    pub g: G,
    notes: Vec<String>,
    /// π₁・H_k・ker/im があった（位相の行と分かる）
    asked: bool,
}

type Read<T> = Result<Option<T>, String>;

/// 群の表示 `a,b∣aba^(-1)b^(-1)`
fn presentation(inner: &str) -> Option<G> {
    let sides = split(inner, |c| c == '∣');
    let (gens, rels) = match sides.as_slice() {
        [g] => (*g, ""),
        [g, r] => (*g, *r),
        _ => return None,
    };
    let gens: Vec<String> = split(gens, |c| c == ',').into_iter().map(tight).collect();
    if gens.iter().any(|g| name(g).is_none()) {
        return None;
    }
    let mut words: Vec<Word> = Vec::new();
    for r in split(rels, |c| c == ',').into_iter().filter(|r| !r.is_empty()) {
        // u=v は uv⁻¹、最後の =1 は書いても書かなくてもよい
        let mut parts = split(r, |c| c == '=');
        let last = parts.pop()?;
        let end = if matches!(last, "1" | "e") { Vec::new() } else { word(last, &gens)? };
        if parts.is_empty() {
            words.push(end);
            continue;
        }
        for p in parts {
            words.push(word(p, &gens)?.into_iter().chain(end.iter().rev().map(|(g, s)| (*g, -s))).collect());
        }
    }
    Some(presented(gens, words))
}

fn word(t: &str, gens: &[String]) -> Option<Word> {
    let t = tight(t);
    let mut rest = t.as_str();
    let mut out: Word = Vec::new();
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix(['*', '·']) {
            rest = r;
            continue;
        }
        let part: Word;
        if rest.starts_with(['(', '[']) {
            let (open, mut depth, mut end) = (rest.starts_with('['), 0i32, None);
            for (k, c) in rest.char_indices() {
                depth += i32::from("([".contains(c)) - i32::from(")]".contains(c));
                if depth == 0 {
                    end = Some(k);
                    break;
                }
            }
            let end = end?;
            let inner = &rest[1..end];
            part = if open {
                // 交換子 [a,b] = aba⁻¹b⁻¹
                let [a, b] = split(inner, |c| c == ',')[..] else { return None };
                let (a, b) = (word(a, gens)?, word(b, gens)?);
                let back = |w: &Word| w.iter().rev().map(|(g, s)| (*g, -s)).collect::<Word>();
                [a.clone(), b.clone(), back(&a), back(&b)].concat()
            } else {
                word(inner, gens)?
            };
            rest = &rest[end + 1..];
        } else {
            let (k, g) = gens.iter().enumerate().filter(|(_, g)| rest.starts_with(g.as_str())).max_by_key(|(_, g)| g.len())?;
            part = vec![(k, 1)];
            rest = &rest[g.len()..];
        }
        let mut times = 1i64;
        if rest.starts_with('^') {
            let (e, r) = index(rest)?;
            times = bare(e).parse().ok().filter(|n: &i64| n.abs() < 100_000)?;
            rest = r;
        }
        let once: Word = if times < 0 { part.iter().rev().map(|(g, s)| (*g, -s)).collect() } else { part };
        (0..times.abs()).for_each(|_| out.extend(once.iter().copied()));
    }
    Some(out)
}

/// 右から、頭の後ろの文の全部が 1 つの引数か
fn only(t: &str) -> Option<&str> {
    argument(t).filter(|(_, tail)| tail.trim().is_empty()).map(|p| p.0)
}

/// 群の式。None は、群の式と読めない
pub(super) fn group(text: &str, page: &Page, depth: usize) -> Read<Group> {
    let t = bare(text);
    let plain = |g: G| Ok(Some(Group { g, notes: Vec::new(), asked: false }));
    if t.is_empty() || depth > 16 {
        return Ok(None);
    }
    let many = |parts: Vec<&str>, by: fn(Vec<G>) -> G| -> Read<Group> {
        let mut out = Group { g: G::trivial(), notes: Vec::new(), asked: false };
        let mut list = Vec::new();
        for p in parts {
            let Some(x) = group(p, page, depth + 1)? else { return Ok(None) };
            out.asked |= x.asked;
            out.notes.extend(x.notes);
            list.push(x.g);
        }
        out.g = by(list);
        Ok(Some(out))
    };
    let parts = split(t, |c| c == '*');
    if parts.len() > 1 {
        return many(parts, G::free_product);
    }
    if let Some(g) = super::limits::fibred(t, page)? {
        return Ok(Some(Group { g, notes: vec!["ファイバー積の写像は、余りを取り直す写像と読みました".into()], asked: true }));
    }
    let parts = split(t, |c| c == '×' || c == '⊕');
    if parts.len() > 1 {
        return many(parts, G::product);
    }
    if let Some(x) = asked(t, page)? {
        return Ok(Some(x));
    }
    let s = tight(t);
    if let Some(n) = residue(t) {
        let Some(n) = page.number(&n).filter(|n| n.fract() == 0.0 && n.abs() < 9e15) else { return Ok(None) };
        return plain(G::Ab(Ab::cyclic(Int::from(n as i64))));
    }
    match s.as_str() {
        "ℤ" => return plain(G::Ab(Ab::free(1))),
        "0" | "1" | "⦃0⦄" | "⦃1⦄" | "⦃e⦄" | "@fracpart(0)" | "@fracpart(1)" | "@fracpart(e)" => return plain(G::trivial()),
        "ℚ" | "ℝ" | "ℂ" => return plain(G::Vect(s.chars().next().unwrap_or('ℚ'), 1)),
        _ => {}
    }
    for head in ["@dot(", "@gen("] {
        if let Some(inner) = s.strip_prefix(head).and_then(|r| r.strip_suffix(')')) {
            return Ok(presentation(inner).map(|g| Group { g, notes: Vec::new(), asked: false }));
        }
    }
    // 自由群 F_n と、冪 G^n
    if let Some((n, "")) = s.strip_prefix('F').and_then(index) {
        if !page.defined(&format!("F_{n}")) {
            if let Some(n) = page.number(n).filter(|n| *n >= 0.0 && n.fract() == 0.0 && *n < 1e4) {
                return plain(G::free_group(n as usize));
            }
        }
    }
    if let Some(k) = s.rfind('^') {
        if let (Some(n), Some(g)) = (page.number(bare(&s[k + 1..])), group(&s[..k], page, depth + 1)?) {
            if n < 0.0 || n.fract() != 0.0 || n > 1e4 {
                return Ok(None);
            }
            return Ok(Some(match g.g {
                G::Vect(f, m) => Group { g: G::Vect(f, m * n as usize), ..g },
                ref x => Group { g: G::product(vec![x.clone(); n as usize]), ..g },
            }));
        }
        return Ok(None);
    }
    // nℤ ≅ ℤ
    if let Some(n) = s.strip_suffix('ℤ').and_then(|n| page.number(n)) {
        return if n.fract() == 0.0 { plain(if n == 0.0 { G::trivial() } else { G::Ab(Ab::free(1)) }) } else { Ok(None) };
    }
    // 名前を付けた群 H_1=ker ∂_1/im ∂_2・G=ℤ×ℤ
    if let Some(r) = (name(&s).is_some() && !page.params.contains_key(&s)).then(|| page.right(&s)).flatten() {
        if tight(&r) != s {
            return group(&r, page, depth + 1);
        }
    }
    Ok(None)
}

/// 次数か次元が、値の決まっていない文字のもの。$\pi_n(S^n)$・$H_n(S^n)$ は、どの $n\ge1$ でも ℤ
fn lettered(t: &str, page: &Page) -> Read<Group> {
    let Some(r) = t.strip_prefix("{pi}").or_else(|| t.strip_prefix("{tilde_H}")).or_else(|| t.strip_prefix('H')).filter(|r| r.starts_with('_')) else { return Ok(None) };
    let Some((k, r)) = index(r) else { return Ok(None) };
    let Some(x) = only(r) else { return Ok(None) };
    let letter = |t: &str| t.chars().count() == 1 && t.starts_with(char::is_lowercase) && page.number(t).is_none();
    let dim = tight(x).strip_prefix("S^(").and_then(|r| r.strip_suffix(')')).map(str::to_string);
    match dim {
        Some(n) if letter(&n) && n == k && !page.defined("S") => Ok(Some(Group { g: G::Ab(Ab::free(1)), notes: vec![format!("どの {n} ≥ 1 でも、{} ≅ ℤ です", shown(t))], asked: true })),
        Some(n) if letter(&n) && !page.defined("S") => Err(format!("S^{n} の次元 {n} の値が決まっていません。{n} のスライダーを足すか、数で書いてください（π_n(S^n) と H_n(S^n) は、文字のままで答えられます）")),
        _ if letter(k) && k != "k" && space(x, page).is_some() => Err(format!("次数 {k} の値が決まっていません。{k} のスライダーを足すか、数で書いてください")),
        _ => Ok(None),
    }
}

/// $\pi_k(X)$・$H_k(X;R)$・$H^k(X)$・$\tilde H_k(X)$・$\ker A/\operatorname{im}B$
fn asked(t: &str, page: &Page) -> Read<Group> {
    if let Some(g) = lettered(t, page)? {
        return Ok(Some(g));
    }
    if let Some(r) = kernel(t, page)? {
        return Ok(Some(r));
    }
    let done = |g: G, notes: Vec<String>| Ok(Some(Group { g, notes, asked: true }));
    if let Some(r) = t.strip_prefix("{pi}").filter(|r| r.starts_with('_')) {
        let Some((k, r)) = index(r) else { return Ok(None) };
        let Some(inner) = only(r) else { return Ok(None) };
        if page.function(&format!("{{pi}}_{k}")) || page.function(&format!("{{pi}}_({k})")) {
            return Ok(None);
        }
        let parts = split(inner, |c| c == ',');
        // 基点は、連結な図形では群を変えない
        let Some(s) = space(parts[0], page).filter(|_| parts.len() <= 2) else { return Ok(None) };
        let Some(k) = page.number(k).filter(|k| *k >= 0.0 && k.fract() == 0.0) else { return Ok(None) };
        let head = format!("π{}({})", lowered(k as usize), shown(parts[0]));
        if k == 0.0 {
            return Err(format!("{head} は弧状連結成分の集合で、群ではありません（個数は {}）", pieces(&s)));
        }
        let g = if k == 1.0 { fundamental(&s)? } else { higher(&s, k as usize)? };
        return done(g.clone(), vec![format!("{head} ≅ {}{}", g.text(), through(&s))]);
    }
    let (r, reduced) = if let Some(r) = t.strip_prefix("{tilde_H}") { (r, true) } else if let Some(r) = t.strip_prefix('H') { (r, false) } else { return Ok(None) };
    let up = r.starts_with('^');
    if !r.starts_with(['_', '^']) {
        return Ok(None);
    }
    let Some((k, r)) = index(r) else { return Ok(None) };
    let Some(inner) = only(r) else { return Ok(None) };
    if page.function(&format!("H_{k}")) || page.function(&format!("H_({k})")) || k == "*" {
        return Ok(None);
    }
    let parts = split(inner, |c| c == ',' || c == ';');
    let Some(mut s) = space(parts[0], page) else { return Ok(None) };
    let (mut coef, mut reduced, mut of) = (Coef::Mod(Int::ZERO), reduced, shown(parts[0]));
    for (i, p) in parts.iter().enumerate().skip(1) {
        if let Some(c) = coefficients(p, page) {
            coef = c;
        } else if let Some(q) = (i == 1).then(|| space(&format!("({})/({p})", parts[0]), page)).flatten() {
            // 相対ホモロジー H_k(X,A) は、X/A の約ホモロジー
            (s, reduced) = (q, true);
            of = format!("{}, {}", shown(parts[0]), shown(p));
        } else {
            return Err(format!("{} の「{}」を、係数の群（ℤ・ℚ・ℤ/nℤ）とも、1 点に縮められる部分とも読めません", shown(t), shown(p)));
        }
    }
    let Some(k) = page.number(k).filter(|k| k.fract() == 0.0) else { return Ok(None) };
    let Some(mut h) = homology(&s) else { return Err(format!("{of} のホモロジー群は、まだ計算できません")) };
    if reduced {
        h[0].free -= 1;
    }
    let g = if k < 0.0 { G::trivial() } else { with(&h, k as usize, &coef, up) };
    let mut notes = vec![format!("{of} の{}整数係数のホモロジー: {}", if reduced { "約" } else { "" }, listed(&h))];
    if up || coef != Coef::Mod(Int::ZERO) {
        notes.push("係数を変えたもの・コホモロジーは、普遍係数定理で求めました".into());
    }
    done(g, notes)
}

/// 図形を、分かりやすい形に縮めて計算したなら、その形
fn through(s: &Space) -> String {
    let to = shape(s);
    if to == *s { String::new() } else { format!("（{} とホモトピー同値）", to.text()) }
}

/// $\ker A/\operatorname{im}B$
fn kernel(t: &str, page: &Page) -> Read<Group> {
    let t = t.replace("((@ker", "(@ker").replace("{Ker}", "@ker").replace("{ker}", "@ker").replace("{Im}", "Im").replace("{im}", "Im");
    let t = bare(&t);
    let [l, r] = split(t, |c| c == '/')[..] else { return Ok(None) };
    let (l, r) = (bare(l), bare(r));
    let Some(a) = l.strip_prefix("@ker") else { return Ok(None) };
    let Some(b) = r.strip_prefix("Im").or_else(|| r.strip_prefix("@im")) else { return Ok(None) };
    let (a, b) = (bare(a), bare(b));
    for m in [a, b] {
        let d = tight(m);
        if (d.starts_with("@diff(") || d.starts_with("{partial}_")) && page.arrow(m).is_none() {
            let k = d.trim_start_matches("@diff(").trim_start_matches("{partial}_").trim_end_matches(')');
            return Err(format!("∂_{k} を決める行がありません。∂_{k} = の後に、整数の行列か 0 を書いた行を足してください"));
        }
    }
    let (Some(x), Some(y)) = (page.arrow(a), page.arrow(b)) else { return Ok(None) };
    let label = |t: &str| tight(t).replace("{partial}_", "∂_").replace("∂_1", "∂₁").replace("∂_2", "∂₂").replace("∂_3", "∂₃").replace("∂_0", "∂₀");
    let g = complex::quotient(&x, &y, [&label(a), &label(b)])?;
    let n = x.cols().or(y.rows()).unwrap_or(0);
    let note = format!("間の群は ℤ{}。rank {} = {}、rank {} = {} なので、自由な部分の階数は {n} − {} − {} = {}", super::groups::raised(n), label(a), x.rank(), label(b), y.rank(), x.rank(), y.rank(), g.free);
    Ok(Some(Group { g: G::Ab(g), notes: vec![note], asked: true }))
}

/// 行の全体が、図形についての言葉 `X は単連結`
fn worded(line: &str, page: &Page) -> Read<Shown> {
    const WORDS: [(&str, &str); 24] = [
        ("単連結", "単連結"),
        ("issimplyconnected", "単連結"),
        ("可縮", "可縮"),
        ("iscontractible", "可縮"),
        ("弧状連結", "連結"),
        ("ispathconnected", "連結"),
        ("ispath-connected", "連結"),
        ("連結", "連結"),
        ("isconnected", "連結"),
        ("コンパクト", "コンパクト"),
        ("iscompact", "コンパクト"),
        ("ハウスドルフ", "ハウスドルフ"),
        ("ハウスドルフ空間", "ハウスドルフ"),
        ("isHausdorff", "ハウスドルフ"),
        ("向き付け可能", "向き"),
        ("向きづけ可能", "向き"),
        ("向き付けできる", "向き"),
        ("isorientable", "向き"),
        ("多様体", "多様体"),
        ("位相多様体", "多様体"),
        ("isamanifold", "多様体"),
        ("isnotcompact", "コンパクトでない"),
        ("isnotconnected", "連結でない"),
        ("isnotsimplyconnected", "単連結でない"),
    ];
    let (head, tail) = match line.split_once('は') {
        Some((h, t)) => (h.trim(), tight(t)),
        None => match line.find(" is").filter(|k| line[..*k].trim().len() == *k) {
            Some(k) => (line[..k].trim(), tight(&line[k..])),
            None => return Ok(None),
        },
    };
    let mut t = tail.as_str();
    for e in ["です", "である", "だ"] {
        t = t.strip_suffix(e).unwrap_or(t);
    }
    let (t, mut not) = ["ではありません", "ではない", "でない"].iter().find_map(|e| t.strip_suffix(e)).map_or((t, false), |r| (r, true));
    let Some(mut what) = WORDS.iter().find(|w| w.0 == t).map(|w| w.1) else { return Ok(None) };
    if let Some(w) = what.strip_suffix("でない") {
        (what, not) = (w, !not);
    }
    let Some(s) = space(head, page) else { return Ok(None) };
    // 数直線・平面の集合の「連結」「コンパクト」は、今までの道が答える
    let own = matches!(what, "単連結" | "可縮" | "向き" | "多様体" | "ハウスドルフ") || drawn(&full(head, page)) || matches!(s, Space::Minus(..) | Space::Product(_)) && what == "連結";
    if !own {
        return Ok(None);
    }
    let x = shown(head);
    let (v, why) = match what {
        "連結" => (Some(pieces(&s) == 1), if pieces(&s) == 1 { "どの 2 点も、中の道で結べます".to_string() } else { format!("連結成分が {} 個あります", pieces(&s)) }),
        "単連結" if pieces(&s) != 1 => (Some(false), format!("連結成分が {} 個あります（単連結は、弧状連結で π₁ が自明なこと）", pieces(&s))),
        "単連結" => {
            let g = fundamental(&s)?;
            // 表示のままの群は、自明かどうかが分からない
            let v = if g.is_trivial() { Some(true) } else if matches!(g, G::Pres(..)) && g.abelianized().is_some_and(|a| a.zero()) { None } else { Some(false) };
            (v, format!("π₁({x}) ≅ {}", g.text()))
        }
        "可縮" => {
            let (v, why) = equivalent(&s, &Space::Points(1));
            (v, if v == Some(true) { "1 点とホモトピー同値です".into() } else { format!("1 点と比べると、{why}") })
        }
        "コンパクト" => match s.traits().compact {
            Some(v) => (Some(v), if v { "閉で有界な図形から、有限回の積・貼り合わせで作れます".into() } else { "閉じていないか、有界でない形と同相です".to_string() }),
            None => (None, format!("{x} がコンパクトかは、書き方から決められません")),
        },
        "ハウスドルフ" => (Some(true), format!("{} は、違う 2 点をいつも交わらない開集合で分けられます", s.text())),
        "多様体" => match s.traits().manifold {
            Some(Some(n)) if s.traits().edge == Some(true) => (Some(true), format!("境界のある {n} 次元の多様体です")),
            Some(Some(n)) => (Some(true), format!("{n} 次元の多様体です")),
            Some(None) => (Some(false), "1 点でつないだ所のまわりは、ユークリッド空間と同じ形ではありません".into()),
            None => (None, format!("{x} が多様体かは、書き方から決められません")),
        },
        _ => {
            // 閉じた連結な n 次元の多様体が向き付け可能なのは、H_n ≅ ℤ のとき
            let n = s.traits().closed_manifold();
            match (n, homology(&s), &s) {
                (_, _, Space::Surface(o, ..)) => (Some(*o), if *o { "向きをそろえて貼れます".into() } else { "メビウスの帯を含みます".into() }),
                (Some(n), Some(h), _) if pieces(&s) == 1 => {
                    let top = h.get(n).cloned().unwrap_or_default();
                    (Some(!top.zero()), format!("H{}({x}) ≅ {}（連結な閉じた {n} 次元の多様体は、これが ℤ のときだけ向き付け可能）", lowered(n), G::Ab(top).text()))
                }
                (_, _, Space::Ball(_) | Space::Open(_)) => (Some(true), "ℝⁿ の向きがそのまま使えます".into()),
                _ => (None, format!("{x} が向き付け可能かは、書き方から決められません")),
            }
        }
    };
    Ok(Some(Shown::truth(v.map(|v| v != not), &why)))
}

/// 名前なら、その右辺
fn full(t: &str, page: &Page) -> String {
    name(bare(t)).and_then(|n| page.named(&n)).unwrap_or_else(|| t.to_string())
}

pub(super) fn read(line: &str, page: &Page) -> Read<Shown> {
    if let Some(s) = super::limits::read(line, page)? {
        return Ok(Some(s));
    }
    if let Some(s) = worded(line, page)? {
        return Ok(Some(s));
    }
    // 図形の名前の行 X=S^1∨S^1（ほかの機能が読まない形だけ）と、名前の無い図形の行
    let whole = |t: &str| (ours(t) && page.shaped(t)).then(|| space(t, page)).flatten();
    let about = |s: &Space, t: &str| -> Shown {
        let to = s.text();
        let head = if to == shown(t) { to } else { format!("{}（{to} と同じ形）", shown(t)) };
        let mut out = Shown::new(if s.loose() { shown(t) } else { head });
        if let Some(h) = homology(s) {
            out = out.note(format!("ホモロジー群: {}", listed(&h)));
        }
        if let Ok(g) = fundamental(s) {
            out = out.note(format!("基本群: {}{}", g.text(), through(s)));
        }
        out
    };
    let Some((l, sign, r)) = sides(line) else {
        if let Some(g) = asked_alone(line, page)? {
            return Ok(Some(g));
        }
        if let (true, Some(s)) = (line.trim_start().starts_with("H_(*)"), only(line.trim_start().trim_start_matches("H_(*)")).and_then(|x| space(x, page))) {
            if let Some(h) = homology(&s) {
                return Ok(Some(Shown::new(format!("{}: {}", shown(line), listed(&h)))));
            }
        }
        return Ok(whole(line).map(|s| about(&s, line)));
    };
    if sign == '=' {
        if let Some(n) = name(l).filter(|n| !page.params.contains_key(n)) {
            if let Some(s) = whole(r) {
                let mut out = about(&s, r);
                out.defines = Some(crate::expand::set_def_name(&n));
                return Ok(Some(out));
            }
            // H_1=ker ∂_1/im ∂_2
            if let Some(g) = kernel(r, page)? {
                let mut out = Shown::new(format!("{} = {} ≅ {}", shown(&n), quotient_text(r), g.g.text()));
                out.notes = g.notes;
                out.defines = Some(crate::expand::set_def_name(&n));
                return Ok(Some(out));
            }
        }
    }
    // 境界の行列の行 ∂_1=⟦…⟧・∂_2=0
    if let Some(k) = tight(l).strip_prefix("{partial}_").filter(|k| sign == '=' && k.chars().all(|c| c.is_ascii_digit())) {
        if let Some(a) = page.arrow(r) {
            let k = lowered(k.parse().unwrap_or(0));
            let mut out = match (a.cols(), a.rows()) {
                (Some(n), Some(m)) => Shown::new(format!("境界の写像 ∂{k}: ℤ{} → ℤ{}（階数 {}）", super::groups::raised(n), super::groups::raised(m), a.rank())),
                _ => Shown::new(format!("境界の写像 ∂{k} = 0")),
            };
            out.defines = Some(tight(l));
            return Ok(Some(out));
        }
    }
    let not = matches!(sign, '≇' | '≄' | '≠');
    let told = |v: Option<bool>, why: &str| Shown::truth(v.map(|v| v != not), why);
    // 図形どうし
    if !matches!(sign, '=' | '≠') && !(settled(l) && settled(r) && (tight(l).starts_with(['ℝ', 'ℂ']) || tight(r).starts_with(['ℝ', 'ℂ'])) && matches!(sign, '≅' | '≇')) {
        let topological = drawn(&full(l, page)) || drawn(&full(r, page)) || matches!(sign, '≃' | '≄') || boxes(l) || boxes(r);
        if topological {
            if let (Some(a), Some(b)) = (space(l, page), space(r, page)) {
                let (v, why) = if matches!(sign, '≅' | '≇') { homeomorphic(&a, &b) } else { equivalent(&a, &b) };
                return Ok(Some(told(v, &why)));
            }
        }
        page.forget();
    }
    // 集合の π₁(A)=[0,1]・π₁(A)=π₁(B) は、今までどおり x 成分への射影の等式
    if !not_a_sign(sign) && (projected(l, page) && (projected(r, page) || !matches!(group(r, page, 0), Ok(Some(_)))) || projected(r, page) && !matches!(group(l, page, 0), Ok(Some(_)))) {
        return Ok(None);
    }
    // 係数を書いていない H^k(M): 平面の集合なら、閉じた形式の道（ド・ラーム）。球面などなら、右辺の ℝ に合わせる
    for (t, o) in [(l, r), (r, l)] {
        if let Some((k, x)) = plain_cohomology(t) {
            if !figured(x, page) {
                return Ok(None);
            }
            if tight(o).starts_with('ℝ') && !tight(o).contains('/') {
                let new = format!("H^({k})({x};ℝ)");
                return read(&if t == l { format!("{new}{sign}{r}") } else { format!("{l}{sign}{new}") }, page);
            }
        }
    }
    // 群どうし
    let left = group(l, page, 0)?;
    let right = group(r, page, 0)?;
    match (left, right) {
        (Some(a), Some(b)) if a.asked || b.asked => {
            // 数との等式 H_1=5 は、群の話ではない
            let (v, why) = same(&a.g, &b.g);
            let mut out = told(v, &why);
            out.notes = a.notes.into_iter().chain(b.notes).chain(out.notes).collect();
            let written = |g: &G, t: &str, asked: bool| if asked { String::new() } else { format!("{} は {}", shown(t), g.text()) };
            for (g, t, k) in [(&a.g, l, a.asked), (&b.g, r, b.asked)] {
                let w = written(g, t, k);
                if v != Some(true) && !w.is_empty() && tight(&g.text()) != tight(&shown(t)) {
                    out.notes.push(w);
                }
            }
            out.notes.dedup();
            Ok(Some(out))
        }
        (Some(a), None) if a.asked => Err(format!("右の「{}」を、群と読めません。ℤ^2・ℤ/2ℤ・ℤ*ℤ・F_2・⟨a, b ∣ aba^{{-1}}b^{{-1}}⟩ のように書いてください（左は {}）", shown(r), a.g.text())),
        (None, Some(b)) if b.asked => Err(format!("左の「{}」を、群と読めません（右は {}）", shown(l), b.g.text())),
        _ => Ok(None),
    }
}

/// 商の行の道（`views/quotient/sheet/shapes.rs`）が前から比べている形か: ℝ・ℂ とその商・$S^1$・$S^2$ の積
fn settled(t: &str) -> bool {
    let t = tight(t);
    t.starts_with(['ℝ', 'ℂ']) && !t.contains('∖') || t.replace("S^(1)", "").replace("S^(2)", "").replace('×', "").is_empty()
}

/// 区間と、区間の積
fn boxes(t: &str) -> bool {
    split(bare(t), |c| c == '×').into_iter().all(interval)
}

fn interval(t: &str) -> bool {
    let t = bare(t);
    t.len() > 2 && t.starts_with(['[', '(']) && t.ends_with([']', ')']) && split(&t[1..t.len() - 1], |c| c == ',').len() == 2 && !t.contains(['×', '/'])
}

fn quotient_text(t: &str) -> String {
    tight(t).replace("@ker", "ker ").replace("Im", "im ").replace("{partial}_", "∂_")
}

/// ≅・≃ の仲間か（等号でないか）
fn not_a_sign(c: char) -> bool {
    !matches!(c, '=' | '≠')
}

/// 図形の記号を使わない集合の $\pi_k(A)$（x 成分などへの射影とも読める）
/// 図形の記号を使って書いた（か、そう決めた名前の）図形か
pub(super) fn figured(t: &str, page: &Page) -> bool {
    let first = split(t, |c| c == ',' || c == ';')[0];
    drawn(&full(first, page))
}

/// 係数を書いていないコホモロジー群 `H^(k)(X)` の、次数と図形
fn plain_cohomology(t: &str) -> Option<(&str, &str)> {
    let (k, r) = bare(t).strip_prefix('H').filter(|r| r.starts_with('^')).and_then(index)?;
    let x = only(r)?;
    (split(x, |c| c == ',' || c == ';').len() == 1).then_some((k, x))
}

fn projected(t: &str, page: &Page) -> bool {
    let Some(inner) = bare(t).strip_prefix("{pi}").and_then(index).and_then(|(_, r)| only(r)) else { return false };
    let first = split(inner, |c| c == ',')[0];
    !drawn(&full(first, page)) && !matches!(space(first, page), Some(Space::Minus(..)))
}

/// 群 1 つだけの行
fn asked_alone(line: &str, page: &Page) -> Read<Shown> {
    // 並べた点・箱の π₁ は、今までどおり x 成分への射影
    if projected(line.trim(), page) || plain_cohomology(line).is_some_and(|(_, x)| !figured(x, page)) {
        return Ok(None);
    }
    // ker A/Im B は、境界の行列 ∂ のときだけ（ほかの名前は、実数の商空間の行のまま）
    let ker = kernel(line, page)?;
    if ker.is_some() && !line.contains("{partial}") {
        return Ok(None);
    }
    let Some(g) = asked(bare(line), page)? else { return Ok(None) };
    let head = if ker.is_some() { quotient_text(line) } else { shown(line) };
    let mut out = Shown::new(format!("{head} ≅ {}", g.g.text()));
    out.notes = g.notes;
    if out.notes.first().is_some_and(|n| *n == out.kind) {
        out.notes.remove(0);
    }
    Ok(Some(out))
}
