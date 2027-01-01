//! 値の決まる写像を、条件で定義する行（文書 36 の RG5）: `y=g(x):⇔y^(3)+y=x`・`g(x)=y:⇔…`・`d=g(a,b):⇔…`。条件 φ(x, y) を満たす y が
//! ちょうど 1 つかを調べ、決まれば名前 g を**ふつうの定義** `g(x)=…` に替える。描く・計算する道は、ふつうの定義しか見ない。
//!
//! - 入口は [`open`]（`generic::open` の頭）。条件の行が 1 つも無ければ、字の並びだけ見てすぐ帰る。真偽の定義 `P(x):⇔…` は受けない
//! - 数の写像は [`real`]: 式で解ければその式、解けなければ根の節（`relation/implicit.rs`）。整数の写像は [`whole`]。点・行列・集合を渡す写像は、
//!   渡した値ごとに [`given`] が条件を解く。最大公約数・上限・逆行列といった名前は、どこも知らない
//! - 答えは 4 通り: 1 つに決まる・2 つ以上ある・無い x がある・決められない（文は [`say`]）。値を勝手に選ばない
//! - これから読む行が条件の行なら `@condmap(番号)` に替え、`views/condition_maps.rs` が答え（[`shown`]）と絵を描く
//! - テストは `core/tests/condition_maps.rs`

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;

use crate::eval::Params;
use crate::expand::pretty_name;
use crate::generic::Scan;
use crate::parser::{Formula, Rel, Tok};

mod given;
mod inverse;
pub(crate) use inverse::MARK as INVERSE;
mod moebius;
mod points;
mod real;
mod say;
mod text;
pub(crate) mod whole;

/// 条件の行（と、1 つに決まらない写像を使う行）の答え
#[derive(Debug, Clone, Default)]
pub(crate) struct Shown {
    pub name: String,
    pub kind: String,
    pub notes: Vec<String>,
    /// 写像を決める行か（使うだけの行なら偽）
    pub defines: bool,
    /// 使ったスライダーと定義
    pub uses: Vec<String>,
    /// 1 つに決めるために行の終わりに足せる条件（ボタンの文と LaTeX）
    pub extra: Vec<(String, String)>,
    pub picture: Option<Picture>,
}

/// 縦線の判定の絵（数から数への写像）
#[derive(Debug, Clone)]
pub(crate) struct Picture {
    /// 条件を、横 x・縦 y の文字にした文
    pub text: String,
    /// 利用者の書いた、引数と値の文字
    pub names: (String, String),
    /// 1 つに決まらないと分かった条件か（1 個だけの所でも、値 `g(5)=…` とは書かない）
    pub many: bool,
    /// 候補の枝を薄く描くだけ（使う行）
    pub faint: bool,
}

/// 条件の行 1 つ
#[derive(Debug, Clone)]
struct Map {
    name: String,
    args: Vec<String>,
    value: String,
    body: String,
    line: String,
}

/// 写像 1 つの答え
struct Answer {
    map: Map,
    /// 導いた定義の行
    definition: Option<String>,
    shown: Shown,
    /// 定義の無い写像を使う行が言う理由
    why: String,
    /// 点・行列・集合を渡して、値を 1 つずつ解く写像
    by_value: Option<given::Kind>,
    /// 値のある所（全部の数と分かっていれば無い）
    domain: Option<Formula>,
    /// 値が 1 つより多くはないと分かっているか
    sure: bool,
    /// どの引数にも値があると分かっているか
    total: bool,
    sliders: Vec<String>,
}

thread_local! {
    static DEPENDS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
    static KNOWN: RefCell<Vec<(String, Rc<Answer>)>> = const { RefCell::new(Vec::new()) };
    /// 条件を調べている途中か（その中で読む行は、条件の行をもう持たない）
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

/// 書き直した行 `@condmap(番号)` の答え
pub(crate) fn shown(source: &str) -> Option<Shown> {
    SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// 条件の文 φ(x, y) の、x を決めたときの y を数で探すもの（縦線の判定の絵）
pub(crate) fn cutter(text: &str, params: &Params, near: [f64; 2]) -> Option<impl Fn(f64) -> Vec<f64> + use<>> {
    let f = crate::parser::parse_formula(text, &crate::expand::names()).ok()?;
    let c = real::Cutter::new(&f, &["x"], "y", params, near)?;
    Some(move |x: f64| c.at(&[x]))
}

/// 行を読んだ後に、条件の行を通して使ったスライダーを数える
pub(crate) fn explain() {
    DEPENDS.with(|d| crate::expand::note_params(&d.borrow()));
}

fn remember(line: &str, s: Shown) -> String {
    // 数字だけの番号（字にすると、スライダーの名前と読まれる）
    let n = line.bytes().chain(s.kind.bytes()).chain(s.notes.iter().flat_map(|n| n.bytes())).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("@condmap({})", n % 1_000_000_007);
    SHOWN.with(|x| x.borrow_mut().push((key.clone(), s)));
    key
}

/// 条件の行 `y=g(x):⇔φ`・`g(x)=y:⇔φ`・`g(x):=∃!y φ`（`g(x):=@unique(y…)φ` で届く）を読む
fn read(line: &str) -> Option<Map> {
    if let Some((head, body)) = line.split_once(":⇔") {
        let s = Scan::new(head)?;
        let to = s.len_tokens();
        let eq = (0..to).find(|&k| s.tok(k) == Some(&Tok::Rel(Rel::Eq)) && s.around(k).is_empty())?;
        let call = |a: usize, b: usize| -> Option<(String, Vec<String>)> {
            let (Some(Tok::Var(name)), Some(Tok::LParen)) = (s.tok(a), s.tok(a + 1)) else { return None };
            let end = s.close(a + 1).filter(|e| e + 1 == b)?;
            Some((name.clone(), letters(&s, a + 1, end)?))
        };
        let letter = |a: usize, b: usize| if let (Some(Tok::Var(v)), true) = (s.tok(a), b == a + 1) { Some(v.clone()) } else { None };
        let ((name, args), value) = match (call(0, eq), letter(eq + 1, to)) {
            (Some(c), Some(v)) => (c, v),
            _ => (call(eq + 1, to)?, letter(0, eq)?),
        };
        return made(line, name, args, value, body);
    }
    let (head, body) = line.split_once(":=@unique(")?;
    let s = Scan::new(head)?;
    let (Some(Tok::Var(name)), Some(Tok::LParen)) = (s.tok(0), s.tok(1)) else { return None };
    let args = letters(&s, 1, s.close(1).filter(|e| e + 1 == s.len_tokens())?)?;
    // 括弧の中は `y` か `y∈S`
    let mut depth = 1;
    let at = body
        .char_indices()
        .find(|(_, c)| {
            depth += i32::from("([⦃".contains(*c)) - i32::from(")]⦄".contains(*c));
            depth == 0
        })?
        .0;
    let (bind, rest) = (&body[..at], body[at + 1..].trim());
    // 閉区間・半直線は `y,0,∞` で届く
    let parts: Vec<&str> = bind.split(',').map(str::trim).collect();
    let (v, range) = match (bind.split_once('∈'), parts.as_slice()) {
        (Some((v, s)), _) => (v, Some(format!("∈{s}"))),
        (None, [v, lo, hi]) => (*v, Some(format!("∈[{lo},{hi}{}", if hi.contains('∞') { ')' } else { ']' }).replace("[-∞", "(-∞"))),
        _ => (bind, None),
    };
    let v = Scan::new(v).and_then(|s| if let (Some(Tok::Var(v)), 1) = (s.tok(0), s.len_tokens()) { Some(v.clone()) } else { None })?;
    let body = match range {
        Some(r) => format!("{}{r}∧({rest})", crate::views::written(&v)),
        None => rest.to_string(),
    };
    made(line, name.clone(), args, v, &body)
}

fn letters(s: &Scan, open: usize, close: usize) -> Option<Vec<String>> {
    let one = |a: &String| Scan::new(a).and_then(|s| if let (Some(Tok::Var(v)), 1) = (s.tok(0), s.len_tokens()) { Some(v.clone()) } else { None });
    s.arguments(open, close).iter().map(one).collect()
}

fn made(line: &str, name: String, args: Vec<String>, value: String, body: &str) -> Option<Map> {
    let distinct: BTreeSet<&String> = args.iter().chain([&name, &value]).collect();
    // 外側のコンマ `x=y^2, y≥0` は「かつ」
    let parts: Vec<String> = crate::views::split_args(body.trim())?.into_iter().map(|a| a.text).filter(|t| !t.trim().is_empty()).collect();
    let parts: Vec<String> = parts.iter().map(|p| scoped(p)).collect();
    let body = if parts.len() > 1 { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") } else { parts.concat() };
    (distinct.len() == args.len() + 2 && !body.is_empty()).then(|| Map { name, args, value, body, line: line.trim().into() })
}

/// $\forall x\in A\,(x\le u)\Rightarrow m\le u$ の括弧は、∀ の中身の全体と読む（`@forall(x∈A) (x<=u)⇒m<=u` → `(@forall(x∈A) (x<=u))⇒m<=u`）。
/// 行の文の読みでは中身が終わりまで続くので、条件の行の中でだけ括弧で囲む
fn scoped(text: &str) -> String {
    let mut cs: Vec<char> = text.chars().collect();
    let begins = |cs: &[char], k: usize, w: &str| cs[k..].iter().take(w.len()).collect::<String>() == w;
    for k in (0..cs.len()).rev() {
        let Some(w) = ["@forall(", "@exists(", "@unique("].into_iter().find(|w| begins(&cs, k, w)) else { continue };
        let blank = |cs: &[char], from: usize| (from..cs.len()).find(|&j| cs[j] != ' ').unwrap_or(cs.len());
        let Some(end) = crate::views::matching(&cs, k + w.len() - 1) else { continue };
        let open = blank(&cs, end + 1);
        let Some(close) = (cs.get(open) == Some(&'(')).then(|| crate::views::matching(&cs, open)).flatten() else { continue };
        let states = cs[open..close].iter().any(|c| "=<>≤≥≠∈∉∣⇒∧∨".contains(*c));
        if states && cs.get(blank(&cs, close + 1)).is_some_and(|c| "⇒⇔∧∨".contains(*c)) {
            // 足した括弧は、外の ∀ の中身の括弧と見ない（別の字にしておく）
            cs.insert(close + 1, '⟯');
            cs.insert(k, '⟮');
        }
    }
    cs.into_iter().map(|c| if c == '⟮' { '(' } else if c == '⟯' { ')' } else { c }).collect()
}

/// 条件の行かもしれないか（字の並びだけの早い見分け）
fn maybe(line: &str) -> bool {
    line.split_once(":⇔").is_some_and(|(h, _)| h.contains('=') && h.contains('(')) || line.contains(":=@unique(")
}

/// 条件を調べる間、ほかの行を定義として入れて `f` を呼ぶ。`rows` は一緒に読む文（文の定義の展開などを通す）
fn with_sheet<T>(others: &str, rows: &mut [String], params: &Params, f: impl FnOnce(&[String]) -> T) -> Result<T, String> {
    let typed = rows.to_vec();
    let before = FRAGMENT.replace(true);
    let opened = crate::generic::install(others, rows, params);
    FRAGMENT.set(before);
    let _d = opened?;
    // 条件 ‖P−A‖=‖P−B‖ は、真偽を答える行ではない
    for (row, old) in rows.iter_mut().zip(typed) {
        if crate::derivatives::answered(row).is_some() {
            *row = old;
        }
    }
    Ok(f(rows))
}

thread_local! {
    static FRAGMENT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 定義の右辺の条件だけを、行として開いている間か。条件 $d\mid a\land d\mid b$ の文字は引数と値なので、「どの整数でも」の主張と読まない
pub(crate) fn fragment() -> bool {
    FRAGMENT.get()
}

/// 条件を調べる間の印（途中で帰っても外れる）
struct Busy;

impl Busy {
    fn enter() -> Busy {
        BUSY.set(true);
        Busy
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.set(false);
    }
}

/// 式の一覧の行 `src` と、これから読む行 `rows` の、条件で決めた写像を定義に替える。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    if BUSY.get() {
        return Ok(None);
    }
    SHOWN.with(|s| s.borrow_mut().clear());
    DEPENDS.with(|d| d.borrow_mut().clear());
    let all = || src.lines().chain(rows.iter().map(String::as_str));
    // 式の中の逆関数 f⁻¹(3)・g(g⁻¹(x)) も、条件 f(y) = x で決まる写像（文書 36 の RG9）
    let inverted = all().any(inverse::maybe);
    if !inverted && !all().any(maybe) {
        return Ok(None);
    }
    let _busy = Busy::enter();
    if inverted {
        if let Some((new, made)) = inverse::written(src, rows, params) {
            rows.clone_from_slice(&made);
            return crate::expand::isolated(|| opened(&new, rows, params)).map(|out| Some(out.unwrap_or(new)));
        }
        if !all().any(maybe) {
            return Ok(None);
        }
    }
    crate::expand::isolated(|| opened(src, rows, params))
}

fn opened(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let mut lines: Vec<String> = Vec::new();
    for l in src.lines().map(str::trim).chain(rows.iter().map(|r| r.trim())).filter(|l| !l.is_empty()) {
        if !lines.iter().any(|x| x == l) {
            lines.push(l.to_string());
        }
    }
    let row = |l: &str| if maybe(l) { read(l) } else { None };
    let mut maps: Vec<Map> = Vec::new();
    for m in lines.iter().filter_map(|l| row(l)) {
        if !maps.iter().any(|x| x.name == m.name) {
            maps.push(m);
        }
    }
    if maps.is_empty() {
        return Ok(None);
    }
    let plain: Vec<String> = lines.iter().filter(|l| row(l).is_none()).cloned().collect();
    // ほかの写像を使う条件は、その写像を先に
    let mut order: Vec<Map> = Vec::new();
    while !maps.is_empty() {
        let uses = |m: &Map, n: &str| Scan::new(&m.body).is_some_and(|s| s.uses(n).next().is_some());
        let k = (0..maps.len()).find(|&k| !maps.iter().enumerate().any(|(j, o)| j != k && uses(&maps[k], &o.name))).unwrap_or(0);
        order.push(maps.remove(k));
    }
    let mut answers: Vec<Rc<Answer>> = Vec::new();
    for m in order {
        // 一覧の行とだけ比べる（これから読む `f(x)=1` は、f を使う方程式）
        let taken = params.contains_key(&m.name) || src.lines().any(|l| row(l).is_none() && defines(l.trim(), &m.name));
        let a = if taken { Rc::new(refused(m, "はほかの行で定義しています。別の名前にしてください")) } else { answer(m, &plain, &answers, params) };
        answers.push(a);
    }
    let depend = |a: &Answer| DEPENDS.with(|d| d.borrow_mut().extend(a.sliders.iter().cloned()));
    let sheet: Vec<String> = plain.iter().cloned().chain(answers.iter().filter_map(|a| a.definition.clone())).collect();
    let mut out: Vec<String> = Vec::new();
    for l in src.lines().map(str::trim).filter(|l| !l.is_empty() && row(l).is_none()) {
        // 使えない写像を使う行の誤りは、その行を読むときに出る
        out.push(used(l, &answers, &sheet, params).ok().and_then(|u| u.text).unwrap_or_else(|| l.to_string()));
    }
    out.extend(answers.iter().filter_map(|a| a.definition.clone()));
    for r in rows.iter_mut() {
        let l = r.trim().to_string();
        if let Some(m) = row(&l) {
            let a = answers.iter().find(|a| a.map.name == m.name).ok_or("内部エラー: 条件の行")?;
            depend(a);
            if a.map.line != l {
                return Err(format!("{} はほかの行で定義しています。別の名前にしてください", pretty_name(&m.name)));
            }
            *r = remember(&l, a.shown.clone());
            continue;
        }
        let u = used(&l, &answers, &sheet, params)?;
        answers.iter().filter(|a| u.maps.contains(&a.map.name)).for_each(|a| depend(a));
        DEPENDS.with(|d| d.borrow_mut().extend(u.sliders));
        if let Some(s) = u.shown {
            *r = remember(&l, s);
        } else if let Some(t) = u.text {
            *r = t;
        }
    }
    Ok(Some(out.join("\n")))
}

/// 行 `line` が名前 `name` を決めるか
fn defines(line: &str, name: &str) -> bool {
    let line = line.strip_prefix("@arrow").unwrap_or(line);
    let (head, signed) = line.split_once(":⇔").map_or((line, false), |(h, _)| (h, true));
    let Some(s) = Scan::new(head).filter(|s| s.tok(0) == Some(&Tok::Var(name.into()))) else { return false };
    let end = if s.tok(1) == Some(&Tok::LParen) { s.close(1).map_or(1, |e| e + 1) } else { 1 };
    // g(g⁻¹(x)) = x のように、括弧の中が文字だけでなければ、定義でなく等式
    if end > 1 && letters(&s, 1, end - 1).is_none() {
        return false;
    }
    s.tok(end) == Some(&Tok::Rel(Rel::Eq)) || signed && end == s.len_tokens()
}

fn refused(map: Map, why: &str) -> Answer {
    let why = format!("{} {why}", pretty_name(&map.name));
    let shown = Shown { name: map.name.clone(), kind: why.clone(), defines: true, ..Default::default() };
    Answer { map, definition: None, shown, why, by_value: None, domain: None, sure: false, total: false, sliders: Vec::new() }
}

/// 名前 `names` から、定義の行をたどって行き着く行とスライダー
fn reach(names: Vec<String>, sheet: &[String], params: &Params) -> (Vec<String>, Vec<String>) {
    let (mut todo, mut seen): (Vec<String>, BTreeSet<String>) = (names, BTreeSet::new());
    let (mut lines, mut sliders) = (Vec::new(), Vec::new());
    while let Some(n) = todo.pop() {
        if !seen.insert(n.clone()) {
            continue;
        }
        if params.contains_key(&n) {
            sliders.push(n.clone());
        }
        for l in sheet.iter().filter(|l| defines(l, &n)) {
            if !lines.contains(l) {
                todo.extend(Scan::new(&l.replace(":⇔", "=")).map(|s| s.names()).unwrap_or_default());
                lines.push(l.clone());
            }
        }
    }
    sliders.sort();
    (lines, sliders)
}

fn answer(map: Map, plain: &[String], before: &[Rc<Answer>], params: &Params) -> Rc<Answer> {
    let sheet: Vec<String> = plain.iter().cloned().chain(before.iter().filter_map(|a| a.definition.clone())).collect();
    let own: Vec<String> = Scan::new(&map.body).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| *n != map.value && !map.args.contains(n)).collect();
    if let Some(a) = before.iter().find(|a| a.definition.is_none() && own.contains(&a.map.name)) {
        let why = format!("の条件は、式にならない写像 {} を使っています", pretty_name(&a.map.name));
        return Rc::new(refused(map, &why));
    }
    let (lines, sliders) = reach(own.clone(), &sheet, params);
    let values: Vec<_> = sliders.iter().filter_map(|n| params.get_key_value(n)).collect();
    let written: Vec<_> = sliders.iter().map(|n| crate::exact::convert::written_term(n, params).map(|t| format!("{t:?}"))).collect();
    let key = crate::timing::digest(&[&map.line, &lines, &values, &written]);
    if let Some(a) = KNOWN.with(|m| m.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return a;
    }
    let mut rows = [map.body.clone()];
    // 引数・値の文字と同じ名前の定義・スライダーは、この条件の中では使わない
    let hidden = |l: &str| map.args.iter().chain([&map.value]).any(|n| defines(l, n));
    let others = sheet.iter().filter(|l| !hidden(l)).cloned().collect::<Vec<_>>().join("\n");
    let mut inner = params.clone();
    inner.retain(|n, _| *n != map.value && !map.args.contains(n));
    let mut a = match with_sheet(&others, &mut rows, &inner, |r| decided(&map, &r[0], &inner)) {
        Ok(Ok(a)) => a,
        Ok(Err(e)) | Err(e) => refused(map.clone(), &format!("の条件を読めません: {e}")),
    };
    a.shown.uses = own.into_iter().filter(|n| params.contains_key(n) || sheet.iter().any(|l| defines(l, n))).collect();
    a.sliders = sliders;
    let a = Rc::new(a);
    KNOWN.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= 32 {
            m.remove(0);
        }
        m.push((key, a.clone()));
    });
    a
}

/// 写像の種類を見分けて、答えを作る。`body` は、ほかの行の書き方を開いた条件
fn decided(map: &Map, body: &str, params: &Params) -> Result<Answer, String> {
    if Scan::new(body).is_some_and(|s| (1..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if *v == map.value) && matches!(s.tok(k - 1), Some(Tok::Sym('∈' | '∉' | '⊆' | '⊂'))))) {
        return Err("集合を値にする写像は、まだ作れません（値は、数・点・行列だけ）".into());
    }
    if let Some(kind) = given::kind(map, body) {
        return Ok(say::by_value(map, kind));
    }
    let f = crate::parser::parse_formula(body, &crate::expand::names()).map_err(|e| e.message)?;
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    if !free.contains(&map.value) {
        return Err(format!("{} が条件に出てきません", pretty_name(&map.value)));
    }
    if let Some(n) = free.iter().find(|n| **n != map.value && !map.args.contains(n) && !params.contains_key(*n) && !crate::judge::settled(n, params)) {
        return Err(format!("{} が決まっていません", pretty_name(n)));
    }
    if whole::wanted(&f, &map.value) {
        return Ok(whole::answer(map, &f, params));
    }
    let found = real::decide(map, &f, params, false);
    Ok(say::real(map, body, found, params))
}

/// 写像を使う行を書き直した文
#[derive(Default)]
struct Used {
    text: Option<String>,
    shown: Option<Shown>,
    maps: Vec<String>,
    /// 渡した引数（点の名前など）から行き着くスライダー
    sliders: Vec<String>,
}

fn used(line: &str, answers: &[Rc<Answer>], sheet: &[String], params: &Params) -> Result<Used, String> {
    let mut out = Used::default();
    let mut text = line.to_string();
    for a in answers {
        let Some(s) = Scan::new(&text) else { continue };
        let calls = calls(&s, &a.map);
        if calls.is_empty() {
            continue;
        }
        out.maps.push(a.map.name.clone());
        let names = calls.iter().flat_map(|c| &c.2).filter_map(|t| Scan::new(t)).flat_map(|s| s.names()).collect();
        out.sliders.extend(reach(names, sheet, params).1);
        if let Some((_, _, args)) = calls.iter().find(|c| c.2.len() != a.map.args.len()) {
            return Err(format!("{} の引数は {} 個です（{} 個あります）", pretty_name(&a.map.name), a.map.args.len(), args.len()));
        }
        // 式の無い写像の微分は、値の候補を見せる道・値ごとに解く道では求められない
        if let (true, Some(_)) = (a.definition.is_none(), calls.iter().find(|c| s.after_primes(c.0) != c.0 + 1)) {
            return Err(if a.why.is_empty() { format!("{} の微分は求められません（点・行列・集合を渡す写像です）", pretty_name(&a.map.name)) } else { a.why.clone() });
        }
        let kind = a.by_value.or_else(|| calls.iter().any(|c| given::shaped(&c.2, sheet, params)).then_some(given::Kind::Space));
        if let Some(kind) = kind {
            // 渡した値ごとに条件を解いて、値の文に
            let (mut new, mut from) = (String::new(), 0);
            for (k, end, args) in &calls {
                new.push_str(&s.chars(from, s.start(*k)));
                new.push_str(&given::value(&a.map, kind, args, sheet, params)?);
                from = s.end(*end);
            }
            new.push_str(&s.chars(from, s.len()));
            text = new;
            continue;
        }
        if a.definition.is_some() {
            if !a.sure || !a.total {
                for (_, _, args) in &calls {
                    given::check(a, args, sheet, params)?;
                }
            }
            continue;
        }
        // 1 つに決まると分かっていて、式の作れない写像: 数を渡したときだけ、条件をその数で解く
        if a.sure {
            let (mut new, mut from) = (String::new(), 0);
            for (k, end, args) in &calls {
                new.push_str(&s.chars(from, s.start(*k)));
                new.push_str(&given::at_number(a, args, sheet, params)?);
                from = s.end(*end);
            }
            new.push_str(&s.chars(from, s.len()));
            text = new;
            continue;
        }
        // 1 つに決まらない写像: 値を選ばず、候補を見せる
        let [(k, end, args)] = calls.as_slice() else { return Err(a.why.clone()) };
        out.shown = Some(if *k == 0 && *end + 1 == s.len_tokens() {
            given::candidates(a, args, sheet, params)?
        } else if graph(&s, *k, *end, args, &a.map) && a.shown.picture.is_some() {
            say::branches(a)
        } else {
            return Err(a.why.clone());
        });
        return Ok(out);
    }
    if text != line {
        out.text = Some(text);
    }
    Ok(out)
}

/// 外側の呼び出し `g(…)`: 名前の字句・閉じ括弧の字句・引数の文
fn calls(s: &Scan, map: &Map) -> Vec<(usize, usize, Vec<String>)> {
    let mut out: Vec<(usize, usize, Vec<String>)> = Vec::new();
    for k in s.uses(&map.name) {
        // 微分 g'(x) も、値のある x でだけ
        let open = s.after_primes(k);
        if out.last().is_some_and(|o| k < o.1) || s.tok(open) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(open) else { continue };
        out.push((k, end, s.arguments(open, end)));
    }
    out
}

/// グラフの行 `y=k(x)`（縦の文字は何でもよい）か
fn graph(s: &Scan, k: usize, end: usize, args: &[String], map: &Map) -> bool {
    let n = s.len_tokens();
    let letter = |j: usize| matches!(s.tok(j), Some(Tok::Var(_)));
    let eq = |j: usize| s.tok(j) == Some(&Tok::Rel(Rel::Eq));
    map.args.len() == 1 && args.len() == 1 && args[0] == "x" && (k == 2 && letter(0) && eq(1) && end + 1 == n || k == 0 && end + 3 == n && eq(end + 1) && letter(end + 2))
}
