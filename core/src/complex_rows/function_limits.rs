//! 関数の列の各点収束・一様収束を言葉で書いた行。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $f_n\text{ は }D\text{ で }g\text{ に各点収束する}$ | $\forall x\in D,\ \lim_{n\to\infty}f_n(x)=g(x)$ |
//! | $f_n\text{ は }D\text{ で }g\text{ に一様収束する}$ | $\lim_{n\to\infty}\sup_{x\in D}\lvert f_n(x)-g(x)\rvert=0$ |
//! | $f_n\to g\text{ は }D\text{ で一様}$・$D\text{ で一様に }f_n\to g$・$f_n\rightrightarrows g\text{ on }D$ | 上の文と同じ（[`arrow`]） |
//! | 行き先 $g$ を書かない | 各点での極限を、$x$ の範囲ごとに求めて $g$ とする（[`pointwise::pieces`]） |
//!
//! $g$ が範囲ごとに違う式なら、範囲ごとの上限を見る。1 点だけの範囲は、各点で収束すれば一様収束に響かない。
//! どちらも決まらなければ、行はそのまま（$g$ のある文は、定義の式の行に直す）

use super::limit_words::{inside, index, value, verdict, Found};
use super::*;
use crate::limits_state::pointwise::{self, Piece};
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

struct Claim {
    /// 項 $f_n(x)$ の文
    term: String,
    n: String,
    x: String,
    /// 範囲の文（書いていなければ ℝ）
    on: String,
    /// 行き先の文
    to: Option<String>,
    uniform: bool,
    converges: bool,
}

/// 「…で…に」の、範囲と行き先
fn places(rest: &str) -> Option<(Option<&str>, Option<&str>)> {
    let rest = rest.trim().trim_end_matches('、').trim();
    let some = |s: &str| !s.trim().is_empty();
    if rest.is_empty() {
        return Some((None, None));
    }
    if let Some(r) = rest.strip_suffix('に') {
        // 「D で g に」「D 上 g に」「D において g に」
        let (d, g) = r.rsplit_once('で').or_else(|| r.rsplit_once("において")).or_else(|| r.rsplit_once('上')).unwrap_or(("", r));
        return some(g).then(|| (Some(d).filter(|d| some(d)), Some(g)));
    }
    let r = rest.strip_suffix('で')?;
    let (g, d) = r.rsplit_once('に').unwrap_or(("", r));
    some(d).then(|| (Some(d), Some(g).filter(|g| some(g))))
}

/// 日本語の文字が残っているか
fn worded(t: &str) -> bool {
    t.chars().any(|c| matches!(c, 'ぁ'..='ヿ' | '一'..='鿿'))
}

/// 範囲の後ろの「で」「上」など
fn bare(d: &str) -> &str {
    let mut d = d.trim();
    while let Some(r) = ["において", "では", "で", "上", "、", ","].iter().find_map(|w| d.strip_suffix(w)) {
        d = r.trim_end();
    }
    d
}

/// 矢印で書いた収束 `@tends((f_n),(g は D で一様))` を「f_n は D で g に一様収束する」の文に。読めない言葉があれば `Some(None)`
fn arrow(line: &str) -> Option<Option<String>> {
    let (inner, mut uniform) = [("@tends((", None), ("@unif((", Some(true))].iter().find_map(|(h, u)| Some((line.trim().strip_prefix(h)?.strip_suffix("))")?, *u)))?;
    // 区間 [0,1) の括弧は合わないので、2 つの間の区切りで分ける
    let (a, b) = inner.split_once("),(")?;
    let modes = [("一様", true), ("uniformly", true), ("各点", false), ("pointwise", false)];
    // 全角の括弧も
    let (a, b) = (a.replace('（', " (").replace('）', ")"), b.replace('（', " (").replace('）', ")"));
    let (a, b) = (a.as_str(), b.as_str());
    let split = |t: &str| modes.iter().find_map(|(w, u)| t.split_once(w).map(|(p, q)| (p.trim().to_string(), q.trim().to_string(), *u)));
    if split(a).is_none() && split(b).is_none() && (uniform.is_none() || !b.contains(" on ") && !worded(b)) {
        return None;
    }
    let mut read = || {
        let (mut term, mut goal, mut on) = (a.trim().to_string(), b.trim().to_string(), String::new());
        if let Some((d, rest, u)) = split(a) {
            // 「D で一様に f_n → g」
            on = bare(&d).to_string();
            term = rest.trim_start_matches(['に', 'で', '、', ',']).trim().to_string();
            uniform = Some(u);
        }
        if let Some((head, tail, u)) = split(b) {
            // 「g は D で一様」「g (D 上一様)」「g uniformly on D」
            // 「(D 上一様)」の閉じ括弧（区間 [0,1) の括弧ではない）
            let extra = tail.matches([')', ']']).count() > tail.matches(['(', '[']).count();
            let closed = tail.strip_suffix(')').filter(|_| extra).map(|t| t.trim().to_string());
            let mut tail = closed.clone().unwrap_or(tail);
            for w in ["する", "収束", "に", "で"] {
                tail = tail.strip_suffix(w).unwrap_or(&tail).trim().to_string();
            }
            let head = bare(&head).to_string();
            let (g, d) = if let Some((g, d)) = head.split_once('は') {
                (g.to_string(), d.to_string())
            } else if closed.is_some() {
                let (g, d) = head.rsplit_once(" (").or_else(|| head.strip_suffix('(').map(|g| (g, "")))?;
                (g.to_string(), d.to_string())
            } else {
                (head, String::new())
            };
            let d = match tail.strip_prefix("on") {
                Some(t) if d.trim().is_empty() => t.trim().to_string(),
                None if tail.is_empty() => d,
                _ => return None,
            };
            if !d.trim().is_empty() && !on.is_empty() {
                return None;
            }
            (goal, on, uniform) = (g.trim().to_string(), if d.trim().is_empty() { on } else { bare(&d).to_string() }, Some(u));
        } else if let Some((g, d)) = b.split_once(" on ") {
            if !on.is_empty() {
                return None;
            }
            (goal, on) = (g.trim().to_string(), d.trim().to_string());
        }
        if term.is_empty() || goal.is_empty() || [&term, &goal, &on].iter().any(|t| worded(t)) {
            return None;
        }
        let place = if on.is_empty() { String::new() } else { format!("{on} で ") };
        Some(format!("{term} は {place}{goal} に{}収束する", if uniform? { "一様" } else { "各点" }))
    };
    Some(read())
}

fn claim(page: &Page, line: &str) -> Option<Claim> {
    let line = line.trim().trim_end_matches('。');
    let (subject, uniform, converges, on, to) = if let Some((head, said)) = line.split_once('は').or_else(|| line.split_once('が')) {
        let said = said.trim();
        let (said, converges) = [("収束しない", false), ("収束する", true), ("収束します", true), ("収束", true)].iter().find_map(|(w, c)| Some((said.strip_suffix(w)?.trim_end(), *c)))?;
        let (rest, uniform) = [("一様に", true), ("一様", true), ("各点で", false), ("各点に", false), ("各点", false)].iter().find_map(|(w, u)| Some((said.strip_suffix(w)?, *u)))?;
        let (mut on, to) = places(rest)?;
        // 「[0,1] で f_n は…」
        let mut subject = head.trim();
        if let Some((d, s)) = subject.rsplit_once('で') {
            if on.is_some() {
                return None;
            }
            (on, subject) = (Some(d), s.trim_start_matches('、').trim());
        }
        (subject, uniform, converges, on, to)
    } else {
        let (at, word, uniform) = [("convergesuniformly", true), ("convergespointwise", false)].iter().find_map(|(w, u)| Some((line.find(w)?, *w, *u)))?;
        let rest = line[at + word.len()..].trim();
        let (to, on) = match rest.rsplit_once("on ") {
            Some((t, d)) => (t, Some(d)),
            None => (rest, None),
        };
        (line[..at].trim(), uniform, true, on, to.trim().strip_prefix("to").filter(|t| !t.trim().is_empty()))
    };
    let subject = subject.strip_prefix("関数列").or_else(|| subject.strip_prefix("関数の列")).unwrap_or(subject).trim();
    let body = inside(subject);
    if body.is_empty() || body.contains(['=', '<', '>', '∀', '∃', '⇒']) {
        return None;
    }
    let n = index(body)?;
    // 名前だけなら、定義の行の変数を付ける
    let bare = body.strip_suffix(&format!("_({n})")).filter(|s| crate::views::set_of_sets::name_of(s).is_some());
    let (term, x) = if bare.is_some() {
        let x = page.lines.iter().find_map(|l| {
            let head = l.split_once('=')?.0.trim();
            let x = head.strip_prefix(body)?.trim().strip_prefix('(')?.strip_suffix(')')?;
            (!x.contains([',', '('])).then(|| x.to_string())
        })?;
        (format!("{body}({x})"), x)
    } else {
        let known = |v: &String| *v != n && !page.taken(v) && !page.taken(&format!("{v}_")) && !crate::expand::is_defined(v) && !v.ends_with('_');
        let mut free = names(body).into_iter().filter(known);
        let x = free.next()?;
        if free.any(|v| v != x) {
            return None;
        }
        (body.to_string(), x)
    };
    let on = on.map_or("ℝ", |d| d.trim().trim_end_matches('上').trim());
    let on = ["区間", "集合", "範囲"].iter().find_map(|w| on.strip_prefix(w)).unwrap_or(on).trim();
    // 名前の付いた範囲は、その行の右辺で
    let on = page.lines.iter().find_map(|l| l.split_once('=').filter(|(head, _)| head.trim() == on)).map_or(on, |(_, r)| r.trim());
    let to = to.map(|g| {
        let g = g.trim().trim_start_matches("関数").trim();
        // 決めた 1 変数の関数 g は g(x)
        let named = crate::views::set_of_sets::name_of(g).and_then(|name| page.function(&name)).is_some_and(|(a, _)| a.len() == 1);
        if named { format!("{g}({x})") } else { g.to_string() }
    });
    Some(Claim { term, n, x, on: on.to_string(), to, uniform, converges })
}

/// 範囲の文を集合に。$x\ge0$・$0\le x<1$ も
fn set(page: &Page, c: &Claim) -> Option<SetE> {
    let over = page.with(&c.on, |t| Ok(crate::parser::parse_set(t, &crate::expand::names()).ok())).ok().flatten();
    if let Some(s) = over.filter(|s| pointwise::on_line(s, page.params)) {
        return Some(s);
    }
    let (mut lo, mut hi) = ((Expr::Neg(Box::new(infinity()?)), true), (infinity()?, true));
    let f = page.with(&c.on, |t| Ok(crate::parser::parse_formula(t, &crate::expand::names()).ok())).ok().flatten()?;
    if let Formula::In(Expr::Var(v), s) = &f {
        return (*v == c.x).then(|| s.clone());
    }
    let Formula::Chain(Chain { exprs, rels, .. }) = &f else { return None };
    for (w, r) in exprs.windows(2).zip(rels) {
        let (a, b, open) = match r {
            Rel::Le => (&w[0], &w[1], false),
            Rel::Lt => (&w[0], &w[1], true),
            Rel::Ge => (&w[1], &w[0], false),
            Rel::Gt => (&w[1], &w[0], true),
            Rel::Eq => return None,
        };
        match (a, b) {
            (Expr::Var(v), b) if *v == c.x && !b.uses_var(v) => hi = (b.clone(), open),
            (a, Expr::Var(v)) if *v == c.x && !a.uses_var(v) => lo = (a.clone(), open),
            _ => return None,
        }
    }
    Some(SetE::Interval { lo: lo.0, hi: hi.0, lo_open: lo.1, hi_open: hi.1 })
}

fn infinity() -> Option<Expr> {
    crate::parser::parse("∞").ok()
}

fn undecided(why: &str) -> String {
    said(format!("真か偽か、この方法では決められません（{why}）"), String::new())
}

/// 範囲の言葉
fn place(p: &Piece, x: &str) -> String {
    let end = |t: &Term| words(&neat(t));
    if let (Some(a), Some(b)) = (&p.lo, &p.hi) {
        if a.0 == b.0 {
            return format!("{x} = {}", end(&a.0));
        }
    }
    let sign = |shut: bool| if shut { "≤" } else { "<" };
    match (&p.lo, &p.hi) {
        (Some(a), Some(b)) => format!("{} {} {x} {} {}", end(&a.0), sign(a.1), sign(b.1), end(&b.0)),
        (Some(a), None) => format!("{x} {} {}", if a.1 { "≥" } else { ">" }, end(&a.0)),
        (None, Some(b)) => format!("{x} {} {}", sign(b.1), end(&b.0)),
        (None, None) => "実数全体".into(),
    }
}

/// $\lim_{n\to\infty}\sup_{x\in S}\lvert f_n-g\rvert$ が 0 か、とその理由
fn closes(page: &Page, c: &Claim, on: &str, g: &str) -> Option<(bool, String)> {
    let sup = format!("@lim({},∞) @sup({}∈{on}) abs({}-({g}))", c.n, c.x, c.term);
    let Some(found) = value(page, &sup) else {
        // 上限の値が書けなくても、差が 0 に近づかない点の列があれば
        let miss = page.with(&sup, |t| Ok(crate::parser::parse_with(t, &crate::expand::names()).ok().and_then(|e| crate::expand::uniform_miss(&e, page.params)))).ok().flatten()?;
        return Some((false, crate::expand::away_text(&c.x, &c.n, &miss)));
    };
    Some(match found {
        Found::Value(v) => {
            let zero = crate::exact::values::real_sign(&neat(&v))? == 0;
            (zero, format!("差の絶対値の上限は、{} → ∞ で {} に近づきます", c.n, words(&neat(&v))))
        }
        Found::Nothing(why) => (false, format!("差の絶対値の上限が 0 に近づきません。{why}")),
    })
}

pub(super) fn read(page: &Page, line: &str) -> Option<String> {
    let unread = || undecided("収束の文の言葉を読めませんでした。「関数列は、範囲で、行き先に一様収束する」の形で書いてください");
    let turned = match arrow(line) {
        Some(None) => return Some(unread()),
        Some(t) => t,
        None => None,
    };
    let line = turned.as_deref().unwrap_or(line);
    if !["一様", "各点", "convergesuniformly", "convergespointwise"].iter().any(|w| line.contains(w)) {
        return None;
    }
    let c = match claim(page, line) {
        None if turned.is_some() => return Some(unread()),
        c => c?,
    };
    // 行き先や範囲に言葉が残っていれば、式の一部として計算しない
    if worded(&c.on) || c.to.as_deref().is_some_and(worded) {
        return Some(unread());
    }
    let on = match set(page, &c) {
        None if turned.is_some() => return Some(unread()),
        s => s?,
    };
    let limit = format!("@lim({},∞) {}", c.n, c.term);
    if let Some(g) = &c.to {
        // 集合の文に直した範囲
        let shown = if c.on.contains(['<', '>', '⦃']) { pointwise::ends(&on, page.params).map(|e| span(&e, true))? } else { c.on.rsplit_once('∈').map_or(c.on.as_str(), |(_, s)| s.trim()).to_string() };
        if c.uniform {
            if let Some((t, why)) = closes(page, &c, &shown, g) {
                return Some(verdict(t == c.converges, why));
            }
            if let Some(why) = misses(page, &c, &on, &limit, g) {
                return Some(verdict(!c.converges, why));
            }
            return c.converges.then(|| format!("@lim({},∞) @sup({}∈{shown}) abs({}-({g}))=0", c.n, c.x, c.term));
        }
        if let Some(why) = misses(page, &c, &on, &limit, g) {
            return Some(verdict(!c.converges, why));
        }
        let stated = format!("@forall({}∈{shown}) {limit}={g}", c.x);
        if c.converges {
            return Some(stated);
        }
        let said = page.with(&stated, |t| Ok(pointwise::answer(t, page.params))).ok().flatten();
        return Some(said.map_or_else(|| undecided("行き先との差が求められませんでした"), |s| verdict(!s.starts_with("成り立つ"), format!("各点での極限と {g} を比べました"))));
    }
    let Some(pieces) = page.with(&limit, |t| Ok(pointwise::pieces(t, &c.x, &on, page.params))).ok().flatten() else {
        let way = if c.uniform { "一様収束" } else { "各点収束" };
        return Some(guessed(page, &c, &on, &limit).unwrap_or_else(|| undecided(&format!("極限の関数が求められませんでした。「0 に{way}する」のように、行き先も書くと決まることがあります"))));
    };
    // 値の無い所があれば、どちらの収束でもない
    if let Some(p) = pieces.iter().find(|p| p.value.is_none()) {
        return Some(verdict(!c.converges, format!("{} では、極限がありません（{}）", place(p, &c.x), p.told)));
    }
    let shown = |v: &Term| words(&neat(v)).replace(pointwise::LETTER, &c.x);
    let whole = {
        // 同じ式の範囲が続くなら、1 つに
        let mut all: Vec<String> = Vec::new();
        let same = pieces.windows(2).all(|w| w[0].value == w[1].value);
        if same {
            all.push(pieces.first()?.value.as_ref().map(&shown)?);
        } else {
            for p in &pieces {
                all.push(format!("{} で {}", place(p, &c.x), shown(p.value.as_ref()?)));
            }
        }
        format!("極限の関数は {}", all.join("、"))
    };
    if !c.uniform {
        return Some(verdict(c.converges, whole));
    }
    let mut why = String::new();
    for p in &pieces {
        let (Some(v), false) = (&p.value, p.is_point()) else { continue };
        let g = text(&neat(v)).replace(pointwise::LETTER, &c.x);
        let Some((zero, said)) = closes(page, &c, &span(&(p.lo.clone(), p.hi.clone()), false), &g) else {
            return Some(undecided(&format!("{whole}。差の絶対値の上限の極限が求められませんでした")));
        };
        if !zero {
            return Some(verdict(!c.converges, format!("{whole}。{said}")));
        }
        why = said;
    }
    Some(verdict(c.converges, if why.is_empty() { whole } else { format!("{whole}。{why}") }))
}

/// 各点での極限が行き先と違う点があれば、その点
fn misses(page: &Page, c: &Claim, on: &SetE, limit: &str, g: &str) -> Option<String> {
    pointwise::samples(on, page.params).iter().find_map(|at| {
        let put = |t: &str| crate::basis::replaced(t, &c.x, &format!("({})", text(at)));
        let here = format!("{} = {}", c.x, words(at));
        match value(page, &put(limit)?)? {
            Found::Nothing(why) => Some(format!("{here} では、極限がありません。{why}")),
            Found::Value(v) => {
                let Found::Value(w) = value(page, &put(g)?)? else { return None };
                let apart = crate::exact::values::real_sign(&neat(&crate::exact::term::sub(v.clone(), w.clone())))? != 0;
                apart.then(|| format!("{here} での極限は {} で、行き先の値 {} と違います", words(&neat(&v)), words(&neat(&w))))
            }
        }
    })
}

/// 範囲ごとの式が出ないとき: 点での極限と、文字のままの極限を行き先の候補にして、確かめられたものだけを使う
fn guessed(page: &Page, c: &Claim, on: &SetE, limit: &str) -> Option<String> {
    let mut goals: Vec<Term> = page.term(limit, &[(c.x.as_str(), Term::Sym(c.x.clone()), Props::REAL)]).ok().map(|t| neat(&t)).into_iter().collect();
    for at in pointwise::samples(on, page.params) {
        // 点での値: x に数を入れた式の極限
        let put = crate::basis::replaced(limit, &c.x, &format!("({})", text(&at)))?;
        match value(page, &put) {
            Some(Found::Value(v)) => goals.push(neat(&v)),
            Some(Found::Nothing(why)) => return Some(verdict(!c.converges, format!("{} = {} では、極限がありません。{why}", c.x, words(&at)))),
            None => {}
        }
    }
    goals.dedup();
    let whole = span(&pointwise::ends(on, page.params)?, true);
    for g in goals {
        let goal = text(&g);
        let named = format!("極限の関数は {}", words(&g));
        let each = || page.with(&format!("@forall({}∈{whole}) {limit}={goal}", c.x), |t| Ok(pointwise::answer(t, page.params))).ok().flatten().is_some_and(|s| s.starts_with("成り立つ"));
        if c.uniform {
            // 一様に近づけば、各点でも近づく。近づかないことは、各点での行き先と分かってから
            match closes(page, c, &whole, &goal) {
                Some((true, why)) => return Some(verdict(c.converges, format!("{named}。{why}"))),
                Some((false, why)) if each() => return Some(verdict(!c.converges, format!("{named}。{why}"))),
                _ => {}
            }
        } else if each() || closes(page, c, &whole, &goal).is_some_and(|v| v.0) {
            return Some(verdict(c.converges, named));
        }
    }
    None
}

/// 区間の文。`shut` でなければ端を除く（端の 1 点は一様収束に響かない）
fn span((lo, hi): &pointwise::Ends, shut: bool) -> String {
    let end = |e: &Option<(Term, bool)>, none: &str| e.as_ref().map_or(none.to_string(), |e| text(&neat(&e.0)));
    if lo.is_none() && hi.is_none() {
        return "ℝ".into();
    }
    let shut = |e: &Option<(Term, bool)>| shut && e.as_ref().is_some_and(|e| e.1);
    format!("{}{},{}{}", if shut(lo) { '[' } else { '(' }, end(lo, "-∞"), end(hi, "∞"), if shut(hi) { ']' } else { ')' })
}
