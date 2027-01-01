//! 不定積分 $\int f\,dx$ を、定義どおりの**関数の集合** $\{F:D\to\mathbb R\mid F'=f\}$ として読む。
//!
//! | ファイル | 中身 |
//! |---|---|
//! | [`read`] | 書き方をそろえる: $\int f\,dx$・$\{F\mid F'=f\}$・$\int_a^xf(t)\,dt+C$・$\int P\,dx+Q\,dy$ |
//! | [`domain`] | 中身の定義域が、いくつの区間に分かれるか（積分定数は区間ごとに 1 つ） |
//! | [`named`] | $F(x)=\int f\,dx$ と名前を付けたもの。条件の行 $F(0)=1$ で定数を決める |
//! | [`claims`] | 等式 $\int f\,dx=F+C$・$\{F\mid F'=f\}=\int f\,dx$・$x^2\in\int2x\,dx$ の真偽 |
//! | [`formal`] | 決めていない関数の等式 $\int F'(x)\,dx=F(x)+C$・部分積分 |
//! | [`figure`] | 曲線の族と、向きの場 |
//!
//! 入口は [`open`]（定義の行と、これから読む行を書き直す。[`crate::generic::install`] が、ほかの読みより先に呼ぶ）。行の答えはそこで決めて
//! [`MEMORY`] に置き、図（[`row`]）・右下の式（[`report`]）・値（[`undecided`]）が、同じ答えを見る。だから、式と数が食い違わない。
//!
//! 定義の行 $F(x)=\int f\,dx$ は、原始関数の 1 つの式 $F(x)=P(x)+c$ にして渡す（$c$ は、条件で決まった値。決まっていなければ、図のための 0）。
//! 決まっていない $c$ が答えに残る行は、数を答えずに「$C$ による」と言う。

mod claims;
mod domain;
mod figure;
mod formal;
mod held;
mod named;
mod parts;
mod read;

use std::cell::{Cell, RefCell};

use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::{Outcome, Report};
use crate::generic::Scan;
use crate::parser::Rel;
use crate::scene::Scene;
use crate::views::{Row, Shaped};
use domain::Domain;
use named::{Constant, Solved};
pub(crate) use named::tex;
use read::{Ctx, Other, Shape, Side};

/// 曲線の族 1 つ
#[derive(Debug, Clone)]
pub(self) struct Curves {
    name: Option<String>,
    var: String,
    body: String,
    base: named::Base,
    /// 定数の式（決まっていない分は文字のまま。[`Curves::constant_at`] が区間ごとの値にする）。名前の無い行は空
    raw: Vec<Term>,
    /// 太い線の C に足す数の文
    shift: Option<String>,
}

impl Curves {
    /// 点 `x` の入る区間の定数（決まっていなければ None）
    fn constant_at(&self, x: f64) -> Option<Term> {
        if self.raw.is_empty() {
            return None;
        }
        let t = match &self.base.domain {
            Some(Domain::Spans(v)) if v.len() > 1 => self.raw.get(v.iter().position(|s| domain::ends(s).is_some_and(|(a, b)| a <= x && x <= b))?)?.clone(),
            Some(Domain::Periodic(v)) => {
                let steps = v.iter().zip(self.raw.iter().skip(1)).filter_map(|((b, p), c)| {
                    let n = ((x - domain::near(b)?) / domain::near(p)?).floor() as i64;
                    Some(crate::exact::term::mul(vec![Term::int(n), c.clone()]))
                });
                crate::exact::commands::expand(&crate::exact::term::add(self.raw.first().cloned().into_iter().chain(steps).collect()))
            }
            _ => self.raw.first()?.clone(),
        };
        named::symbols_in(&t).is_empty().then_some(t)
    }

    /// 区間ごとの定数（無限個に分かれるときは 1 つも返さない）
    fn constants(&self) -> Vec<Option<Term>> {
        match &self.base.domain {
            Some(Domain::Spans(v)) => v.iter().map(|s| domain::ends(s).and_then(|(a, b)| self.constant_at(if a.is_finite() && b.is_finite() { (a + b) / 2.0 } else if a.is_finite() { a + 1.0 } else if b.is_finite() { b - 1.0 } else { 0.0 }))).collect(),
            Some(Domain::Periodic(_)) => Vec::new(),
            None => vec![self.constant_at(0.0)],
        }
    }
}

#[derive(Debug, Clone)]
enum Action {
    /// 1 変数の不定積分: 曲線の族
    Curves(Box<Curves>),
    /// 座標が 2 つ以上: 今までの面・塗り分け（$C=0$ の 1 つ）。右下の式と、図の下の注
    Surface { latex: Option<String>, name: Option<String>, note: String },
    /// 答えの文だけの行。`latex` は右下の式
    Told { kind: String, latex: Option<String> },
    /// 等式・∈ の真偽
    Claim { var: String, body: String, right: claims::Right, denied: bool },
    /// 図は今までの道で、注だけ足す
    Note,
    Refused(String),
}

struct Kept {
    row: String,
    action: Action,
    notes: Vec<String>,
    /// 使った定義の名前と、使った行の文（スライダーを数えるため）
    names: Vec<String>,
    texts: Vec<String>,
}

thread_local! {
    static MEMORY: RefCell<Option<Kept>> = const { RefCell::new(None) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

/// 自分の計算の中で定義の表を入れ直すあいだ、[`open`] を休ませる
struct Busy;

impl Busy {
    fn start() -> Busy {
        BUSY.set(true);
        Busy
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.set(false);
    }
}

/// 式の一覧 `src` と、これから読む行 `rows` の不定積分を読む。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if BUSY.get() {
        return None;
    }
    // 定義だけを入れ直す読み（仮の行 0）では、覚えた答えを変えない
    let dummy = is_dummy(rows);
    if !dummy {
        MEMORY.with(|m| *m.borrow_mut() = None);
    }
    if !src.lines().chain(rows.iter().map(String::as_str)).any(read::hinted) {
        return None;
    }
    let _busy = Busy::start();
    let own = rows.first().map(|r| r.trim().to_string()).unwrap_or_default();
    // F(x)=∫x dx, F(0)=1 と 1 行に並べたものは、1 つずつの行に
    let apart: Vec<String> = src.lines().flat_map(|l| if l.trim() == own { vec![l.to_string()] } else { split_line(l, params) }).collect();
    let mut others: Vec<&str> = apart.iter().map(String::as_str).collect();
    // 画面は、読む行そのものも一覧の終わりに入れて渡す
    let listed = others.iter().rposition(|l| l.trim() == own);
    if let Some(k) = listed {
        others.remove(k);
    }
    // 決めていない関数の条件 f'=g・F'(x)=f(x) の下の公式
    if let Some(new) = Some(&own).filter(|_| !dummy).and_then(|own| crate::derivatives::under_conditions(own, &others, params)) {
        rows[0] = new;
        return None;
    }
    let pieces = split_line(&own, params);
    if pieces.len() > 1 || pieces[0] != own {
        return open_listed(&pieces, &others, rows, params);
    }
    // ∫x dx ≠ x²/3 + C・x² ∉ ∫x dx は、等式・∈ の打ち消し
    let no = read::has_indefinite(&own) && own.matches(['≠', '∉']).count() == 1 && !own.contains(['=', '∈']);
    let asked = if no { own.replace('≠', "=").replace('∉', "∈") } else { own.clone() };
    let shape = read::shape(&asked, &Ctx { lines: others.clone(), params }).filter(|s| !no || matches!(s, Shape::Equal(Side::Functions { .. }, _)));
    let defines = matches!(shape, Some(Shape::Named { .. }));
    let mut all = others.clone();
    if defines {
        all.insert(listed.unwrap_or(all.len()).min(all.len()), &own);
    }
    let (mut solved, several) = named::solve(&all, &own, params);
    // f'(x)=2 の行は微分方程式。ほかに f(x+y)=f(x)+f(y) などの行があっても、この行自身から決めた f=2x で確かめない
    if defines && !own.contains("@int(") && !own.contains('⦃') && !own.starts_with('d') {
        solved.retain(|s| s.family.line != own);
    }
    // 値が点・行列の不定積分の、1 点での値: 今までの道は、定数を決めずに値を出す
    if !defines && !several.is_empty() && named::reaches(&own, &others, &several) && (crate::generic::left_name(&own).is_none() || named::is_condition(&own, params)) && names_in(&own).iter().all(|n| crate::equation::coord_index(n).is_none() && !matches!(n.as_str(), "t" | "u" | "v")) {
        let names: Vec<String> = several.iter().map(|n| crate::expand::screen_name(n)).collect();
        let hint = format!("{} の値は、下の端を書いた定積分（∫ の 0 から x まで）＋ 初めの値、の形で決めてください", names.join("・"));
        let action = Action::Told { kind: "積分定数（成分ごとに 1 つ）が決まっていないので、決められません".into(), latex: None };
        MEMORY.with(|m| *m.borrow_mut() = Some(Kept { row: own.clone(), action, notes: vec![hint], names: several, texts: vec![own.clone()] }));
        return None;
    }
    // ln|x| のように実数の区間でだけ使える原始関数の、虚数での値は決まらない
    if let Some(s) = solved.iter().filter(|s| !defines && s.base.text.contains("abs(")).find(|s| named::imaginary(&own, &others, &s.family.name, false, params)) {
        let kind = format!("虚数での {} の値は決められません（求めた原始関数は、実数の区間でだけ使える式です）", crate::expand::screen_name(&s.family.name));
        let hint = "複素数の経路に沿った積分は、∫ の下に経路を書いてください".to_string();
        MEMORY.with(|m| *m.borrow_mut() = Some(Kept { row: own.clone(), action: Action::Told { kind, latex: None }, notes: vec![hint], names: vec![s.family.name.clone()], texts: vec![own.clone()] }));
        return None;
    }
    let plain: Vec<&str> = all.iter().filter(|l| !solved.iter().any(|s| s.family.line == l.trim())).copied().collect();
    let mut kept = if dummy { None } else { decide(&asked, shape, &plain, &solved, params) };
    if let Some((Kept { action: Action::Claim { denied, .. }, .. }, _)) = &mut kept {
        *denied = no;
    }
    if let Some((k, text)) = kept {
        if let (Some(r), Some(t)) = (rows.first_mut(), text) {
            *r = t;
        }
        MEMORY.with(|m| *m.borrow_mut() = Some(Kept { row: rows.first().cloned().unwrap_or_default(), ..k }));
    }
    if solved.is_empty() {
        return None;
    }
    // G(x)=F(x)+x のように、読む行もふつうの定義なら、一覧に戻す
    if listed.is_some() && !defines {
        all.push(&own);
    }
    Some(named::sheet(&all, &solved, params, &|_| "0".into()))
}

/// 不定積分の定義で始まる並び `F(x)=∫x dx, F(0)=1` を分ける（ほかの行は、そのまま 1 つ）
fn split_line(line: &str, params: &Params) -> Vec<String> {
    let whole = || vec![line.to_string()];
    let Some(parts) = read::listed(line) else { return whole() };
    let ctx = Ctx { lines: Vec::new(), params };
    let named = parts.iter().filter_map(|p| match read::shape(p, &ctx) {
        Some(Shape::Named { name, .. }) => Some(name),
        _ => None,
    });
    let names: Vec<String> = named.collect();
    let kept = |p: &String| matches!(read::shape(p, &ctx), Some(Shape::Named { .. })) || named::is_condition(p, params) && named::reaches(p, &[], &names);
    if !names.is_empty() && parts.iter().all(kept) { parts } else { whole() }
}

/// 並べた行そのもの: 定義の図に、並べた条件で決まる定数を使う
fn open_listed(pieces: &[String], others: &[&str], rows: &mut [String], params: &Params) -> Option<String> {
    let ctx = Ctx { lines: Vec::new(), params };
    let first = pieces.iter().find(|p| matches!(read::shape(p, &ctx), Some(Shape::Named { .. })))?;
    // F'(x)=x, F(0)=1 は、初めの条件のある微分方程式の行のまま
    if !first.contains("@int(") && !first.contains('⦃') {
        return None;
    }
    let all: Vec<&str> = others.iter().copied().chain(pieces.iter().map(String::as_str)).collect();
    let (solved, _) = named::solve(&all, first, params);
    let plain: Vec<&str> = all.iter().filter(|l| !solved.iter().any(|s| s.family.line == l.trim())).copied().collect();
    let shape = read::shape(first, &Ctx { lines: others.to_vec(), params });
    let (mut kept, text) = decide(first, shape, &plain, &solved, params)?;
    if let Some(s) = pieces.iter().filter(|p| *p != first).find_map(|p| contradicts(p, &plain, &solved, params)) {
        kept = Kept { action: Action::Told { kind: s, latex: None }, ..kept };
    }
    if let (Some(r), Some(t)) = (rows.first_mut(), text) {
        *r = t;
    }
    MEMORY.with(|m| *m.borrow_mut() = Some(Kept { row: rows.first().cloned().unwrap_or_default(), ..kept }));
    Some(named::sheet(&all, &solved, params, &|_| "0".into()))
}

/// 決まった定数では成り立たない条件（成り立つか、決まらなければ None）
fn contradicts(line: &str, plain: &[&str], solved: &[Solved], params: &Params) -> Option<String> {
    let _defs = named::install(&named::symbolic(plain, solved, params), params)?;
    let (t, _) = named::gap(line, params, &[])?;
    let t = crate::exact::vanish::at_sliders(&t, params)?;
    let off = crate::exact::values::real_sign(&t).is_some_and(|s| s != 0);
    off.then(|| format!("並べた条件が食い違います（{} が成り立つ C と、ほかの条件の C が違います）", line.replace(' ', "")))
}

fn is_dummy(rows: &[String]) -> bool {
    rows.first().is_some_and(|r| r.trim() == "0")
}

/// ほかの読みが全部済んだ行の文を覚える（[`crate::generic::install`] の終わりに呼ぶ）
pub(crate) fn remember(rows: &[String]) {
    if BUSY.get() || is_dummy(rows) {
        return;
    }
    MEMORY.with(|m| {
        if let (Some(k), Some(r)) = (m.borrow_mut().as_mut(), rows.first()) {
            k.row = r.trim().to_string();
        }
    });
}

type Decision = Option<(Kept, Option<String>)>;

/// 行の答えを決める（書き直した行の文も）
fn decide(own: &str, shape: Option<Shape>, plain: &[&str], solved: &[Solved], params: &Params) -> Decision {
    let kept = |action: Action, notes: Vec<String>, names: Vec<String>, texts: Vec<String>| Kept { row: String::new(), action, notes, names, texts };
    match shape {
        Some(Shape::Alone(side)) => match side {
            Side::Refused(why) => Some((kept(Action::Refused(why), Vec::new(), Vec::new(), Vec::new()), None)),
            Side::Form { text, said } => {
                let _defs = named::install(&all_lines(plain, solved, params), params)?;
                let used = names_in(&text);
                match crate::forms::potential(&text, &crate::expand::current_defs().views.lines(), params) {
                    Err(e) => Some((kept(Action::Refused(e), said, used, vec![text]), None)),
                    Ok(p) => {
                        let notes = [said, p.notes.clone()].concat();
                        let Some(t) = &p.found else { return Some((kept(Action::Told { kind: p.why, latex: None }, notes, used, vec![text]), None)) };
                        let note = format!("dF = ω となる関数 F = {} + C のうち、C = 0 の 1 つ", crate::forms::shown(t));
                        let latex = format!("{}+C", named::tex(t));
                        if !p.names.iter().all(|n| crate::equation::coord_index(n).is_some()) {
                            let kind = format!("不定積分 {} + C（dF = ω となる関数 F の全体）", crate::forms::shown(t));
                            return Some((kept(Action::Told { kind, latex: Some(latex) }, notes, used, vec![text]), None));
                        }
                        let engine = crate::forms::engine_text(t)?;
                        Some((kept(Action::Surface { latex: Some(latex), name: None, note }, notes, used, vec![text]), Some(engine)))
                    }
                }
            }
            Side::Functions { var, body, shift, said } => {
                let others = strangers(&var, &body, plain, params)?;
                let text = format!("@int({})({body})", crate::views::written(&var));
                let used = names_in(&body);
                let texts = [Some(body.clone()), shift.clone()].into_iter().flatten().collect();
                if !others.is_empty() {
                    let (x, c) = (crate::expand::screen_name(&var), constant_words(&others));
                    let axes = |n: &String| crate::equation::coord_index(n).is_some_and(|k| k < 3);
                    if !axes(&var) || !others.iter().all(axes) {
                        // 図の座標でない文字（r, θ, t など）の入った不定積分は、式だけ
                        let _defs = named::install(&all_lines(plain, solved, params), params)?;
                        let t = named::base(&var, &body, params).term;
                        let kind = t.as_ref().map_or_else(|| "不定積分（原始関数の式が見つかりません）".into(), |t| format!("不定積分 {} + {c}", crate::forms::shown(t)));
                        let latex = t.map(|t| format!("{}+{}", named::tex(&t), constant_tex(&others)));
                        let notes = [said, vec![format!("{x} だけで微分する読みです。{c} は {x} によらない、どの関数でもよい")]].concat();
                        return Some((kept(Action::Told { kind, latex }, notes, used, texts), Some(text)));
                    }
                    let latex = {
                        let _defs = named::install(&all_lines(plain, solved, params), params)?;
                        named::base(&var, &body, params).term.map(|t| if t.is_zero() { constant_tex(&others) } else { format!("{}+{}", named::tex(&t), constant_tex(&others)) })
                    };
                    let note = format!("{x} だけで微分する読み。{c} は {x} によらない、どの関数でもよい。図は {c} = 0 の 1 つ");
                    return Some((kept(Action::Surface { latex, name: None, note }, said, used, texts), Some(text)));
                }
                let _defs = named::install(&all_lines(plain, solved, params), params)?;
                // 点・行列の不定積分は、今までの成分ごとの道
                if named::listed_value(&var, &body, params) {
                    return None;
                }
                // ∫ d(x²)・∫ x d(x²)・∫ f′(x) dx: 微分を計算した被積分関数で
                let body = named::plainer(&var, &body, params).unwrap_or(body);
                let text = format!("@int({})({body})", crate::views::written(&var));
                let base = named::base(&var, &body, params);
                let curves = Curves { name: None, raw: Vec::new(), var, body, base, shift };
                Some((kept(Action::Curves(Box::new(curves)), said, used, texts), Some(text)))
            }
        },
        Some(Shape::Named { name, side, .. }) => {
            // F'(x)=f の行は、微分方程式の図のまま（dF=f dx は、関数の集合）
            if !own.contains("@int(") && !own.contains('⦃') && !own.starts_with(&format!("d{name}")) {
                return None;
            }
            if let Side::Refused(why) = side {
                return Some((kept(Action::Refused(why), Vec::new(), Vec::new(), Vec::new()), None));
            }
            let Some(s) = solved.iter().find(|s| s.family.name == name) else {
                // 1 次形式の F が無い
                let Side::Form { text, .. } = side else { return None };
                let _defs = named::install(&all_lines(plain, solved, params), params)?;
                let p = crate::forms::potential(&text, plain, params);
                let (why, notes) = p.map_or_else(|e| (e, Vec::new()), |p| (p.why, p.notes));
                return Some((kept(Action::Told { kind: why, latex: None }, notes, names_in(&text), vec![text]), None));
            };
            let text = s.definition(&|_| "0".into());
            let texts = vec![own.to_string(), text.clone()];
            let own_notes = if let Side::Functions { said, .. } | Side::Form { said, .. } = &side { said.clone() } else { Vec::new() };
            match named::functions(&s.family.side) {
                Some((var, body)) if s.family.args.len() == 1 => {
                    let others = strangers(var, body, plain, params)?;
                    if !others.is_empty() {
                        return Some((kept(Action::Refused(format!("右辺に {} があるので、引数に入れて {}({}, …) = … と書いてください", others.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・"), crate::expand::screen_name(&name), crate::expand::screen_name(var))), Vec::new(), Vec::new(), Vec::new()), None));
                    }
                    let shift = if let Side::Functions { shift, .. } = &side { shift.clone() } else { None };
                    let mut base = s.base.clone();
                    if let Some(sh) = &shift {
                        // 足した数は、太い線の C の側に
                        base.text = base.text.strip_suffix(&format!(")+({sh})")).and_then(|t| t.strip_prefix('(')).unwrap_or(&base.text).to_string();
                    }
                    let curves = Curves { name: Some(name), var: var.into(), body: body.into(), base, raw: if named::by_slider(&side, params) { Vec::new() } else { s.raw() }, shift };
                    Some((kept(Action::Curves(Box::new(curves)), own_notes, names_in(body), texts), Some(text)))
                }
                own => {
                    let others: Vec<String> = s.family.args.iter().filter(|a| own.is_some_and(|(v, _)| v != a.as_str())).cloned().collect();
                    let letter = if others.is_empty() { "C".to_string() } else { constant_words(&others) };
                    let known = s.settled();
                    let note = if known { "積分定数は、条件の行で決まっています".to_string() } else { format!("不定積分のうち、{letter} = 0 の 1 つ") };
                    let tail = if others.is_empty() { "C".to_string() } else { constant_tex(&others) };
                    let latex = s.base.term.as_ref().filter(|_| !known).map(|t| format!("{}+{tail}", named::tex(t)));
                    Some((kept(Action::Surface { latex, name: Some(name), note }, own_notes, Vec::new(), texts), Some(text)))
                }
            }
        }
        Some(Shape::Equal(left, right)) => {
            let refused = |s: &Side| if let Side::Refused(w) = s { Some(w.clone()) } else { None };
            let other = if let Other::Family(s) = &right { refused(s) } else { None };
            if let Some(why) = refused(&left).or(other) {
                return Some((kept(Action::Refused(why), Vec::new(), Vec::new(), Vec::new()), None));
            }
            let ctx = Ctx { lines: plain.to_vec(), params };
            match (left, right) {
                (Side::Functions { var, body, said, .. }, Other::Text(t)) => {
                    let t = claims::constant_functions(&claims::called(&t, &var, &ctx), &var, &ctx);
                    let text = format!("@int({})({body})={t}", crate::views::written(&var));
                    let sure = !own.starts_with("@int(") || own.contains('∈');
                    Some((kept(Action::Claim { var, body: body.clone(), right: claims::Right::Text(t.clone(), sure), denied: false }, said, [names_in(&body), names_in(&t)].concat(), vec![body, t]), Some(text)))
                }
                (Side::Functions { var, body, said, .. }, Other::Shifts(t)) => {
                    let texts = vec![body.clone(), t.clone()];
                    Some((kept(Action::Claim { var, body, right: claims::Right::Shifts(t), denied: false }, said, texts.iter().flat_map(|t| names_in(t)).collect(), texts), None))
                }
                (Side::Functions { var, body, said, .. }, Other::Family(Side::Functions { var: v, body: b, .. })) => {
                    let texts = vec![body.clone(), b.clone()];
                    Some((kept(Action::Claim { var, body, right: claims::Right::Family(v, b), denied: false }, said, texts.iter().flat_map(|t| names_in(t)).collect(), texts), None))
                }
                // 1 次形式は、右辺を微分した等式 dg = ω に
                (Side::Form { text, .. }, Other::Text(g)) => {
                    let g = claims::without_constants(&g, &ctx);
                    let notes = vec!["右辺の微分 d(右辺) が、被積分形式と同じかで決めます".to_string()];
                    Some((kept(Action::Note, notes, Vec::new(), Vec::new()), Some(format!("d({g})={text}"))))
                }
                (Side::Form { text, .. }, Other::Family(Side::Form { text: b, .. })) => Some((kept(Action::Note, Vec::new(), Vec::new(), Vec::new()), Some(format!("{text}={b}")))),
                _ => None,
            }
        }
        None if own.starts_with(['y', 'z']) && own[1..].trim_start().starts_with('=') && read::side(own.split_once('=')?.1, &Ctx { lines: plain.to_vec(), params }).is_some_and(|s| matches!(s, Side::Functions { .. })) => {
            Some((kept(Action::Note, vec!["不定積分のうち、C = 0 の 1 つを描いています".into()], Vec::new(), Vec::new()), None))
        }
        None if alone(own, solved).is_some() => {
            let s = alone(own, solved)?;
            let (var, body) = named::functions(&s.family.side)?;
            let curves = Curves { name: None, var: var.into(), body: body.into(), base: s.base.clone(), raw: s.raw(), shift: None };
            let texts = vec![s.family.line.clone()];
            Some((kept(Action::Curves(Box::new(curves)), Vec::new(), vec![s.family.name.clone()], texts), None))
        }
        None if read::listed(own).is_some() => together(own, plain, solved, params).map(|(action, notes)| {
            let names = solved.iter().map(|s| s.family.name.clone()).collect();
            let texts = solved.iter().map(|s| s.family.line.clone()).chain([own.to_string()]).collect();
            (kept(action, notes, names, texts), None)
        }),
        None => undetermined(own, plain, solved, params).map(|(action, notes)| {
            let names = solved.iter().map(|s| s.family.name.clone()).collect();
            let texts = solved.iter().map(|s| s.family.line.clone()).chain([own.to_string()]).collect();
            (kept(action, notes, names, texts), None)
        }),
    }
}

/// 行が、定数の決まっていない不定積分 `F(x)`・`F` だけか
fn alone<'a>(own: &str, solved: &'a [Solved]) -> Option<&'a Solved> {
    let tight: String = own.chars().filter(|c| !c.is_whitespace()).collect();
    solved.iter().filter(|s| !s.settled() && s.family.args.len() == 1).find(|s| {
        let name = crate::views::written(&s.family.name);
        named::functions(&s.family.side).is_some_and(|(v, _)| tight == name || tight == format!("{name}({})", crate::views::written(v)))
    })
}

fn all_lines(plain: &[&str], solved: &[Solved], params: &Params) -> String {
    let own: Vec<String> = solved.iter().map(|s| s.definition(&|_| "0".into())).collect();
    own.iter().map(String::as_str).chain(named::quiet(plain, &named::names_of(solved), params)).collect::<Vec<_>>().join("\n")
}

fn names_in(text: &str) -> Vec<String> {
    Scan::new(text).map(|s| s.names()).unwrap_or_default()
}

/// 中身にある、積む文字のほかの座標の文字。決めていないただの文字があれば None（今までの「スライダーを追加」の案内へ）
fn strangers(var: &str, body: &str, plain: &[&str], params: &Params) -> Option<Vec<String>> {
    let ctx = Ctx { lines: plain.to_vec(), params };
    let bound = Scan::new(body).map(|s| s.bound(&|_| false)).unwrap_or_default();
    let mut out = Vec::new();
    for n in names_in(body) {
        if n == var || bound.contains(&n) || !ctx.open(&n) {
            continue;
        }
        // x, y, z のほかに、t・u・r・θ なども動く文字
        if crate::equation::coord_index(&n).is_none() && crate::forms::Coord::standard(&n).is_none() {
            return None;
        }
        out.push(n);
    }
    out.sort();
    Some(out)
}

/// 「C(y)」「C(y, z)」
fn constant_words(others: &[String]) -> String {
    format!("C({})", others.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", "))
}

fn constant_tex(others: &[String]) -> String {
    format!(r"C\left({}\right)", others.iter().map(|n| crate::exact::boolean::name_latex(n)).collect::<Vec<_>>().join(","))
}

/// 決まっていない積分定数が、行の答えに残るか
fn undetermined(own: &str, plain: &[&str], solved: &[Solved], params: &Params) -> Option<(Action, Vec<String>)> {
    let open: Vec<&Constant> = solved.iter().flat_map(|s| &s.constants).filter(|c| c.value.is_none()).collect();
    let names: Vec<String> = solved.iter().filter(|s| !s.settled()).map(|s| s.family.name.clone()).collect();
    if names.is_empty() || !named::reaches(own, plain, &names) {
        return proved(own, plain, solved, params);
    }
    // 行が定義の行なら、その名前を使う行で見る
    if crate::parser::definition_head(own).is_some_and(|h| !solved.iter().any(|s| s.family.name == h.0)) {
        return Some((Action::Note, vec![drawn_note(&names)]));
    }
    let symbols: Vec<String> = open.iter().map(|c| c.symbol.clone()).collect();
    undetermined_with(own, plain, solved, params, &names, &symbols)
}

/// 決まった定数を入れた値の等式が、式のまま 0 になるか（誤差関数の値の等式などは、数値の道では「等しい」と言えない）
fn proved(own: &str, plain: &[&str], solved: &[Solved], params: &Params) -> Option<(Action, Vec<String>)> {
    let names = named::names_of(solved);
    if names.is_empty() || own.matches('=').count() != 1 || !named::is_condition(own, params) || !named::reaches(own, plain, &names) {
        return None;
    }
    let _defs = named::install(&named::symbolic(plain, solved, params), params)?;
    let (t, rel) = named::gap(own, params, &[])?;
    let mut free = Vec::new();
    crate::exact::solve::collect_syms(&t, &mut free);
    let sure = rel == Rel::Eq && free.is_empty() && (t.is_zero() || crate::exact::vanish::vanishes(&t));
    sure.then(|| (Action::Told { kind: "成り立つ（真）".into(), latex: None }, Vec::new()))
}

fn undetermined_with(own: &str, plain: &[&str], solved: &[Solved], params: &Params, names: &[String], symbols: &[String]) -> Option<(Action, Vec<String>)> {
    let _defs = named::install(&named::symbolic(plain, solved, params), &named::with_symbols(params, symbols))?;
    // a = F(2): 数の名前にはできない
    if let Some((head, right)) = own.split_once('=').filter(|(h, r)| !r.contains(['=', '<', '>', '≤', '≥']) && Scan::new(h).is_some_and(|s| s.len_tokens() == 1 && !s.names().is_empty())) {
        let head = crate::expand::screen_name(&crate::views::unwritten(head.trim()));
        if crate::equation::coord_index(&head).is_none() {
            let t = named::parsed(right).and_then(|e| named::value(&e, params, symbols));
            let t = t.and_then(|t| crate::exact::vanish::at_sliders(&t, params));
            if let Some(t) = t.filter(|t| !named::symbols_in(t).is_empty()) {
                let (words, _) = named::spoken(&t, symbols);
                return Some((Action::Refused(format!("{head} は 1 つの数に決まりません（積分定数による値 {words}）。{}(0) = 1 のような行で、積分定数を決めてください", names[0])), Vec::new()));
            }
            return Some((Action::Note, vec![drawn_note(names)]));
        }
    }
    let related = own.contains(['=', '<', '>', '≤', '≥', '≠']);
    // F(2) ≠ 2 は、等式の打ち消し
    let denied = own.matches('≠').count() == 1 && !own.contains(['=', '<', '>', '≤', '≥']);
    let written = own;
    let equal = own.replace('≠', "=");
    let own = if denied { equal.as_str() } else { own };
    let read = if related { named::gap(own, params, symbols).map(|(t, r)| (t, Some(r))) } else { named::parsed(own).and_then(|e| named::value(&e, params, symbols)).map(|t| (t, None)) };
    let Some((t, rel)) = read else {
        if let Some(crate::parser::Expr::Tuple(items)) = named::parsed(own).filter(|_| !related) {
            let parts: Option<Vec<Term>> = items.iter().map(|e| named::value(e, params, symbols)).collect();
            let still = |t: &Term| {
                let mut v = Vec::new();
                crate::exact::solve::collect_syms(t, &mut v);
                v.iter().all(|n| symbols.contains(n) || params.contains_key(n))
            };
            if let Some(v) = parts.filter(|v| v.iter().all(still) && v.iter().any(|t| !named::symbols_in(t).is_empty())) {
                let shown: Vec<(String, String)> = v.iter().map(|t| named::spoken(t, symbols)).collect();
                let join = |f: fn(&(String, String)) -> &String| shown.iter().map(|s| f(s).as_str()).collect::<Vec<_>>().join(", ");
                let hint = format!("{} を決める行を足すと、点が決まります", names.join("・"));
                return Some((Action::Told { kind: format!("積分定数によって動く点: ({})", join(|s| &s.0)), latex: Some(format!(r"\left({}\right)", join(|s| &s.1))) }, vec![hint]));
            }
        }
        if let Some(done) = numerically(own, related, names, symbols, params).filter(|_| !denied) {
            return Some(done);
        }
        // 描く行（文字が残る）は、C = 0 の 1 つで。文の行は、真とも偽とも言わない
        let logical = own.contains(['∀', '∃', '⇒', '⇔', '∧', '∨', '¬', '∈', '⦃']) || own.contains("@exists") || own.contains("@forall");
        let moves = names_in(own).iter().any(|n| crate::equation::coord_index(n).is_some() || matches!(n.as_str(), "t" | "u" | "v")) && !logical;
        if moves || only_slopes(own, names) {
            return Some((Action::Note, if only_slopes(own, names) { Vec::new() } else { vec![drawn_note(names)] }));
        }
        return Some((Action::Told { kind: "積分定数が決まっていないので、決められません".into(), latex: None }, vec![format!("{} を決める行（{}(0) = 1 など）を足してください", names.join("・"), names[0])]));
    };
    let t = crate::exact::vanish::at_sliders(&t, params).map(|t| crate::exact::vanish::simple(&t, &Default::default())).unwrap_or(t);
    let left = named::symbols_in(&t);
    if left.is_empty() {
        return if denied { None } else { proved(own, plain, solved, params) };
    }
    // F(x) = ∫ln x dx の F(−1): 積分定数より前に、値が無い
    let zero = left.iter().fold(t.clone(), |t, s| crate::exact::diff::subst_checked(&t, s, &Term::zero()).unwrap_or(t));
    if zero.is_number() && nowhere(own, related, symbols, params) {
        return Some((Action::Told { kind: "値がありません（被積分関数の定義域の外です）".into(), latex: None }, Vec::new()));
    }
    let mut free = Vec::new();
    crate::exact::solve::collect_syms(&t, &mut free);
    free.retain(|n| !left.contains(n) && !params.contains_key(n));
    if !free.is_empty() {
        return Some((Action::Note, vec![drawn_note(names)]));
    }
    // 文字の意味（区間が 2 つ以上・無限個・C(y)）
    let family = solved.iter().find(|s| s.constants.iter().any(|c| c.symbol == left[0]))?;
    let plainly = solved.iter().filter(|s| s.constants.iter().any(|c| left.contains(&c.symbol))).all(|s| s.family.args.len() == 1 && !matches!(s.base.domain, Some(Domain::Periodic(_))) || matches!(s.family.side, Side::Form { .. }));
    let mut notes = Vec::new();
    if let Some(Domain::Spans(v)) = family.base.domain.as_ref().filter(|_| symbols.len() > 1 && plainly) {
        if v.len() > 1 {
            let var = named::functions(&family.family.side).map(|(v, _)| crate::expand::screen_name(v)).unwrap_or_default();
            let words = Domain::Spans(v.clone()).words(&var);
            let list: Vec<String> = family.constants.iter().zip(words).filter_map(|(c, w)| Some(format!("C_{} は {w} の側", symbols.iter().position(|s| *s == c.symbol)? + 1))).collect();
            notes.push(format!("積分定数は区間ごとに別（{}）", list.join("、")));
        }
    }
    let zeros = solved.iter().find(|s| s.family.name == names[0]).map_or(1, |s| s.family.args.len());
    let hint = format!("{} を決める行（{}({}) = 1 など）を足すと、値が決まります", names.join("・"), names[0], vec!["0"; zeros].join(", "));
    if !plainly {
        let kind = if family.family.args.len() > 1 { "積分定数 C(y) の選び方によるので、決まりません" } else { "区間をまたぐので、区間ごとに選べる積分定数によって変わり、決まりません" };
        notes.push(hint);
        return Some((Action::Told { kind: kind.into(), latex: None }, notes));
    }
    let say = crate::forms::shown;
    let letter = |s: &str| if symbols.len() == 1 { "C".to_string() } else { format!("C_{}", symbols.iter().position(|a| a == s).unwrap_or(0) + 1) };
    let Some(rel) = rel else {
        notes.push(hint);
        let (words, latex) = named::spoken(&t, symbols);
        return Some((Action::Told { kind: format!("積分定数 {} による値: {words}", left.iter().map(|s| letter(s)).collect::<Vec<_>>().join("・")), latex: Some(latex) }, notes));
    };
    let [s] = left.as_slice() else {
        notes.push(hint);
        return Some((Action::Told { kind: format!("積分定数 {} による（真とも偽とも決まりません）", left.iter().map(|s| letter(s)).collect::<Vec<_>>().join("・")), latex: None }, notes));
    };
    let c = letter(s);
    let kind = if let Some((slope, root)) = named::linear(&t, s) {
        let up = crate::exact::values::real_sign(&slope).unwrap_or(1) > 0;
        let sign = match rel {
            Rel::Eq if denied => "≠",
            Rel::Eq => "=",
            Rel::Lt => if up { "<" } else { ">" },
            Rel::Le => if up { "≤" } else { "≥" },
            Rel::Gt => if up { ">" } else { "<" },
            Rel::Ge => if up { "≥" } else { "≤" },
        };
        if rel == Rel::Eq && !denied && named::is_condition(written, params) {
            notes.push(format!("この行を {} の条件として使い、ほかの行では {c} = {} にします", names.join("・"), say(&root)));
        } else {
            notes.push(hint);
        }
        format!("{c} による（{c} {sign} {} のときだけ成り立ちます）", say(&root))
    } else {
        notes.push(hint);
        let budget = crate::exact::Budget::new(crate::exact::DEFAULT_WORK);
        match crate::exact::solve::solve_zero(&t, s, &budget, 1).and_then(|r| crate::exact::solve::verify(&t, s, r)) {
            _ if denied => format!("{c} による（{c} の値で変わります）"),
            Ok(r) if rel == Rel::Eq && !r.all && r.families.is_empty() && r.spans.is_empty() && !r.points.is_empty() => {
                format!("{c} による（{c} = {} のときだけ成り立ちます）", r.points.iter().map(say).collect::<Vec<_>>().join("、"))
            }
            Ok(r) if rel == Rel::Eq && !r.all && r.families.is_empty() && r.spans.is_empty() => format!("成り立たない（偽）。どの {c} でも等しくなりません"),
            _ => format!("{c} による（{c} の値で変わります）"),
        }
    };
    Some((Action::Told { kind, latex: None }, notes))
}

/// 積分定数に 0 を入れても、実数の値の無い行か
fn nowhere(own: &str, related: bool, symbols: &[String], params: &Params) -> bool {
    let Some(sides) = (if related { crate::parser::parse_system_with(own, &crate::expand::names()).ok().and_then(|c| c.into_iter().next()).map(|c| c.exprs) } else { named::parsed(own).map(|e| vec![e]) }) else { return false };
    let mut p = params.clone();
    p.extend(symbols.iter().map(|s| (s.clone(), num_complex::Complex64::new(0.0, 0.0))));
    sides.iter().any(|e| crate::discrete::letters::number(e, &p).is_none())
}

/// 値の式を出せない行（$\int e^{\sin x}dx$ の $F(1)$）: 積分定数に数を入れて、値が変わるかを見る
fn numerically(own: &str, related: bool, names: &[String], symbols: &[String], params: &Params) -> Option<(Action, Vec<String>)> {
    use crate::parser::{BinOp, Expr};
    let e = if related {
        let chains = crate::parser::parse_system_with(own, &crate::expand::names()).ok()?;
        let [chain] = chains.as_slice() else { return None };
        let [a, b] = chain.exprs.as_slice() else { return None };
        Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()))
    } else {
        named::parsed(own)?
    };
    let at = |v: &dyn Fn(usize) -> f64| {
        let mut p = params.clone();
        p.extend(symbols.iter().enumerate().map(|(k, s)| (s.clone(), num_complex::Complex64::new(v(k), 0.0))));
        crate::discrete::letters::number(&e, &p).map(|v| v.0)
    };
    let zero = at(&|_| 0.0)?;
    let near = |a: f64, b: f64| (a - b).abs() < 1e-7 * (1.0 + a.abs() + b.abs());
    if near(zero, at(&|k| 1.0 + 0.7 * k as f64)?) && near(zero, at(&|k| -2.3 + 1.9 * k as f64)?) {
        // どの C でも同じ値: ふつうの道の答えのまま
        return Some((Action::Note, Vec::new()));
    }
    let hint = vec![format!("{} を決める行を足すと、値が決まります", names.join("・"))];
    let shown = |v: f64| crate::discrete::shown(v);
    // C が 1 つで、1 次式なら、その形で
    let (one, two) = (at(&|_| 1.0)?, at(&|_| 2.0)?);
    let kind = if symbols.len() == 1 && near(two - one, one - zero) {
        let slope = one - zero;
        if related && own.matches('=').count() == 1 && !own.contains(['<', '>', '≤', '≥']) {
            format!("C による（C ≒ {} のときだけ成り立ちます）", shown(-zero / slope))
        } else if related {
            "C による（C の値で変わります）".into()
        } else if near(slope, 1.0) {
            format!("積分定数 C による値: 約 {} + C", shown(zero))
        } else {
            format!("積分定数 C による値: 約 {} + {} C", shown(zero), shown(slope))
        }
    } else {
        "積分定数の選び方によって変わるので、決まりません".into()
    };
    Some((Action::Told { kind, latex: None }, hint))
}

/// 並べた等式 `F(0)=1, F(2)=3`: 上から順に定数を決め、残りが成り立つかを見る
fn together(own: &str, plain: &[&str], solved: &[Solved], params: &Params) -> Option<(Action, Vec<String>)> {
    let names: Vec<String> = solved.iter().filter(|s| !s.settled()).map(|s| s.family.name.clone()).collect();
    let parts = read::listed(own)?;
    if names.is_empty() || !parts.iter().all(|p| named::is_condition(p, params)) || !parts.iter().any(|p| named::reaches(p, plain, &names)) {
        return None;
    }
    let mut now = solved.to_vec();
    let mut found = Vec::new();
    for p in &parts {
        if let Some((s, v)) = named::settles(p, plain, &now, params) {
            named::put(&mut now, &s, &v);
            found.push(format!("{} = {}", if found.is_empty() && names.len() == 1 && solved.iter().all(|s| s.constants.len() == 1) { "C".to_string() } else { format!("C_{}", found.len() + 1) }, crate::forms::shown(&v)));
        }
    }
    if let Some(why) = parts.iter().find_map(|p| contradicts(p, plain, &now, params)) {
        return Some((Action::Told { kind: format!("成り立たない（偽）。どの C でも、全部は同時に成り立ちません。{why}"), latex: None }, Vec::new()));
    }
    (!found.is_empty()).then(|| (Action::Told { kind: format!("C による（{} のときだけ、全部成り立ちます）", found.join("、")), latex: None }, vec![format!("この行を {} の条件として使います", names.join("・"))]))
}

/// 不定積分を、導関数 F′ としてだけ使っているか（積分定数は消える）
fn only_slopes(own: &str, names: &[String]) -> bool {
    Scan::new(own).is_some_and(|s| names.iter().all(|n| s.uses(n).all(|k| s.after_primes(k) > k + 1)))
}

fn drawn_note(names: &[String]) -> String {
    format!("{} の積分定数は決まっていないので、C = 0 の 1 つで描いています", names.join("・"))
}

fn kept<T>(source: &str, f: impl FnOnce(&Kept) -> T) -> Option<T> {
    if BUSY.get() {
        return None;
    }
    MEMORY.with(|m| m.borrow().as_ref().filter(|k| k.row.trim() == source.trim()).map(f))
}

pub(crate) use formal::{PARTIAL, SLOTS};

/// 引数を書かない公式 $(uv)'=u'v+uv'$ で、関数の名前として読む文字
pub(crate) const GENERAL: [&str; 12] = ["f", "g", "h", "F", "G", "H", "phi", "varphi", "psi", "u", "v", "w"];

/// 関数の呼び出し $f(\dots)$・$f'(\dots)$ の形で使っている、決めていない関数かもしれない文字
pub(crate) fn general_names(text: &str) -> Vec<String> {
    formal::called(text)
}

/// どの（微分できる）関数でも $l=r$ か。決められなければ None
/// （`held` は、条件の行 $f''(x)=-f(x)$・$f(-x)=f(x)$・$f(0)=1$）
pub(crate) fn general(l: &crate::parser::Expr, r: &crate::parser::Expr, names: &[String], params: &Params, held: &Held) -> Option<bool> {
    formal::equal(l, r, names, params, held)
}

/// 定積分の中に、区間の途中で中身が値を持たないものがあるか（決めていない関数の行）
pub(crate) fn crossing(e: &crate::parser::Expr, params: &Params, held: &Held) -> bool {
    formal::crossing(e, params, held)
}

/// 条件の行と両立しない等式か
pub(crate) fn excluded(l: &crate::parser::Expr, r: &crate::parser::Expr, names: &[String], params: &Params, held: &Held) -> bool {
    formal::excluded(l, r, names, params, held)
}

pub(crate) use held::{Held, Rule, Turn};

/// 式が、決めていない関数の値を使っているか
pub(crate) fn mentions(e: &crate::parser::Expr, names: &[String]) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, crate::parser::Expr::Apply { name, .. } if names.contains(name)));
        None
    });
    hit.get()
}

/// 具体的な関数（原始関数で渡す）を入れた両辺の式
pub(crate) fn general_filled(l: &crate::parser::Expr, r: &crate::parser::Expr, names: &[String], params: &Params, held: &Held, primitive: &dyn Fn(&str, usize) -> Option<crate::parser::Expr>) -> Option<(crate::parser::Expr, crate::parser::Expr)> {
    formal::filled(l, r, names, params, held, primitive)
}

/// 値の形 $f(0)$・$f(x)$ でだけ使っている、決めていない関数の名前。数の文字 f と 0 の積と読んで、方程式の解や真偽を言ってはいけない行の見分けに使う。
/// $f(a+b)=fa+fb$ の f（括弧の無い所がある）は数の文字。φ・ψ は、組み込みの関数の名前でもあるので除く
pub(crate) fn valued_letters(text: &str, params: &Params) -> Vec<String> {
    let mut out = formal::unknown(text, params);
    out.retain(|n| !matches!(n.as_str(), "phi" | "varphi" | "psi") && formal::like_function_of(text, n));
    out
}

/// 決めていない関数の呼び出し f(x) があるか
pub(crate) fn unknown_functions(text: &str, params: &Params) -> bool {
    !formal::unknown(text, params).is_empty()
}

/// 微分形式の道に、先に渡さない行か（[`crate::forms::rewrite`]）
pub(crate) fn owns(source: &str) -> bool {
    kept(source, |k| matches!(k.action, Action::Refused(_) | Action::Told { .. })).unwrap_or(false)
}

/// 不定積分として意味の無い行のわけ（∧ などを、ほかの道が読む前に）
pub(crate) fn refused(source: &str) -> Option<String> {
    kept(source, |k| if let Action::Refused(why) = &k.action { Some(why.clone()) } else { None })?
}

/// 行の図と種類の文
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let Some((action, notes, names, texts)) = kept(row.source, |k| (k.action.clone(), k.notes.clone(), k.names.clone(), k.texts.clone())) else { return Ok(Shaped::No) };
    names.iter().filter(|n| !row.params.contains_key(*n)).for_each(|n| crate::expand::note_used(n));
    texts.iter().for_each(|t| crate::views::note_sliders(t, row.params));
    match action {
        Action::Refused(why) => Err(why),
        Action::Told { kind, .. } => Ok(Shaped::Scene(Scene { notes, ..Scene::new(kind) })),
        Action::Curves(c) => {
            let Some(mut scene) = figure::scene(row, &c)? else { return Ok(Shaped::No) };
            scene.notes.extend(notes);
            if let Some(n) = &c.name {
                crate::expand::mark_def_line(n, Some(scene.kind.clone()));
            }
            Ok(Shaped::Scene(scene))
        }
        Action::Surface { note, name, .. } => {
            crate::expand::add_note(&note);
            notes.iter().for_each(|n| crate::expand::add_note(n));
            if let Some(n) = &name {
                crate::expand::mark_def_line(n, None);
            }
            Ok(Shaped::No)
        }
        Action::Note => {
            notes.iter().for_each(|n| crate::expand::add_note(n));
            Ok(Shaped::No)
        }
        Action::Claim { var, body, right, denied } => Ok(match claims::judged(row, &var, &body, &right).map(|k| if denied { claims::denied(k) } else { k }) {
            Some(kind) => Shaped::Scene(Scene { notes, ..Scene::new(kind) }),
            None => Shaped::No,
        }),
    }
}

/// 右下の式
pub(crate) fn report(source: &str) -> Option<Report> {
    let found = |latex: String, t: &Term| {
        let engine = crate::exact::latex::to_engine(t);
        let input = crate::exact::latex::to_latex(t, &crate::exact::latex::Style { decimal: false, input: true });
        Report { latex, input_latex: input, engine, ..Report::new(Outcome::Found(t.clone())) }
    };
    let none = |why: &str| Report::new(Outcome::NotFound(why.into()));
    kept(source, |k| match &k.action {
        Action::Told { latex: Some(l), kind } => {
            let _ = kind;
            Some(found(l.clone(), &Term::Sym("C".into())))
        }
        Action::Told { .. } | Action::Refused(_) => Some(none("答えは式の下に書きました")),
        Action::Surface { latex: Some(l), .. } => Some(found(l.clone(), &Term::Sym("C".into()))),
        // 誤差関数の答えと、θ などの文字の名前は、ここの式で
        Action::Curves(c) if c.name.is_some() || !source.contains("@int(") || c.base.term.as_ref().is_some_and(named::special) => {
            let t = c.base.term.as_ref()?;
            let p = named::tex(t);
            let one = |v: &Option<Term>| match v {
                None => format!("{p}+C"),
                Some(v) => named::tex(&crate::exact::term::add(vec![t.clone(), v.clone()])),
            };
            let latex = match c.constants().as_slice() {
                v if v.iter().all(Option::is_none) => format!("{p}+C"),
                [v] => one(v),
                v => {
                    let words = c.base.domain.as_ref().map(|d| d.words(&crate::expand::screen_name(&c.var))).unwrap_or_default();
                    let rows: Vec<String> = v.iter().zip(words).map(|(v, w)| format!("{}&{}", one(v), w.replace('≤', r"\le ").replace('≥', r"\ge ").replace('−', "-"))).collect();
                    format!(r"\begin{{cases}}{}\end{{cases}}", rows.join(r"\\"))
                }
            };
            Some(found(latex, t))
        }
        _ => None,
    })?
}

/// 積分定数によるので、数の答えが無い行のわけ
pub(crate) fn undecided(source: &str) -> Option<String> {
    kept(source, |k| match &k.action {
        Action::Told { kind, .. } | Action::Refused(kind) => Some(kind.clone()),
        Action::Curves(_) => Some("不定積分は関数の集合なので、1 つの数にはなりません".into()),
        _ => None,
    })?
}

/// 範囲の無い積分 $\int f\,dx$ の答えに付ける定数: 中身にほかの座標があれば $C(y)$、無ければ $C$（数の文字・スライダーは数えない）
pub(crate) fn constant_latex(f: &Term, var: &str) -> String {
    let mut names = Vec::new();
    crate::exact::solve::collect_syms(f, &mut names);
    names.retain(|n| n != var && crate::equation::coord_index(n).is_some());
    names.sort();
    names.dedup();
    if names.is_empty() { "C".into() } else { format!(r"C\left({}\right)", names.iter().map(|n| crate::exact::boolean::name_latex(n)).collect::<Vec<_>>().join(",")) }
}
