//! 無限次元の線型代数（文書 37 の LN7）: 数列・多項式・関数の作用素を、決めた行のとおりに計算し、等式の真偽を答える。
//!
//! - 入口は [`open`]（`generic` の頭）。作用素を決める行が 1 つも無く、数列のノルム・所属の行でもなければ、字の並びだけ見てすぐ帰る
//! - 数列は「初めの何項か＋一般項」（[`seq`]）、多項式・関数は $\sum c\,x^ip^{(j)}(\alpha x+\beta)$（[`fun`]）の形で、決まっていない $a$・$p$ のまま計算する。
//!   どちらの形も 1 通りなので、等式は**全部の番号・全部の多項式**について決まる。「偽」は、反例を入れて確かめたときだけ言う
//! - 決まった数列・関数を渡した行（$T(a)_3$・$D(x^3)$・$\lVert a\rVert_2$）は、計算した式の文に書き直して、今までの道に渡す（[`Out::Text`]）。
//!   答えが文になる行は `@operator(番号)` に替え、[`row`] が答えと図を出す
//! - 核・像・固有値・有界かは、$n$ 番目の係数（$x^k$ の最高次の係数）の式から決める（[`coef`]）。決まらないことは言わない
//! - テストは `core/tests/operators.rs`（答えの表 `data/operators.tsv`）

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;

use crate::eval::Params;
use crate::exact::commands;
use crate::exact::latex::to_engine;
use crate::exact::num::{self, Rat};
use crate::exact::term::{sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::exact::{Outcome, Report};
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::scene::Scene;
use crate::views::{split_args, split_outside, written, Row, Shaped};

/// 関数の式の文（x² − 1/3 のように）
pub(super) fn function_text(t: &crate::exact::term::Term) -> String {
    function_text_in(t, "x")
}

/// [`function_text`] の、文字を `var` で書いたもの
pub(super) fn function_text_in(t: &crate::exact::term::Term, var: &str) -> String {
    say::function_text(t, var)
}

pub(super) use compact::words;
pub(super) use fun::smooth;
pub(super) use read::is_function_letter;

mod coef;
mod compact;
mod draw;
mod fun;
mod norms;
mod pairing;
mod read;
mod say;
mod seq;

use fun::Fun;
use read::{function, said, Kind, Oper, Scope, Val, World};
use seq::{Seq, Verdict};

/// 行の答え
#[derive(Debug, Clone, Default)]
struct Shown {
    kind: String,
    notes: Vec<String>,
    /// この行が決める名前
    defines: Option<String>,
    /// 使ったスライダーと定義
    uses: Vec<String>,
    picture: Option<Picture>,
}

/// 図の中身
#[derive(Debug, Clone, PartialEq)]
enum Picture {
    /// 数列の作用素: 1 行目から順の、n 番目の項が使う元の項（番号と係数）
    Moves { start: i64, rows: Vec<Vec<(i64, f64)>>, input: Vec<f64>, names: [String; 2] },
    /// 決まった数列（名前と、初めの項）
    Terms { start: i64, series: Vec<(String, Vec<f64>)> },
    /// 基底 1, x, x², … での行列の左上
    Table { name: String, rows: Vec<Vec<f64>>, var: String },
}

/// 行の読み方
enum Out {
    Shown(Shown),
    /// 今までの道に渡す文と、行の注
    Text(String, Vec<String>),
}

type Answer = Result<Option<Out>, String>;

thread_local! {
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
    /// 書き直したほかの定義の行の名前と、書き直して文から消えた名前
    static ORIGINS: RefCell<Vec<(String, Vec<String>)>> = const { RefCell::new(Vec::new()) };
    /// 計算した式の文に書き直したか（スライダーがあるとき）
    static PUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 書き直した行の、注と使った名前
    static TOLD: RefCell<Vec<(Vec<String>, Vec<String>)>> = const { RefCell::new(Vec::new()) };
}

/// 行の式に、スライダーで変わる数を入れたか（[`crate::space::numbers_put`] と同じ役目）
pub(crate) fn numbers_put() -> bool {
    PUT.with(|p| p.get())
}

fn shown(source: &str) -> Option<Shown> {
    SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

fn note(names: &[String], params: &Params) {
    for n in names {
        if params.contains_key(n) {
            crate::expand::note_params(std::slice::from_ref(n));
        } else {
            crate::expand::note_used(n);
        }
    }
}

/// 行を読んだ後に、書き直した所で使った名前と注を付ける
pub(crate) fn explain(params: &Params) {
    TOLD.with(|t| {
        for (notes, uses) in t.borrow().iter() {
            notes.iter().for_each(|n| crate::expand::add_note(n));
            note(uses, params);
        }
    });
    // g(x) = D(x³ − kx) を書き直した定義 g を使った行は、D と k も使った
    ORIGINS.with(|o| {
        let used = crate::expand::used();
        o.borrow().iter().filter(|(n, _)| used.contains(n)).for_each(|(_, uses)| note(uses, params));
    });
}

/// 行を見る前の、字の並びだけの見分け
fn worth(lines: &[&str]) -> bool {
    let any = |w: &str| lines.iter().any(|l| l.contains(w));
    // 数列どうしの内積
    any("@dot(") && any("_(") || lines.iter().any(|l| {
        let l = l.trim();
        ["{ell}", "@lpnorm", "∈c_0", "∉c_0", "@falling(", "…", "@norm("].iter().any(|w| l.contains(w)) || l.contains('=') && (read::defines(l) || l.starts_with("@dot"))
    })
}

/// 式の一覧の行 `src`（改行区切り）と、これから読む行 `rows` の、作用素の行を開く。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    TOLD.with(|s| s.borrow_mut().clear());
    ORIGINS.with(|s| s.borrow_mut().clear());
    PUT.with(|p| p.set(false));
    let listed: Vec<&str> = src.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    let all: Vec<&str> = listed.iter().copied().chain(rows.iter().map(|r| r.trim())).collect();
    if !worth(&all) {
        return Ok(None);
    }
    let mut src_lines: Vec<String> = listed.iter().map(|l| l.to_string()).collect();
    let mut changed = false;
    for r in rows.iter_mut() {
        let line = r.trim().to_string();
        if line.is_empty() {
            continue;
        }
        // `‖a‖_2, a_n=1/n`: 終わりに書いた決まりは、定義の行として
        let (line, more) = tail_definition(&line, &src_lines).map_or((line, None), |(l, d)| (l, Some(d)));
        let mut lines = src_lines.clone();
        lines.extend(more.clone());
        if !lines.contains(&line) {
            lines.push(line.clone());
        }
        let at = lines.iter().position(|l| *l == line).unwrap_or(0);
        let world = World::new(lines, params);
        let own = world.lines[at].clone();
        let Some(out) = world.answer(&own)? else { continue };
        let uses: Vec<String> = world.used.borrow().iter().cloned().collect();
        if let Some(d) = more {
            src_lines.push(d);
            changed = true;
        }
        *r = match out {
            Out::Shown(s) => {
                let s = Shown { uses, ..s };
                let n = line.bytes().chain(s.kind.bytes()).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
                let key = format!("@operator({})", n % 1_000_000_007);
                SHOWN.with(|x| x.borrow_mut().push((key.clone(), s)));
                key
            }
            Out::Text(t, notes) => {
                PUT.with(|p| p.set(!params.is_empty()));
                TOLD.with(|x| x.borrow_mut().push((notes, uses)));
                t
            }
        };
    }
    // ほかの行が使う定義: `(Tf)(x)=…`・`a=(1,1/2,…)`・`g(x)=D(x^3)`
    let world = World::new(src_lines.clone(), params);
    for (l, own) in src_lines.iter_mut().zip(world.lines.clone()) {
        world.used.borrow_mut().clear();
        if let Some(t) = world.definition(&own).ok().flatten().filter(|t| t != l) {
            if let Some(Tok::Var(n)) = Scan::new(&t).as_ref().and_then(|s| s.tok(0)) {
                let uses: Vec<String> = world.used.borrow().iter().filter(|u| *u != n).cloned().collect();
                ORIGINS.with(|o| o.borrow_mut().push((n.clone(), uses)));
            }
            *l = t;
            changed = true;
        }
    }
    Ok(changed.then(|| src_lines.join("\n")))
}

/// 終わりが決まりの行 `(Tf)(x), f(x)=x^2` の、前の文と決まり
fn tail_definition(line: &str, lines: &[String]) -> Option<(String, String)> {
    let v = split_args(line)?;
    let [first, d] = v.as_slice() else { return None };
    let s = Scan::new(split_outside(&d.text, '=').filter(|v| v.len() == 2)?.first()?.text.as_str())?;
    let Some(Tok::Var(name)) = s.tok(0) else { return None };
    let shape = matches!((s.tok(1), s.tok(2), s.len_tokens()), (Some(Tok::Sub), Some(Tok::LParen), 5) | (Some(Tok::LParen), Some(Tok::Var(_)), 4));
    let used = Scan::new(&first.text).is_some_and(|f| f.uses(name).next().is_some());
    let known = lines.iter().any(|l| Scan::new(l.split('=').next().unwrap_or_default()).is_some_and(|h| h.tok(0) == Some(&Tok::Var(name.clone()))));
    (shape && used && !known && !first.text.contains('=')).then(|| (first.text.clone(), d.text.clone()))
}

fn is_zero(v: &Val) -> bool {
    matches!(v, Val::Num(t) if t.is_zero())
}

impl World<'_> {
    /// 定義の行の、右辺の作用素を計算した文（変わらなければ None）
    fn definition(&self, line: &str) -> Answer2 {
        if let Some(r) = self.rules.values().find(|r| r.lines.iter().any(|l| l == line)) {
            return Ok(if r.curried { curried(line) } else { None });
        }
        let Some((name, (s, _))) = self.seqs.iter().find(|(_, s)| s.1 == line) else { return self.derived(line) };
        if !line.contains('…') {
            return self.derived(line);
        }
        let s = s.clone()?;
        Ok(Some(format!("{}_(n)={}", written(name), say::formula(&s))))
    }

    /// `g(x)=D(x^3)`・`b_(n)=S(a)_n`・`b=S(a)`
    fn derived(&self, line: &str) -> Answer2 {
        let Some(v) = split_outside(line, '=').filter(|v| v.len() == 2) else { return Ok(None) };
        let (left, right) = (&v[0].text, &v[1].text);
        if !self.decided(right) || self.applied(right) || curried(line).is_some() {
            return Ok(None);
        }
        let Some(s) = Scan::new(left) else { return Ok(None) };
        let head = (s.tok(0), s.tok(1), s.tok(2), s.len_tokens());
        let (Some(Tok::Var(name)), ..) = head else { return Ok(None) };
        if self.params.contains_key(name) || self.rules.contains_key(name) {
            return Ok(None);
        }
        let Some(e) = self.expr(right, &[]) else { return Ok(None) };
        let value = match head {
            (_, None, _, 1) if self.operators(right)[0] == Kind::Seq => self.value(&e, &Scope::new(self.operators(right)[0])),
            (_, Some(Tok::LParen), Some(Tok::Var(x)), 4) => self.value(&e, &Scope { var: Some(x), ..Scope::new(Kind::Fun) }),
            (_, Some(Tok::Sub), _, 5) => self.row_sequence(&e).map(Val::Seq),
            _ => return Ok(None),
        };
        if !self.letters.borrow().is_empty() {
            return Ok(None);
        }
        Ok(match value.map_err(said)? {
            Val::Seq(s) => Some(format!("{}_(n)={}", written(name), say::formula(&s))),
            Val::Fun(f) if f.parts.is_empty() && head.3 == 4 => {
                let Some(Tok::Var(x)) = s.tok(2) else { return Ok(None) };
                Some(format!("{}({x})={}", written(name), say::engine(&f.rest, x)))
            }
            _ => None,
        })
    }

    /// 直交の列への射影の行か（内積の決まりと、内積の入った和・番号の付いた関数）
    fn projecting(&self, line: &str) -> bool {
        line.contains("@dot(") && (line.contains("(x)") || line.contains("@sum(")) && !line.trim_start().starts_with("@dot(") && self.pairing().is_some()
    }

    /// 変数も書いて使う `T(f)(x)` があるか（自分で決めた微分・積分。文書 41 の D7 の道が計算する）
    fn applied(&self, line: &str) -> bool {
        let Some(s) = Scan::new(line) else { return false };
        (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if self.rules.get(v).is_some_and(|r| !r.sums && (r.curried || r.general))) && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|e| s.tok(e + 1) == Some(&Tok::LParen)))
    }

    fn answer(&self, line: &str) -> Answer {
        if let Some((name, r)) = self.rules.iter().find(|(_, r)| r.lines.iter().any(|l| l == line)) {
            if r.weak {
                return Ok(None);
            }
            if r.sums {
                let sums = Shown { kind: format!("{} の定義（f に、式の決まった関数を渡して使います。内積は 1 つずつ正確に積分します）", say::name_text(name)), defines: Some(name.clone()), ..Shown::default() };
                return Ok(Some(Out::Shown(sums)));
            }
            if r.curried {
                return Ok(curried(line).map(|t| Out::Text(t, Vec::new())));
            }
            // 値が数 1 つの $E(f)=\int_0^1f(x)\,dx$・線型でない $f(x)^2$ は、関数を受け取る一般の定義（文書 29）のまま
            if r.general && !matches!(self.shape(&Oper::Named(name.clone()), r.kind), Ok(Val::Fun(f)) if f.linear() && f.rest.is_zero() && fun::facts(&f).finite.is_none()) {
                return Ok(None);
            }
            return self.describe(name).map(|s| Some(Out::Shown(Shown { defines: Some(name.clone()), ..s })));
        }
        if let Some((name, (s, _))) = self.seqs.iter().find(|(_, s)| s.1 == line).filter(|_| line.contains('…')) {
            let s = s.clone()?;
            return Ok(Some(Out::Text(format!("{}_(n)={}", written(name), say::formula(&s)), vec![format!("… の規則は {}ₙ = {}（n は {} から）と読みました", screen_name(name), say::term_text(&s.tail), self.start)])));
        }
        if let Some(t) = self.derived(line)? {
            return Ok(Some(Out::Text(t, Vec::new())));
        }
        if let Some(out) = self.worded(line)? {
            return Ok(Some(out));
        }
        if let Some(out) = self.norm_row(line)? {
            return Ok(Some(out));
        }
        if let Some(t) = self.lengths_of_functions(line)? {
            return Ok(Some(Out::Text(t, vec!["長さは、上の行で決めた内積の ‖f‖ = √⟨f, f⟩".into()])));
        }
        if let Some(t) = curried(line).filter(|_| self.applied(&curried(line).unwrap_or_default())) {
            return Ok(Some(Out::Text(t, Vec::new())));
        }
        if let Some(out) = self.product_row(line)? {
            return Ok(Some(out));
        }
        if let Some(out) = self.sum_row(line) {
            return Ok(Some(out));
        }
        if self.projecting(line) {
            return self.statement(line);
        }
        let space = ["@ker", "Im "].iter().any(|w| line.trim_start().starts_with(w)) && !self.operators(line).is_empty();
        if !(self.decided(line) || space) || self.applied(line) {
            return Ok(None);
        }
        let named = |curried: bool| self.rules.iter().any(|(n, r)| r.curried == curried && crate::generic::uses(line, n));
        match self.statement(line) {
            // 今までの道が読むかもしれない行
            Err(_) if named(true) && !named(false) => Ok(None),
            // ほかの命令の中の D(x^3) は、計算した式に。一般の定義としても読める作用素だけの行は、今までの道へ
            Err(e) => match self.inside(line) {
                Some(t) => Ok(Some(Out::Text(t, Vec::new()))),
                None if self.rules.iter().all(|(n, r)| r.general || !crate::generic::uses(line, n)) => Ok(None),
                None => Err(e),
            },
            r => r,
        }
    }

    /// 命令の中の作用素の呼び出しを、計算した式に替えた文
    fn inside(&self, line: &str) -> Option<String> {
        let s = Scan::new(line)?;
        if !line.contains('@') {
            return None;
        }
        let var = self.variable(line).ok()?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let own = matches!(s.tok(k), Some(Tok::Var(v)) if self.rules.get(v).is_some_and(|r| r.kind == Kind::Fun)) && s.tok(k + 1) == Some(&Tok::LParen);
            if !own || s.start(k) < from {
                continue;
            }
            let end = s.close(k + 1)?;
            let e = self.expr(&s.chars(s.start(k), s.end(end)), &[])?;
            let f = function(&self.value(&e, &Scope { var: Some(&var), ..Scope::new(Kind::Fun) }).ok()?).ok().filter(|f| f.parts.is_empty())?;
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("({})", say::engine(&f.rest, &var)));
            from = s.end(end);
        }
        out.push_str(&s.chars(from, s.len()));
        (from > 0).then_some(out)
    }

    /// 自分で決めた関数の内積があるときの長さ `@norm(x^2)` を、`sqrt(@dot(x^2,x^2))` に
    fn lengths_of_functions(&self, line: &str) -> Answer2 {
        if !line.contains("@norm(") {
            return Ok(None);
        }
        let Some(rule) = self.pairing() else { return Ok(None) };
        let line = self.inside(line).unwrap_or_else(|| line.to_string());
        let Some(s) = Scan::new(&line) else { return Ok(None) };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "norm") || s.start(k) < from {
                continue;
            }
            let Some(end) = s.close(k + 1) else { return Ok(None) };
            let inner = s.chars(s.end(k + 1), s.start(end));
            let names = Scan::new(&inner).map(|s| s.names()).unwrap_or_default();
            // 関数の名前・x の式だけ（点・行列・数の長さは、今までどおり）
            if !names.iter().any(|n| rule.is_var(n) || self.is_function(n)) {
                return Ok(None);
            }
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("sqrt(@dot({inner},{inner}))"));
            from = s.end(end);
        }
        out.push_str(&s.chars(from, s.len()));
        Ok((from > 0).then_some(out))
    }

    /// 作用素を使う行の全部
    fn statement(&self, line: &str) -> Answer {
        let line = quantified(line);
        if let Some(out) = self.space_row(line)? {
            return Ok(Some(out));
        }
        if let Some(out) = self.matrix_row(line)? {
            return Ok(Some(out));
        }
        if let Some(out) = self.paired(line)? {
            return Ok(Some(out));
        }
        // ≠ は、= の答えの逆
        if let Some([l, r]) = split_outside(line, '≠').filter(|v| v.len() == 2).as_deref() {
            return Ok(self.statement(&format!("{}={}", l.text, r.text))?.map(|o| match o {
                Out::Shown(s) => {
                    let kind = match (s.kind.strip_prefix("成り立つ（真）"), s.kind.strip_prefix("成り立たない（偽）")) {
                        (Some(t), _) => format!("成り立たない（偽）{t}"),
                        (_, Some(t)) => format!("成り立つ（真）{}", t.replace("反例: ", "例: ")),
                        _ => s.kind.clone(),
                    };
                    Out::Shown(Shown { kind, ..s })
                }
                o => o,
            }));
        }
        let kinds = self.operators(line);
        let kind = kinds.first().copied().unwrap_or(Kind::Fun);
        if kinds.iter().any(|k| *k != kind) {
            return Err("数列の作用素と、関数の作用素が混ざっています".into());
        }
        let var = if kind == Kind::Fun { self.variable(line).map_err(said)? } else { String::new() };
        // 決まっていない関数 p の呼び出し p(x+1)
        let more: Vec<String> = if kind == Kind::Fun { self.unknowns(line) } else { Vec::new() };
        let Some((exprs, rels)) = self.chain(line, &more) else { return Ok(None) };
        let scope = Scope { var: Some(&var), open: true, ..Scope::new(kind) };
        // y = D(x^3)
        if let ([Expr::Var(y), e], [Rel::Eq], Kind::Fun) = (exprs.as_slice(), rels.as_slice(), kind) {
            if matches!(y.as_str(), "y" | "z") && *y != var {
                let f = self.value(e, &scope).and_then(|v| function(&v)).map_err(said)?;
                if f.parts.is_empty() {
                    return Ok(Some(Out::Text(format!("{y}={}", say::engine(&f.rest, &var)), Vec::new())));
                }
                return Err("決まっていない関数のままでは、グラフは描けません（x の式か、f(x) = … で決めた関数を渡してください）".into());
            }
        }
        // 項ごとの等式 S(T(a))_n = a_n
        let general = kind == Kind::Seq && !self.params.contains_key("n") && Scan::new(line).is_some_and(|s| s.names().iter().any(|n| n == "n"));
        let value = |e: &Expr| if general { self.row_sequence(e).map(Val::Seq) } else { self.value(e, &scope) };
        let values = exprs.iter().map(value).collect::<Result<Vec<_>, _>>();
        let values = match values {
            Ok(v) => v,
            Err(fun::Halt::Curved) if kind == Kind::Fun && !rels.is_empty() => return self.sampled(&exprs, &rels, &var).map(Some),
            Err(h) => return Err(said(h)),
        };
        if let [v] = values.as_slice() {
            return self.single(line, v, kind, &var).map(Some);
        }
        // 漸化式で決めた数列の項は、値を今までの道で
        let stepped = values.iter().any(|v| matches!(v, Val::Num(t) if seq::letters(t).iter().any(|(_, l)| self.recursive(&l.0))));
        if stepped || rels.iter().any(|r| *r != Rel::Eq) {
            let texts: Option<Vec<String>> = values.iter().map(|v| if let Val::Num(t) = v { seq::letters(t).iter().all(|(_, l)| self.recursive(&l.0)).then(|| to_engine(t)) } else { None }).collect();
            let Some(texts) = texts else { return Err("作用素の等式は = と ≠ だけ読めます".into()) };
            let mut out = texts[0].clone();
            for (r, t) in rels.iter().zip(&texts[1..]) {
                let sign = match r {
                    Rel::Eq => "=",
                    Rel::Lt => "<",
                    Rel::Le => "<=",
                    Rel::Gt => ">",
                    Rel::Ge => ">=",
                };
                out.push_str(&format!("{sign}{t}"));
            }
            return Ok(Some(Out::Text(out, Vec::new())));
        }
        let mut open = false;
        let mut said_true = String::new();
        for k in 0..rels.len() {
            let j = self.compare(&values[k], &values[k + 1], kind, &var)?;
            match j {
                Judged::True(t) => said_true = t,
                Judged::False(t) => return Ok(Some(Out::Shown(Shown { kind: format!("成り立たない（偽）。{t}"), picture: self.compared(&values, kind), ..Shown::default() }))),
                Judged::Unknown => open = true,
            }
        }
        let kind_text = if open { "真か偽か、この方法では決められません".into() } else { format!("成り立つ（真）。{said_true}") };
        Ok(Some(Out::Shown(Shown { kind: kind_text, picture: self.compared(&values, kind), ..Shown::default() })))
    }

    /// 行の中の、決めていない関数の文字
    fn unknowns(&self, line: &str) -> Vec<String> {
        Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| read::is_function_letter(n) && !self.params.contains_key(n) && !self.rules.contains_key(n)).collect()
    }

    /// 線型でない式の等式: 多項式を入れて、外れる例を探す
    fn sampled(&self, exprs: &[Expr], rels: &[Rel], var: &str) -> Result<Out, String> {
        let names: Vec<String> = {
            let mut v = Vec::new();
            exprs.iter().for_each(|e| {
                e.collect_vars(&mut v);
                v.extend(e.primes().into_iter().map(|p| p.0));
            });
            v.sort();
            v.dedup();
            v.into_iter().filter(|n| read::is_function_letter(n) && !self.rules.contains_key(n) && !self.params.contains_key(n)).collect()
        };
        if let ([l, r], [Rel::Eq]) = (exprs, rels) {
            let sides = |at: &[(String, crate::exact::poly::Poly)]| -> Result<(Fun, Fun), fun::Halt> {
                let given: BTreeMap<String, Fun> = at.iter().map(|(n, p)| (n.clone(), Fun::poly(p))).collect_tree();
                let scope = Scope { var: Some(var), given: &given, ..Scope::new(Kind::Fun) };
                let one = |e: &Expr| self.value(e, &scope).and_then(|v| function(&v));
                Ok((one(l)?, one(r)?))
            };
            if let Some(m) = fun::counterexample(&names, &sides) {
                return Ok(Out::Shown(Shown { kind: format!("成り立たない（偽）。{}", say::missed(&m, var)), ..Shown::default() }));
            }
        }
        Ok(Out::Shown(Shown { kind: "真か偽か、この方法では決められません（線型でない式なので、x の多項式をいくつか入れて調べただけです）".into(), ..Shown::default() }))
    }

    /// 等式の無い行の値
    fn single(&self, line: &str, v: &Val, kind: Kind, var: &str) -> Result<Out, String> {
        Ok(match v {
            // 漸化式で決めた数列の項は、a_(4) のまま今までの道へ
            Val::Num(t) if seq::letters(t).iter().all(|(_, l)| self.recursive(&l.0)) => Out::Text(to_engine(t), Vec::new()),
            Val::Num(t) => Out::Shown(Shown { kind: format!("{} 番目の項は {}", say::index_of(line), say::term_text(t)), ..Shown::default() }),
            // t だけの式は、今までの道では曲線の媒介変数の式
            Val::Fun(f) if f.parts.is_empty() && var != "x" => Out::Shown(Shown { kind: format!("関数の式 {}", say::function_text(&f.rest, var)), ..Shown::default() }),
            Val::Fun(f) if f.parts.is_empty() => Out::Text(say::engine(&f.rest, var), Vec::new()),
            Val::Fun(f) => {
                let t = fun::text(f, var).ok_or("式の形で書けません")?;
                Out::Shown(Shown { kind: format!("関数の式 {t}（どの {} でも）", self.unknown_names()), ..Shown::default() })
            }
            Val::Seq(s) => {
                let picture = say::values(s).map(|v| Picture::Terms { start: s.start, series: vec![(say::tidy(line), v)] });
                Out::Shown(Shown { kind: format!("数列 {}", say::list(s)), notes: say::general(s).into_iter().collect(), picture, ..Shown::default() })
            }
            Val::Op(o) => {
                let mut s = self.facts(o, kind)?;
                s.kind = format!("{}の作用素 {} = {}", say::KINDS[usize::from(kind == Kind::Fun)], say::tidy(line), s.kind);
                Out::Shown(s)
            }
        })
    }

    fn unknown_names(&self) -> String {
        self.letters.borrow().iter().map(|n| screen_name(n)).collect::<Vec<_>>().join(", ")
    }

    fn compare(&self, l: &Val, r: &Val, kind: Kind, var: &str) -> Result<Judged, String> {
        let op = |v: &Val| match v {
            Val::Op(o) => Some(o.clone()),
            Val::Num(t) => Some(Oper::Times(Box::new(Val::Num(t.clone())))),
            _ => None,
        };
        let (l, r, whole) = match (l, r) {
            (Val::Op(_), _) | (_, Val::Op(_)) => {
                let (Some(a), Some(b)) = (op(l), op(r)) else { return Err("作用素と、数列・関数は比べられません（作用素に a や p を渡してください）".into()) };
                let shape = |o: &Oper| self.shape(o, kind).map_err(said);
                (shape(&a)?, shape(&b)?, true)
            }
            _ => (l.clone(), r.clone(), false),
        };
        let zero = |v: Val, other: &Val| if let (true, Val::Seq(s)) = (is_zero(&v), other) { Val::Seq(Seq::zero(s.start)) } else { v };
        let (l, r) = (zero(l.clone(), &r), zero(r, &l));
        match (&l, &r) {
            (Val::Seq(a), Val::Seq(b)) => {
                let names: Vec<String> = a.names().union(&b.names()).map(|n| screen_name(n)).collect();
                let all = if names.is_empty() { "すべての項が等しい".to_string() } else { format!("どの数列 {} でも、すべての項が等しい", names.join(", ")) };
                Ok(match a.same(b)? {
                    Verdict::True => Judged::True(if whole { "どの数列に掛けても、すべての項が等しい".into() } else { all }),
                    // 漸化式で決めた数列は、好きな数列に替えられないので、例を入れて偽とは言えない
                    Verdict::False { example, .. } if example.iter().any(|e| self.recursive(&e.0)) => Judged::Unknown,
                    Verdict::False { at, left, right, example } => Judged::False(say::differs(at, &left, &right, &example, a.start)),
                    Verdict::Unknown => Judged::Unknown,
                })
            }
            (Val::Fun(_) | Val::Num(_), Val::Fun(_) | Val::Num(_)) => {
                let (a, b) = (function(&l).map_err(said)?, function(&r).map_err(said)?);
                let minus = b.scale(&-Rat::ONE).and_then(|b| a.add(&b)).map_err(said)?;
                let names: Vec<String> = a.names().union(&b.names()).cloned().collect();
                let shown = names.iter().map(|n| screen_name(n)).collect::<Vec<_>>().join(", ");
                Ok(match minus.vanishes() {
                    Some(true) if whole => Judged::True("どの多項式に掛けても等しい".into()),
                    Some(true) if names.is_empty() => Judged::True("左右は同じ式".into()),
                    Some(true) => Judged::True(format!("どの多項式 {shown} でも等しい")),
                    Some(false) => {
                        let sides = |at: &[(String, crate::exact::poly::Poly)]| {
                            let fill = |f: &Fun| at.iter().try_fold(f.clone(), |f, (n, p)| f.given(n, &Fun::poly(p)));
                            Ok((fill(&a)?, fill(&b)?))
                        };
                        fun::counterexample(&names, &sides).map_or(Judged::Unknown, |m| Judged::False(say::missed(&m, var)))
                    }
                    None => Judged::Unknown,
                })
            }
            _ => Err("左辺と右辺の種類（数列・関数・数）が違います".into()),
        }
    }

    /// 比べた 2 つの数列の図（決まった数列だけ）
    fn compared(&self, values: &[Val], kind: Kind) -> Option<Picture> {
        if kind != Kind::Seq {
            return None;
        }
        let series: Vec<(String, Vec<f64>)> = values.iter().zip(["左辺", "右辺", "3 つ目"]).filter_map(|(v, n)| if let Val::Seq(s) = v { Some((n.to_string(), say::values(s)?)) } else { None }).collect();
        (series.len() == values.len()).then_some(Picture::Terms { start: self.start, series })
    }
}

type Answer2 = Result<Option<String>, String>;

enum Judged {
    True(String),
    False(String),
    Unknown,
}

/// 数の差が 0 か
fn number_same(a: &Term, b: &Term) -> Option<bool> {
    let d = commands::expand(&sub(a.clone(), b.clone()));
    if let Some(r) = d.as_rat() {
        return Some(num::sign(r) == 0);
    }
    match vanish::decide(&d, &seq::index(), &[], &Default::default()) {
        Zero::Always(_) => Some(true),
        Zero::Never(..) => Some(false),
        Zero::Unknown => None,
    }
}

impl World<'_> {
    /// 行列の書き方 `{repr}(D,4)`（$[D]_4$）を、基底 $1,x,x^2,\dots$・$e_1,e_2,\dots$ での行列の左上の成分に
    fn matrix_row(&self, line: &str) -> Answer {
        if !line.contains("{repr}") {
            return Ok(None);
        }
        let Some(s) = Scan::new(line) else { return Ok(None) };
        let (mut out, mut from) = (String::new(), 0);
        let mut notes: Vec<String> = Vec::new();
        for k in 0..s.len_tokens() {
            if !matches!(s.tok(k), Some(Tok::Var(v)) if v == "repr") || s.tok(k + 1) != Some(&Tok::LParen) {
                continue;
            }
            let Some(end) = s.close(k + 1) else { return Ok(None) };
            let args = s.arguments(k + 1, end);
            let [t, n] = args.as_slice() else { return Ok(None) };
            let Some(kind) = self.operators(t).first().copied() else { return Ok(None) };
            let Some(Ok(Val::Num(n))) = self.expr(n, &[]).map(|e| self.value(&e, &Scope::new(kind))) else { return Ok(None) };
            let Some(n) = fun::integer(&n).filter(|n| (1..=30).contains(n)) else { return Err("[T]ₙ の大きさ n は、1 から 30 の整数にしてください".into()) };
            let Some(e) = self.expr(t, &[]) else { return Ok(None) };
            let Val::Op(o) = self.value(&e, &Scope::new(kind)).map_err(said)? else { return Err("[T]ₙ の T は、作用素にしてください".into()) };
            const SHAPE: &str = "この作用素の行列は、式で決められません（線型でないか、書き方が足りません）";
            let m: Vec<Vec<Rat>> = match self.shape(&o, kind) {
                Ok(Val::Seq(s)) => s.banded("a").and_then(|b| b.corner(n as usize)).ok_or(SHAPE)?,
                Ok(Val::Fun(f)) if f.rest.is_zero() && !f.parts.is_empty() && f.linear() => fun::corner(&f, "p", n as usize).map_err(said)?.0,
                Ok(Val::Fun(f)) if f.rest.is_zero() && f.parts.is_empty() => vec![vec![Rat::ZERO; n as usize]; n as usize],
                Ok(_) | Err(fun::Halt::Curved) => return Err(SHAPE.into()),
                Err(h) => return Err(said(h)),
            };
            let text = m.iter().map(|r| r.iter().map(|c| to_engine(&Term::Num(c.clone()))).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";");
            let basis = if kind == Kind::Fun { "1, x, x², …" } else { "e₁, e₂, …（1 つの項だけ 1 の数列）" };
            let told = format!("基底 {basis} での終わりの無い行列の、左上 {n}×{n} だけ（切ると、積・固有値は元の作用素と違うことがある）");
            if !notes.contains(&told) {
                notes.push(told);
            }
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("⟦{text}⟧"));
            from = s.end(end);
        }
        if from == 0 {
            return Ok(None);
        }
        out.push_str(&s.chars(from, s.len()));
        Ok(Some(Out::Text(out, notes)))
    }
}

/// 頭の `∀a∈ℓ²`・`∀p` を外した文
fn quantified(line: &str) -> &str {
    let mut l = line.trim();
    while let Some(rest) = l.strip_prefix("@forall(") {
        let cs: Vec<char> = l.chars().collect();
        let Some(end) = crate::views::matching(&cs, 7) else { break };
        let var = rest.split(['∈', ')', ',']).next().unwrap_or_default().trim();
        // 動く範囲は、反例に使う数列（有限個だけ 0 でない）・多項式の全部が入る空間だけ
        let room: String = cs[8..end].iter().filter(|c| **c != ' ').collect::<String>().split_once('∈').map(|p| p.1.to_string()).unwrap_or_default();
        if var.chars().count() != 1 || !(room.is_empty() || room.starts_with("{ell}") || ["c_0", "c_(0)", "c_00", "c_(00)", "ℝ@gauss(x)"].contains(&room.as_str())) {
            break;
        }
        let at: usize = cs[..=end].iter().map(|c| c.len_utf8()).sum();
        l = l[at..].trim();
    }
    let cs: Vec<char> = l.chars().collect();
    if cs.first() == Some(&'(') && crate::views::matching(&cs, 0) == Some(cs.len() - 1) && l.contains('=') {
        return l[1..l.len() - 1].trim();
    }
    l
}

/// `(Tf)(x)` を `T(f)(x)` に（変わらなければ None）
fn curried(line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let (Some(Tok::LParen), Some(Tok::Var(t)), Some(Tok::Var(f)), Some(Tok::RParen), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)) else { continue };
        if !t.starts_with(|c: char| c.is_ascii_uppercase()) || !read::is_function_letter(f) {
            continue;
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("{}({})", written(t), written(f)));
        from = s.end(k + 3);
    }
    if from == 0 {
        return None;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = shown(row.source) else { return Ok(Shaped::No) };
    note(&s.uses, row.params);
    if let Some(n) = &s.defines {
        crate::expand::mark_def_line(n, Some(s.kind.clone()));
    }
    crate::expand::set_kind(s.kind.clone());
    let mut out = Scene::new(s.kind.clone());
    s.notes.iter().for_each(|n| out.note(n.clone()));
    if let Some(p) = s.picture.as_ref().filter(|_| row.draw) {
        draw::picture(row, p, &mut out);
    }
    Ok(Shaped::Scene(out))
}

/// 右下の式（答えは行の下に書く）
pub(crate) fn report(source: &str) -> Option<Report> {
    shown(source).map(|_| Report::new(Outcome::NotFound("答えは式の下に書きました".into())))
}
