//! 閉じた形式と完全な形式の行（文書 39 の WF8）。計算は [`crate::forms::closed`]。
//!
//! - 「$\omega$ は閉形式」「$\omega$ は（M の上で）完全形式」「…でない」と、定義のままの $\omega\in\ker d$・$\omega\in\operatorname{im}d$・
//!   $\exists\eta\,(\omega=d\eta)$・$\exists\eta\in\Omega^k(M)\,(\omega=d\eta)$。どれも同じ [`Study`] で答えるので、書き方で答えは変わらない
//! - $H^k_{\mathrm{dR}}(M)$・$\ker(d\colon\Omega^k\to\Omega^{k+1})/\operatorname{im}(d\colon\Omega^{k-1}\to\Omega^k)$ の次元は数なので、[`counted`] が行の文を数に
//!   書き直す（等式・式の中・名前の行でも使える）。`\dim` の無い $H^k_{\mathrm{dR}}(M)$ の行は、次元と、穴ごとの代表の形式
//! - どの範囲の上の話かを、必ず行の下に書く
//! - 図（平面の 1 次の形式だけ）: 穴と、穴を回る道と、つかんで動かせる輪。▶ で輪が左から右へ動き、閉じた形式の積分は、穴をまたいだ所でだけ跳ぶ

use super::forms::{latex, plain, plain_by, words};
use super::{Row, Shaped};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::{Outcome, Report};
use crate::forms::closed::{Closed, Eta, Exact, Study};
use crate::forms::{self, Book, Form};
use crate::scene::{Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Ask {
    Closed,
    Exact,
}

/// 主張 1 つ
#[derive(Debug, Clone)]
struct Said {
    form: String,
    set: Option<String>,
    /// 「閉じているが完全でない」なら 2 つ（何と言っているか・打ち消しか）
    asks: Vec<(Ask, bool)>,
    /// $\ker d_k$・$\Omega^j(M)$ と書いた、ω の次数
    degree: Option<usize>,
    /// ∃η と書いた文字
    bound: Option<String>,
}

fn tight(s: &str) -> String {
    s.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 外側の括弧を外した文
fn bare(s: &str) -> &str {
    let mut s = s.trim();
    while let Some(inner) = s.strip_prefix('(').and_then(|x| x.strip_suffix(')')) {
        let mut depth = 0;
        if inner.chars().any(|c| {
            depth += i32::from(c == '(') - i32::from(c == ')');
            depth < 0
        }) {
            break;
        }
        s = inner.trim();
    }
    s
}

/// 述語「閉形式」「完全形式でない」
fn predicate(word: &str) -> Option<(Ask, bool)> {
    let word = word.trim_end_matches("です").trim_end_matches("である").trim_end_matches('。');
    if matches!(word, "閉じていない" | "閉じていません") {
        return Some((Ask::Closed, true));
    }
    let (word, no) = ["ではない", "でない", "でありません", "ではありません"].iter().find_map(|t| word.strip_suffix(t)).map_or((word, false), |w| (w, true));
    let ask = match word {
        "閉形式" | "閉じた形式" | "閉じている" | "閉じた微分形式" | "閉微分形式" | "閉" => Ask::Closed,
        "完全形式" | "完全な形式" | "完全" | "完全微分形式" | "完全な微分形式" => Ask::Exact,
        _ => return None,
    };
    Some((ask, no))
}

/// 述語の並び「閉じているが完全でない」
fn predicates(words: &str) -> Option<Vec<(Ask, bool)>> {
    if let Some(p) = predicate(words) {
        return Some(vec![p]);
    }
    ["だが", "であるが", "が", "かつ", "で、", "けれど"].iter().find_map(|by| {
        let (a, b) = words.split_once(by)?;
        Some(vec![predicate(a)?, predicate(b.trim_start_matches(['、', ',']))?])
    })
}

/// 「M 上で …」の範囲と残り
fn placed(s: &str) -> Option<(String, String)> {
    ["の上で", "上で", "において", "で"].iter().find_map(|by| {
        let (set, rest) = s.split_once(by)?;
        let set = set.trim();
        let rest = rest.trim_start_matches(['、', ',', ' ']);
        (!set.is_empty() && !rest.is_empty()).then(|| (set.to_string(), rest.to_string()))
    })
}

/// 日本語・英語の文
fn sentence(source: &str) -> Option<Said> {
    let done = |form: &str, set: Option<String>, asks| Some(Said { form: form.trim().to_string(), set, asks, degree: None, bound: None });
    if let Some((left, right)) = source.split_once('は') {
        let words = tight(right);
        let (set, form) = match placed(left) {
            Some((s, f)) => (Some(s), f),
            None => (None, left.to_string()),
        };
        if let Some(asks) = predicates(&words) {
            return done(&form, set, asks);
        }
        // ω は M 上で完全形式
        let (own, rest) = placed(right)?;
        return done(&form, Some(own), predicates(&tight(&rest))?);
    }
    let (left, right) = source.split_once(" is")?;
    let right = right.trim();
    let (no, right) = right.strip_prefix("not").map_or((false, right), |r| (true, r));
    let (ask, rest) = right.strip_prefix("closed").map(|r| (Ask::Closed, r)).or_else(|| right.strip_prefix("exact").map(|r| (Ask::Exact, r)))?;
    let rest = rest.strip_prefix("form").unwrap_or(rest).trim();
    let set = if rest.is_empty() { None } else { Some(rest.strip_prefix("on")?.trim().to_string()) };
    done(left, set, vec![(ask, no)])
}

/// 写像 $d$ の書き方 `d`・`d_1`・`d_(k-1)`・`(d;1;M)`: 元の次数と範囲
fn operator(text: &str) -> Option<(Option<usize>, Option<String>)> {
    let t = bare(text);
    if tight(t) == "d" {
        return Some((None, None));
    }
    if let [d, k, set] = &t.split(';').map(str::trim).collect::<Vec<_>>()[..] {
        return (*d == "d").then(|| Some((Some(k.parse().ok()?), Some(set.to_string()))))?;
    }
    let k = tight(t);
    let k = k.strip_prefix("d_")?;
    Some((Some(bare(k).parse().ok()?), None))
}

/// `@ker d`・`Im d` の頭
fn kernel_or_image(text: &str) -> Option<(Ask, &str)> {
    let t = bare(text);
    let (ask, rest) = t.strip_prefix("@ker").map(|r| (Ask::Closed, r)).or_else(|| t.strip_prefix("Im").map(|r| (Ask::Exact, r)))?;
    Some((ask, rest))
}

/// ω ∈ ker d・ω ∉ im d
fn member(source: &str) -> Option<Said> {
    let (by, no) = if source.contains('∉') { ('∉', true) } else { ('∈', false) };
    let parts = super::split_outside(source, by)?;
    let [form, set] = &parts[..] else { return None };
    let (ask, rest) = kernel_or_image(&set.text)?;
    let (k, place) = operator(rest)?;
    let degree = k.map(|k| if ask == Ask::Exact { k + 1 } else { k });
    Some(Said { form: form.text.clone(), set: place, asks: vec![(ask, no)], degree, bound: None })
}

/// 頭の括弧の組 `(…)` の中と、残り
fn parenthesized(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start();
    let mut depth = 0;
    for (k, c) in s.char_indices() {
        depth += i32::from(matches!(c, '(' | '⦃' | '[')) - i32::from(matches!(c, ')' | '⦄' | ']'));
        if depth == 0 {
            return s.starts_with('(').then(|| (&s[1..k], &s[k + c.len_utf8()..]));
        }
    }
    None
}

/// ∃η (ω = dη)・∃η ∈ Ω^k(M) (ω = dη)・¬∃…
fn existence(source: &str) -> Option<Said> {
    let s = bare(source);
    let (no, s) = s.strip_prefix('¬').map_or((false, s), |r| (true, bare(r)));
    let (head, body) = parenthesized(s.strip_prefix("@exists")?)?;
    let (name, space) = head.split_once('∈').map_or((head.trim(), None), |(a, b)| (a.trim(), Some(b.trim())));
    let (mut degree, mut set, mut body) = (None, None, body);
    if let Some(space) = space {
        let rest = space.strip_prefix("{Omega}")?.trim_start();
        let (k, rest) = parenthesized(rest.strip_prefix('^')?)?;
        degree = Some(k.trim().parse::<usize>().ok()? + 1);
        if let Some((m, _)) = parenthesized(rest) {
            set = Some(m.trim().to_string());
        } else if let Some((m, more)) = parenthesized(body).filter(|(_, more)| !more.trim().is_empty()) {
            // Ω^k(M) の (M) は、∃ の外に書いてある
            set = Some(m.trim().to_string());
            body = more;
        }
    }
    let (l, r) = bare(body).split_once('=').filter(|(_, r)| !r.contains('='))?;
    let own = tight(name);
    let differential = |s: &str| [format!("d{own}"), format!("d({own})")].contains(&tight(bare(s)));
    let form = if differential(r) { l } else if differential(l) { r } else { return None };
    (!own.is_empty()).then(|| Said { form: form.trim().to_string(), set, asks: vec![(Ask::Exact, no)], degree, bound: Some(name.to_string()) })
}

/// 閉形式・完全形式の行か（形は合うが微分形式でない文も、理由を言うために読む）
fn read(source: &str, book: &Book) -> Option<Said> {
    let s = source.trim();
    let hint = s.contains('は') || s.contains(" is") || s.contains("@ker") || s.contains("Im") || s.contains("@exists");
    if !hint || !book.differentiates() {
        return None;
    }
    let formal = |t: &str| book.is_form(t);
    if let Some(said) = sentence(s) {
        // 「閉」「完全」だけの言葉は、微分形式のときだけ
        let sure = tight(s).contains("形式");
        return (sure || formal(&said.form)).then_some(said);
    }
    member(s).or_else(|| existence(s)).filter(|c| formal(&c.form) && c.bound.as_ref().is_none_or(|v| !book.mentions(&c.form, v)))
}

/// この機能の行か（∧・¬ を、論理の式と読ませない）
pub(crate) fn owns(source: &str, lines: &[&str], params: &Params) -> bool {
    read(source, &Book::new(lines.to_vec(), params)).is_some() || space(source, &Book::new(lines.to_vec(), params)).is_some()
}

// ---------------------------------------------------------------------------
// 行の答え
// ---------------------------------------------------------------------------

const HOLDS: &str = "成り立つ（真）";
const FAILS: &str = "成り立たない（偽）";

fn number(v: f64) -> String {
    crate::critical::num_text(v)
}

fn value_text(t: &Term) -> String {
    super::forms::value_words(t)
}

/// 周期の値の文（式のまま出なければ、およその数）
fn period_text(p: &forms::closed::Period) -> String {
    match (&p.value, p.near) {
        (Some(t), _) => value_text(t),
        (None, Some((a, b))) if b.abs() < 1e-9 => format!("約 {}", number(a)),
        (None, Some((a, b))) => format!("約 {} + {}i", number(a), number(b)),
        _ => "（計算できません）".into(),
    }
}

/// $\eta$ の文と LaTeX
fn eta_text(eta: &Eta) -> Option<(String, String)> {
    match eta {
        Eta::Found(v) => Some((plain_by(v, coefficient_text), latex(v, false))),
        Eta::Integral(v, s, _) => {
            let part = |(k, t): &(Vec<forms::Coord>, Term)| {
                let one = vec![(k.clone(), Term::one())];
                let (b, bl) = if k.is_empty() { (String::new(), String::new()) } else { (format!(" {}", plain(&one, false)), format!(r"\,{}", latex(&one, false))) };
                (format!("(∫₀¹ {} d{s}){b}", coefficient_text(t)), format!(r"\left(\int_0^1 {}\,d{s}\right){bl}", super::forms::coefficient(t)))
            };
            let all: Vec<(String, String)> = v.iter().map(part).collect();
            let join = |f: fn(&(String, String)) -> &String, by: &str| all.iter().map(|x| f(x).as_str()).collect::<Vec<_>>().join(by);
            Some((join(|x| &x.0, " + "), join(|x| &x.1, "+")))
        }
        Eta::Exists(_) => None,
    }
}

/// 述語 1 つの、本当か（決められなければ None）と理由
fn judged(study: &Study, ask: Ask, eta: &str) -> (Option<bool>, String) {
    let not_closed = || {
        let Closed::No { shown, at, part, value } = &study.closed else { return String::new() };
        let where_ = if at.is_empty() { String::new() } else { format!("（{at} で、{} の係数が {}）", super::forms::basis(part, "∧"), number(*value)) };
        let d = plain(shown, false);
        if d.chars().count() > 60 { format!("dω が 0 でない{where_}") } else { format!("dω = {d}{where_}") }
    };
    match ask {
        Ask::Closed => match &study.closed {
            Closed::Yes => (Some(true), "dω = 0".into()),
            Closed::No { .. } => (Some(false), not_closed()),
            Closed::Unknown => (None, "dω が 0 かを、式のまま決められません".into()),
        },
        Ask::Exact => match &study.exact {
            Exact::Yes(e) => {
                let why = match (eta_text(e), e) {
                    (Some((t, _)), Eta::Found(_)) if t.chars().count() <= 90 => format!("{eta} = {t} なら d{eta} = ω"),
                    (Some((t, _)), _) if t.chars().count() <= 90 => format!("{eta} = {t}"),
                    (Some(_), _) => format!("ω = d{eta} となる {eta} が書けます（右下の式）"),
                    _ => format!("ω = d{eta} となる {eta} があります"),
                };
                (Some(true), why)
            }
            Exact::NotClosed => (Some(false), format!("閉じていないので、完全でもありません。{}", not_closed())),
            Exact::Periods => {
                let p = study.periods.iter().find(|p| p.value.as_ref().is_some_and(|t| !t.is_zero()));
                (Some(false), p.map_or(String::new(), |p| format!("閉じていますが、{} を回る積分が {} で、0 でない", around(p), period_text(p))))
            }
            Exact::Unknown(why) => (None, why.clone()),
        },
    }
}

fn around(p: &forms::closed::Period) -> String {
    let gap = if p.hole.is_ascii() || p.hole.ends_with(|c: char| c.is_ascii()) { " " } else { "" };
    format!("{}{gap}のまわりの{}", p.hole, p.path)
}

/// 係数の文。関数の入った分数は、どこまでが分子か分かるように括弧の付く道で
fn coefficient_text(t: &Term) -> String {
    let tex = super::forms::coefficient(t);
    spaced(&if ["ln", "arctan", "sin", "cos", "tan"].iter().any(|w| tex.contains(&format!(r"\{w}"))) { words(&tex) } else { super::forms::term_words(t) })
}

/// 係数の文字と、すぐ後ろの ln・arctan などの間を空ける（xarctan → x arctan）
pub(crate) fn spaced(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let word = ["arctan", "arcsin", "arccos", "ln", "sin", "cos", "tan", "exp", "erf"].iter().find(|w| rest.starts_with(**w));
        if let Some(more) = rest.strip_prefix(" (").filter(|_| ["ln", "arctan", "arcsin", "arccos", "sin", "cos", "tan", "exp", "erf"].iter().any(|w| out.ends_with(w))) {
            out.push('(');
            rest = more;
            continue;
        }
        let after = out.chars().last().is_some_and(|c| c.is_alphanumeric() || c == ')');
        if let Some(w) = word {
            if after {
                out.push(' ');
            }
            out.push_str(w);
            rest = &rest[w.len()..];
            continue;
        }
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

/// 式の下の注: 範囲・確かめ方・η の決まらない分・穴ごとの積分
fn remarks(study: &Study, asks: &[(Ask, bool)], eta: &str) -> Vec<String> {
    let mut out = vec![format!("範囲: {}", study.place)];
    if !asks.iter().any(|a| a.0 == Ask::Exact) {
        return out;
    }
    if !study.periods.is_empty() {
        let list: Vec<String> = study.periods.iter().take(6).map(|p| format!("{} → {}", around(p), period_text(p))).collect();
        let more = if study.periods.len() > 6 { format!("、ほか {} 個", study.periods.len() - 6) } else { String::new() };
        let turn = if study.degree == 1 { "反時計回り" } else { "外向き" };
        out.push(format!("穴を回る積分（{turn}）: {}{more}", list.join("、")));
    }
    match &study.exact {
        Exact::Yes(e) => {
            let free = match study.degree {
                1 => format!("{eta} は、定数を足した分だけ決まりません"),
                k => format!("{eta} は、dζ（ζ は {} 次の形式）を足した分だけ決まりません", k - 2),
            };
            let how = match e {
                Eta::Found(_) => format!("もう一度微分して ω に戻ることと、範囲のどの点でも {eta} が決まることを、式のまま確かめました"),
                Eta::Integral(_, _, false) => format!("{eta} は、範囲の 1 点から放射状に積分した形（積分のまま。穴の無い範囲で dω = 0 なので、微分すると ω に戻ります。ポアンカレの補題）"),
                Eta::Integral(..) => format!("{eta} は、範囲の 1 点から放射状に積分した形（積分のまま。dω = 0 から、微分すると ω に戻ることを式のまま確かめました）"),
                Eta::Exists(why) => why.clone(),
            };
            out.push(format!("{how}。{free}"));
        }
        Exact::Periods => out.push(match study.degree {
            1 => "ω = dη なら、閉じた道の上の積分はどれも 0（始めと終わりが同じ点）なので、完全ではありません".into(),
            _ => "ω = dη なら、縁の無い面の上の積分はどれも 0（ストークスの定理）なので、完全ではありません".to_string(),
        }),
        Exact::Unknown(_) => out.push("η が見つからないだけでは、完全でないとは言えません".into()),
        Exact::NotClosed => out.push("d(dη) = 0 なので、完全な形式はどれも閉じています".into()),
    }
    out
}

/// 主張の行の答え: 種類の文と、式の下の注
fn answer(said: &Said, study: &Study, when: &str) -> (String, Vec<String>) {
    let eta = said.bound.as_deref().map_or("η".to_string(), |v| crate::expand::screen_name(&super::unwritten(v)));
    let mut truth = Some(true);
    let mut why = Vec::new();
    for (ask, no) in &said.asks {
        let (t, reason) = judged(study, *ask, &eta);
        truth = match (truth, t.map(|t| t != *no)) {
            (Some(false), _) | (_, Some(false)) => Some(false),
            (Some(true), Some(true)) => Some(true),
            _ => None,
        };
        why.push(reason);
    }
    let now = if study.now { when } else { "" };
    let kind = match truth {
        Some(t) => format!("{}。{}{now}", if t { HOLDS } else { FAILS }, why.join("。")),
        None => format!("決められません。{}{now}", why.join("。")),
    };
    (kind, remarks(study, &said.asks, &eta))
}

/// 形式を読んで、調べる。次数だけで答えが決まれば Err(種類の文)
fn studied(said: &Said, book: &Book) -> Result<Result<(Form, Study), String>, String> {
    if !book.is_form(&said.form) {
        return Err(format!("{} を、微分形式として読めません（1 次以上の微分形式か、その名前を書いてください）", words(&said.form)));
    }
    let f = book.read(&said.form)?;
    if let Some(k) = said.degree.filter(|k| *k != f.degree) {
        let no = said.asks[0].1;
        return Ok(Err(format!("{}。左は {} 次の形式、右は {k} 次の形式の集まりです", if no { HOLDS } else { FAILS }, f.degree)));
    }
    let deep = said.asks.iter().any(|a| a.0 == Ask::Exact);
    let study = book.study(&f, said.set.as_deref(), deep)?;
    Ok(Ok((f, study)))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let book = Book::new(lines.clone(), row.params);
    if let Some(s) = space(row.source, &book) {
        forms::note_names(row.source, &lines, row.params);
        return s.answer(&book).map(|(kind, notes)| Shaped::Scene(Scene { notes, ..Scene::new(kind) }));
    }
    let Some(said) = read(row.source, &book) else { return Ok(Shaped::No) };
    for text in [Some(&said.form), said.set.as_ref()].into_iter().flatten() {
        forms::note_names(text, &lines, row.params);
    }
    let (f, study) = match studied(&said, &book)? {
        Ok(s) => s,
        Err(kind) => return Ok(Shaped::Scene(Scene::new(kind))),
    };
    let used = format!("{} {}", said.form, said.set.as_deref().unwrap_or(""));
    let (kind, notes) = answer(&said, &study, &book.when(&used));
    let mut scene = Scene { notes, ..Scene::new(kind) };
    if said.asks.iter().any(|a| a.0 == Ask::Exact) {
        picture(row, &book, &f, &study, &mut scene);
    }
    Ok(Shaped::Scene(scene))
}

/// 右下の式: 見つかった η
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    let defs = crate::expand::current_defs();
    let book = Book::new(defs.views.lines(), params);
    let below = || Some(Report::new(Outcome::NotFound("答えは式の下に書きました".into())));
    if space(source, &book).is_some() {
        return below();
    }
    let said = read(source, &book)?;
    if !said.asks.iter().any(|a| a.0 == Ask::Exact) {
        return below();
    }
    let Ok(Ok((_, study))) = studied(&said, &book) else { return below() };
    let Exact::Yes(e) = &study.exact else { return below() };
    let Some((_, tex)) = eta_text(e) else { return below() };
    let name = said.bound.as_deref().map_or(r"\eta".to_string(), |v| crate::exact::boolean::name_latex(&super::unwritten(v)));
    let shown = format!("{name}={tex}");
    let mut rep = Report::new(Outcome::Found(Term::Sym(shown.clone())));
    rep.input_latex = shown.clone();
    rep.latex = shown;
    rep.rules = vec!["ω = dη: 座標を 1 つずつ積分し、もう一度微分して確かめる"];
    Some(rep)
}

// ---------------------------------------------------------------------------
// H^k_dR(M)
// ---------------------------------------------------------------------------

/// 次元を数える空間
#[derive(Debug, Clone)]
struct Space {
    degree: usize,
    set: String,
    /// 右辺の $\mathbb R^m$ の m（`≅`・`=`）
    equals: Option<usize>,
}

/// 文の頭の `H_(d R)^(k)(M)`・`(@ker (d;k;M)/Im (d;k-1;M))` と、残り。`counting` は `\dim` の後ろか
fn head<'t>(text: &'t str, counting: bool, book: &Book) -> Option<Result<(usize, String, &'t str), String>> {
    let s = text.trim_start();
    if let Some(rest) = s.strip_prefix('H') {
        if book.has_name("H") {
            return None;
        }
        let (mut marked, mut degree, mut rest) = (false, None, rest);
        for _ in 0..2 {
            if let Some(r) = rest.trim_start().strip_prefix('_') {
                let (sub, r) = parenthesized(r)?;
                if !matches!(tight(sub).as_str(), "dR" | "DR") {
                    return None;
                }
                (marked, rest) = (true, r);
            } else if let Some(r) = rest.trim_start().strip_prefix('^') {
                let (k, r) = parenthesized(r)?;
                degree = Some(k.trim().to_string());
                rest = r;
            }
        }
        if !marked && !counting {
            return None;
        }
        let (set, rest) = parenthesized(rest)?;
        let k = degree?;
        let value = k.parse::<usize>().ok().or_else(|| book.count_of(&k));
        return Some(match value {
            Some(k) => Ok((k, set.trim().to_string(), rest)),
            None => Err(format!("H^k の次数 {} が、0 以上の整数に決まりません", words(&k))),
        });
    }
    // ker d / im d。括弧の無い \dim\ker(d: …)/im(d: …) も、写像の範囲が書いてあれば商
    let (inner, rest) = match s.strip_prefix("@ker") {
        Some(r) if counting => {
            let (_, more) = parenthesized(r).filter(|p| p.0.contains("d;"))?;
            let (_, rest) = parenthesized(more.trim_start().strip_prefix('/')?.trim_start().strip_prefix("Im")?)?;
            (&s[..s.len() - rest.len()], rest)
        }
        _ => parenthesized(s)?,
    };
    let parts = super::split_outside(bare(inner), '/')?;
    let [a, b] = &parts[..] else { return None };
    let ((Ask::Closed, x), (Ask::Exact, y)) = (kernel_or_image(&a.text)?, kernel_or_image(&b.text)?) else { return None };
    let ((k, m), (j, n)) = (operator(x)?, operator(y)?);
    let named = [x, y].iter().any(|t| tight(bare(t)).starts_with("d_") && book.has_name(&super::unwritten(bare(t))));
    if named || !book.differentiates() {
        return None;
    }
    let (Some(k), Some(set)) = (k, m.clone().or(n.clone())) else {
        return Some(Err(r"どの範囲の、何次の形式かが決まりません（\ker(d:\Omega^1(M)\to\Omega^2(M))/\operatorname{im}(d:\Omega^0(M)\to\Omega^1(M)) か、H^1_{dR}(M) と書いてください）".into()));
    };
    if j.is_some_and(|j| j + 1 != k) || k == 0 && j.is_some() || m.zip(n).is_some_and(|(m, n)| tight(&m) != tight(&n)) {
        return Some(Err("im d が ker d の中に入っていません（ker は Ω^k、im は Ω^{k−1} の上の d で、同じ範囲にしてください）".into()));
    }
    Some(Ok((k, set, rest)))
}

/// `\dim` の付いた空間を、次元の数に（無ければ None）
pub(crate) fn counted(source: &str, book: &Book) -> Result<Option<String>, String> {
    if !source.contains("@dim") || !(source.contains('H') || source.contains("@ker")) {
        return Ok(None);
    }
    let mut out = String::new();
    let mut rest = source;
    let mut changed = false;
    while let Some(k) = rest.find("@dim") {
        let after = &rest[k + "@dim".len()..];
        // \dim(H^1(M)) の括弧も
        let (text, tail) = match parenthesized(after) {
            Some((inner, tail)) if head(inner, true, book).is_some_and(|h| h.as_ref().map_or(true, |h| h.2.trim().is_empty())) => (inner, Some(tail)),
            _ => (after, None),
        };
        let Some(found) = head(text, true, book) else {
            out.push_str(&rest[..k + "@dim".len()]);
            rest = after;
            continue;
        };
        let (degree, set, more) = found?;
        let c = book.cohomology(&set, degree)?;
        crate::expand::add_note(&c.note());
        // 行の全体が次元 1 つなら、種類の文も
        if out.trim().is_empty() && rest[..k].trim().is_empty() && tail.unwrap_or(more).trim().is_empty() {
            crate::expand::set_kind(format!("dim = {}（高さがこの値の平面）", c.dims));
        }
        out.push_str(&rest[..k]);
        out.push_str(&format!("({})", c.dims));
        rest = tail.unwrap_or(more);
        changed = true;
    }
    out.push_str(rest);
    Ok(changed.then_some(out))
}

/// `\dim` の無い行 $H^1_{\mathrm{dR}}(M)$・$H^1_{\mathrm{dR}}(M)\cong\mathbb R^2$
fn space(source: &str, book: &Book) -> Option<Result<Space, String>> {
    let s = source.trim();
    if !s.starts_with(['H', '(', '@']) || s.starts_with('@') && !s.starts_with("@ker") {
        return None;
    }
    // 括弧の無い ker d/im d
    let wrapped = if s.starts_with("@ker") { format!("({s})") } else { String::new() };
    let (found, right) = match s.split_once(['≅', '≃', '=']) {
        Some((l, r)) => (if wrapped.is_empty() { head(l, false, book)? } else { return None }, Some(tight(r))),
        None => (head(if wrapped.is_empty() { s } else { &wrapped }, false, book)?, None),
    };
    let (degree, set, rest) = match found {
        Ok(f) => f,
        Err(e) => return Some(Err(e)),
    };
    if !rest.trim().is_empty() {
        return None;
    }
    let equals = match right.as_deref() {
        None => None,
        Some("0" | "⦃0⦄") => Some(0),
        Some("ℝ") => Some(1),
        Some(r) => Some(bare(r.strip_prefix("ℝ^")?).parse().ok()?),
    };
    Some(Ok(Space { degree, set, equals }))
}

trait Answers {
    fn answer(self, book: &Book) -> Result<(String, Vec<String>), String>;
}

impl Answers for Result<Space, String> {
    fn answer(self, book: &Book) -> Result<(String, Vec<String>), String> {
        let s = self?;
        let c = book.cohomology(&s.set, s.degree)?;
        let up = |k: usize| k.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - '0' as usize).unwrap_or(c)).collect::<String>();
        let name = format!("H{}_dR", up(s.degree));
        let size = if c.dims == 0 { "{0}".to_string() } else if c.dims == 1 { "ℝ".into() } else { format!("ℝ{}", up(c.dims)) };
        let kind = match s.equals {
            None => format!("{name} ≅ {size}（{} 次元）", c.dims),
            Some(m) => format!("{}。{name} は {} 次元", if m == c.dims { HOLDS } else { FAILS }, c.dims),
        };
        let mut notes = vec![c.note()];
        if !c.basis.is_empty() {
            let list: Vec<String> = c.basis.iter().take(4).map(|(h, w)| format!("{h}: {}", plain(w, false))).collect();
            notes.push(format!("穴ごとの代表（その穴を 1 周する積分だけが 0 でない形式）: {}{}", list.join("、"), if c.basis.len() > 4 { "、…" } else { "" }));
        }
        Ok((kind, notes))
    }
}

// ---------------------------------------------------------------------------
// 図
// ---------------------------------------------------------------------------

/// 輪 1 周の点の数
const ROUND: usize = 96;
const TAU: f64 = std::f64::consts::TAU;

fn ring(c: [f64; 2], r: f64) -> impl Iterator<Item = [f64; 2]> {
    (0..=ROUND).map(move |k| {
        let t = TAU * k as f64 / ROUND as f64;
        [c[0] + r * t.cos(), c[1] + r * t.sin()]
    })
}

/// 平面の 1 次の形式の、輪の上の積分（数値）。輪の上で決まらない点があれば None
struct Along {
    parts: Vec<(usize, crate::eval::Program)>,
}

impl Along {
    fn new(f: &Form, book: &Book) -> Option<Along> {
        let names = ["x", "y"].map(String::from);
        let parts = f.terms.iter().map(|(k, c)| Some((k.first()?.axis().filter(|a| *a < 2)?, book.program(c, &names)?))).collect::<Option<Vec<_>>>()?;
        Some(Along { parts })
    }

    fn around(&self, c: [f64; 2], r: f64) -> Option<f64> {
        const N: usize = 720;
        let turn: Vec<(f64, f64)> = (0..N).map(|k| (TAU * (k as f64 + 0.37) / N as f64).sin_cos()).collect();
        let xs: Vec<f64> = turn.iter().map(|t| c[0] + r * t.1).collect();
        let ys: Vec<f64> = turn.iter().map(|t| c[1] + r * t.0).collect();
        let mut total = 0.0;
        for (axis, p) in &self.parts {
            let mut out = vec![0.0; N];
            p.eval_batch_real(&[&xs, &ys], &mut out);
            total += out.iter().zip(&turn).map(|(v, t)| v * if *axis == 0 { -r * t.0 } else { r * t.1 }).sum::<f64>();
        }
        let v = total * TAU / N as f64;
        v.is_finite().then_some(v)
    }
}

/// 平面の 1 次の形式の図
fn picture(row: &Row, book: &Book, f: &Form, study: &Study, scene: &mut Scene) {
    if !row.draw || f.degree != 1 || study.names != ["x", "y"] {
        return;
    }
    let Some(along) = Along::new(f, book) else { return };
    let v = row.view;
    let size = (v[1] - v[0]).min(v[3] - v[2]);
    let place = |p: [f64; 2]| row.place(&[p[0], p[1], 0.0]);
    let holes: Vec<([f64; 2], f64, String)> = study.periods.iter().filter_map(|p| p.circle.map(|(c, r)| (c, r, period_text(p)))).collect();
    let own = holes.iter().map(|h| h.1 * 0.75).fold(size * 0.08, f64::min);
    let r = row.settings.number("loopr", (own * 100.0).round() / 100.0).abs().max(size * 1e-3);
    // いちばん左の穴の、少し左から
    let left = holes.iter().map(|h| h.0).min_by(|a, b| a[0].total_cmp(&b[0]));
    let start = left.map_or([-1.5 * r, 0.0], |h| [h[0] - 1.6 * r, h[1]]);
    let c = [row.settings.number("loopx", start[0]), row.settings.number("loopy", start[1])];
    // 閉じた形式の積分は、囲んだ穴の周期の和（式のまま）
    let exact = matches!(study.closed, Closed::Yes) && (study.periods.iter().all(|p| p.value.is_some() && p.circle.is_some())) && !matches!(study.exact, Exact::Unknown(_));
    let told = |c: [f64; 2]| -> String {
        let near = along.around(c, r);
        let on = holes.iter().any(|h| ((h.0[0] - c[0]).hypot(h.0[1] - c[1]) - r).abs() < r * 0.01);
        if on || near.is_none() {
            return "輪が穴の上を通るので、積分は決まりません".into();
        }
        let near = near.unwrap_or(f64::NAN);
        if exact {
            let inside: Vec<&forms::closed::Period> = study.periods.iter().filter(|p| p.circle.is_some_and(|(h, _)| (h[0] - c[0]).hypot(h[1] - c[1]) < r)).collect();
            let sum = crate::exact::vanish::simple(&crate::exact::term::add(inside.iter().filter_map(|p| p.value.clone()).collect()), &Default::default());
            // 円板を抜いた穴を輪が横切っているときは、数値と合わない
            if book.near(&sum).is_some_and(|s| (s - near).abs() < 1e-6 * (1.0 + near.abs())) {
                let what = if study.periods.is_empty() { String::new() } else if inside.is_empty() { "（穴を囲んでいない）".into() } else { format!("（囲んだ穴: {}）", inside.iter().map(|p| p.hole.clone()).collect::<Vec<_>>().join("、")) };
                return format!("輪を回る積分 = {}{what}", value_text(&sum));
            }
        }
        format!("輪を回る積分 ≈ {}", number((near * 1e4).round() / 1e4))
    };
    // 穴と、穴を回る道
    if !holes.is_empty() {
        let mut path: Vec<P3> = Vec::new();
        for (h, r, text) in &holes {
            path.extend(ring(*h, *r).map(place));
            path.push(BREAK);
            tip(&mut path, *h, *r, size * 0.02, &place);
            scene.labels.push(Label { at: place([h[0], h[1] + r + size * 0.035]), text: text.clone(), role: Role::Aux });
        }
        scene.lines.push(Layer::new(Role::Aux, &path).named("穴を回る道"));
        scene.points.push(Layer::new(Role::Open, &holes.iter().map(|h| place(h.0)).collect::<Vec<_>>()).named("穴"));
    }
    // つかめる輪
    let one = |c: [f64; 2]| {
        let mut p: Vec<P3> = ring(c, r).map(place).collect();
        p.push(BREAK);
        tip(&mut p, c, r, size * 0.028, &place);
        p
    };
    let target = scene.lines.len();
    scene.lines.push(Layer::new(Role::Main, &one(c)).named("輪"));
    scene.handles.push(InputPoint { at: place(c), write: [Write::Setting("loopx".into()), Write::Setting("loopy".into()), Write::None], within: None });
    scene.handles.push(InputPoint { at: place([c[0] + r, c[1]]), write: [Write::Slide { key: "loopr".into(), value: r, slope: [1.0, 0.0, 0.0], range: (size * 0.01, size), around: false }, Write::None, Write::None], within: None });
    // ▶: 穴の左から右へ（穴が無ければ、輪の幅の何倍か）
    const STEPS: usize = 81;
    let middle = 0.5 * (v[0] + v[1]);
    let ends = holes.iter().fold([middle - 2.5 * r, middle + 2.5 * r], |e, h| [e[0].min(h.0[0] - 2.2 * r), e[1].max(h.0[0] + 2.2 * r)]);
    let (from, to) = (ends[0].min(c[0]), ends[1].max(c[0]));
    if to > from {
        let mut xs: Vec<f64> = (0..STEPS).map(|k| from + (to - from) * k as f64 / (STEPS - 1) as f64).collect();
        let at = (0..STEPS).min_by(|a, b| (xs[*a] - c[0]).abs().total_cmp(&(xs[*b] - c[0]).abs())).unwrap_or(0);
        xs[at] = c[0];
        let data: Vec<f64> = xs.iter().flat_map(|x| one([*x, c[1]])).flatten().collect();
        let texts = xs.iter().map(|x| told([*x, c[1]])).collect();
        scene.frames = Some(Frames { name: "輪の x".into(), times: xs, at, tracks: vec![Track { target: Target::Lines(target), part: Part::All, data }], texts });
    }
}

/// 反時計回りの矢じり（輪の上と下の 2 か所）
fn tip(out: &mut Vec<P3>, c: [f64; 2], r: f64, size: f64, place: &dyn Fn([f64; 2]) -> P3) {
    let size = size.min(r * 0.6);
    for t in [TAU / 4.0, 3.0 * TAU / 4.0] {
        let (s, k) = t.sin_cos();
        let (at, forward, side) = ([c[0] + r * k, c[1] + r * s], [-s, k], [k, s]);
        let back = |w: f64| [at[0] - size * forward[0] + w * size * 0.6 * side[0], at[1] - size * forward[1] + w * size * 0.6 * side[1]];
        out.extend([back(1.0), at, back(-1.0)].map(place));
        out.push(BREAK);
    }
}
