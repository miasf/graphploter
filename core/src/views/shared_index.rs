//! 平面の点が 1 つの添字を共有するときの「線の長さ」と、数論的テンソル幾何の入口の行。
//!
//! 用語と定義は、公開のプレプリント「Arithmetic tensor geometry」（OpenAI、2026-12-11）の 1.1〜1.3 節: 点の集合 $I$ が $d$ 個の値を共有する
//! 対角テンソル $D_I(d)$、凸包の周の半分 $\Delta(I)$、$w(\bigotimes_\nu D_{I_\nu}(d_\nu))=\sum_\nu\Delta(I_\nu)\log_2d_\nu$。ここは定義どおりの計算だけをし、
//! 定理は確かめない（文にも「プレプリントの主張」と書く）。
//!
//! | 書き方 | 答え |
//! |---|---|
//! | $\operatorname{share}(\{P,Q,R\},2)$・$D_{\{P,Q,R\}}(2)$・$D_I(d)\otimes\cdots$・$Y=\dots$ | 凸包と $w$ |
//! | $\operatorname{share}(\sum_{i,j,k}a_{ij}b_{jk}c_{ki},(P,Q,R),2)$ | 添字ごとの共有に直して、同じ図 |
//! | $w(Y)$・$\Delta(I)$（式や等式の中でも） | 距離と $\log_2$ の式に書き直して、いつもの厳密値・真偽の道で |
//! | $\operatorname{detour}(P,Q,R)$ | 3 点目に配る分の長さと、その等高線（楕円） |
//! | $\operatorname{cuts}(Y,U)$ | 2 つに分ける切り方ごとの階数と、共有の形の長さ |
//! | $Y^{\otimes n}=Z_n+G_n+L_n$・$\operatorname{twoerrors}(Y^{\otimes n},Z_n,G_n,L_n)$ | [`errors`] |
//! | $\lvert x\rvert_\infty\prod_p\lvert x\rvert_p$・$\operatorname{places}(x)$ | [`places`] |
//! | $\operatorname{embeddings}(x)$・$\operatorname{Tr}_{K/\mathbb Q}(x)\in\mathbb Z$・$\forall n\ \alpha^n+\beta^n\in\mathbb Z$ | [`conjugates`] |
//!
//! [`crate::generic::install`] の始めに [`open`] が行を見つけ、数の式に書き直すか、`@sharedindex(番号)` に替える。終わりに [`close`] が注と使った名前を渡す。
//! 描くのは [`row`]。テストは `core/tests/shared_index.rs`、計算の芯は [`crate::tensors::shared`]

mod conjugates;
mod errors;
mod places;
mod read;

use std::cell::RefCell;

use super::partition::short;
use super::set_of_sets::{matching, name_of, split};
use super::{Row, Shaped};
use crate::eval::Params;
use crate::scene::{Follow, Label, Layer, MiniSeries, Role, Scene, Series, BREAK, P3};
use crate::tensors::shared::{cuts, ellipse, half_perimeter, outline, Sparse, P2};
use read::{command, delta, distance as dist, expressible, named, substitute, weight, Explicit, Loose, Pt, Share, Sheet};

/// 書き直した行の文の頭
const MARK: &str = "@sharedindex(";

/// 読んだ行
#[derive(Debug, Clone)]
enum Reading {
    /// 共有の積（名前と、この行がその名前を決めるか）
    Shares { name: Option<String>, defines: bool, shares: Vec<Share> },
    /// 3 点目に配る
    Detour(Vec<Pt>),
    /// 切り方の表
    Cuts { tensors: Vec<(String, Tensor)>, at: Vec<Pt> },
    Errors(errors::Reading),
    Places(places::Reading),
    Conjugates(conjugates::Reading),
}

#[derive(Debug, Clone)]
enum Tensor {
    Shares(Vec<Share>),
    Explicit(Explicit, Sparse),
    /// ほかの書き方で決めたテンソル（添字つきの行 $T_{ijk}=\dots$・$u\otimes v\otimes w$・行列）。成分は、描くときに [`crate::tensors::read`] から。
    /// 2 つ目は式の一覧の行（テンソルの行が無い一覧では、土台がまだ何も読んでいないため）
    Named(String, Vec<String>),
}

#[derive(Debug, Clone)]
struct Found {
    key: String,
    reading: Reading,
    /// 使った名前（描くときに、値を読んで数える）
    used: Vec<String>,
}

#[derive(Default)]
struct Memory {
    found: Vec<Found>,
    /// 読んでいる途中の行（[`Held`]）。行を読む中から、もう一度 [`crate::generic::install`] が呼ばれることがあるので、入れ子の数だけ
    pending: Vec<Vec<Pending>>,
}

/// 番号と、書き直した後の文・注・使った名前（[`close`] まで）
type Pending = (usize, String, Vec<String>, Vec<String>);

/// 1 回の [`open`] が書き直した行（捨てると忘れる）
pub(crate) struct Held(usize);

impl Held {
    fn new() -> Held {
        MEMORY.with(|m| {
            let p = &mut m.borrow_mut().pending;
            p.push(Vec::new());
            Held(p.len() - 1)
        })
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        MEMORY.with(|m| m.borrow_mut().pending.truncate(self.0));
    }
}

thread_local! {
    static MEMORY: RefCell<Memory> = RefCell::new(Memory::default());
}

/// ここの書き方が出てくるかもしれない行か（字だけで）。`sized` は、共有の積・点の集合の行がどこかにあるか、`named` は、テンソルを決める行があるか
fn stirred(l: &str, sized: bool, named: bool) -> bool {
    ["{share}", "{cuts}", "{detour}", "{places}", "{twoerrors}", "{embeddings}", "^(⊗", "@ddir((", "@prodset(p", "{Tr}_(", "N_(", "{Nm}_(", "@lap ((", "@lap(("].iter().any(|w| l.contains(w))
        || sized && ["D_(", "w(", "@lap"].iter().any(|w| l.contains(w))
        || named && (l.contains('⊗') || name_of(l).is_some())
        || l.contains('⊗') && (l.contains("e_(") || l.contains("@big"))
        || l.trim_start().starts_with("@forall(") && l.contains("∈ℤ")
}

/// 一覧の行が、ここのテンソルを決める行か（ほかの段に見せない）。字だけで決まらなければ None
fn defines(l: &str) -> Option<bool> {
    let Some((h, r)) = l.split_once('=') else { return Some(false) };
    if r.starts_with('=') {
        return Some(false);
    }
    if h.trim().ends_with(')') && h.contains("_(") && !h.contains(['⊗', '+', ' ', '@']) {
        return if r.contains("^(⊗") { None } else { Some(false) };
    }
    // w(Y)=3/2 は、Y がテンソルの名前なら主張（関数の定義に見せない）
    if h.trim_start().starts_with("w(") {
        return None;
    }
    if name_of(h).is_none() {
        return Some(false);
    }
    if r.contains("{share}") {
        return Some(true);
    }
    if r.contains("@ddir((") || r.contains("D_(") || r.contains("@bigotimes(") { None } else { Some(false) }
}

/// 行を見つけて書き直す。返すのは、テンソルを決める行を除いた一覧（変わらなければ None）と、[`close`] に渡すもの
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<(Option<String>, Held), String> {
    let held = Held::new();
    let tidy = plain_sets(src);
    for r in rows.iter_mut() {
        if let Some(t) = plain_sets(r) {
            *r = t;
        }
    }
    let new = opened(tidy.as_deref().unwrap_or(src), rows, params, &held)?;
    Ok((new.or(tidy), held))
}

/// 新しく打った行の `D_(⦃P,Q,R⦄)(2)` を、保存した行と同じ ` @ddir((P,Q,R)) (2)` に（点 1 つなら `D_(@fracpart(P))`）。無ければ None
fn plain_sets(text: &str) -> Option<String> {
    const HEAD: &str = "D_(⦃";
    let mut out = String::new();
    let mut rest = text;
    let mut any = false;
    while let Some(k) = rest.find(HEAD) {
        let set = &rest[k + "D_(".len()..];
        let own = !rest[..k].ends_with(|c: char| c.is_alphabetic() || "_{@".contains(c));
        let end = matching(set).filter(|e| own && set[e + '⦄'.len_utf8()..].starts_with(')') && !set[..*e].contains(['∣', '\n']));
        let Some(end) = end else {
            out += &rest[..k + HEAD.len()];
            rest = &rest[k + HEAD.len()..];
            continue;
        };
        let inner = set['⦃'.len_utf8()..end].trim();
        out += &rest[..k];
        out += &if split(inner, |c| c == ',').len() > 1 { format!(" @ddir(({inner})) ") } else { format!("D_(@fracpart({inner}))") };
        rest = &set[end + '⦄'.len_utf8() + 1..];
        any = true;
    }
    any.then(|| out + rest)
}

fn opened(src: &str, rows: &mut [String], params: &Params, held: &Held) -> Result<Option<String>, String> {
    let sized = |l: &str| ["{share}", "@ddir((", "D_("].iter().any(|w| l.contains(w)) || l.split_once('=').is_some_and(|(h, r)| super::set_of_sets::bare(r).starts_with('⦃') && name_of(h).is_some());
    let kinds: Vec<Option<bool>> = src.lines().map(|l| defines(l.trim())).collect();
    let named = kinds.iter().any(|k| *k != Some(false)) || src.lines().any(|l| l.contains('⊗') && l.contains("e_("));
    let sized = named || src.lines().chain(rows.iter().map(String::as_str)).any(sized);
    let own: Vec<usize> = (0..rows.len()).filter(|k| stirred(&rows[*k], sized, named)).collect();
    let lengths = |l: &str| ["@lap", "w("].iter().any(|w| l.contains(w)) && l.contains('=') && stirred(l, sized, named);
    let sized_defs = src.lines().any(|l| lengths(l.trim()));
    if own.is_empty() && !sized_defs && kinds.iter().all(|k| *k == Some(false)) {
        return Ok(None);
    }
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    for r in rows.iter() {
        if !lines.iter().any(|l| l == r.trim()) {
            lines.push(r.trim().into());
        }
    }
    let keep = |f: &dyn Fn(usize, &str) -> bool| src.lines().enumerate().filter(|(k, l)| f(*k, l)).map(|x| x.1).collect::<Vec<_>>().join("\n");
    let mut kept = keep(&|k, _| kinds[k] != Some(true));
    let mut fewer = kinds.contains(&Some(true));
    let _defs = crate::expand::install(crate::expand::Defs::parse(&kept, params));
    if kinds.contains(&None) {
        // 点の集合の共有と読めるものだけを除く（方向微分の行は残す）
        let tensor = |l: &str| {
            let sheet = Sheet::new(lines.clone(), params);
            l.split_once('=').is_some_and(|(h, r)| match command(h, "w") {
                Some(y) => sheet.tensor_name(y),
                None if name_of(h).is_none() => errors::ours(r, &sheet),
                None => matches!(sheet.product(r.trim()), Ok(Some(_))),
            })
        };
        let now = keep(&|k, l| kinds[k] == Some(false) || kinds[k].is_none() && !tensor(l));
        fewer |= now != kept;
        kept = now;
    }
    // Y_{222} と書いた行があれば、1 つの添字を共有する Y の成分の定義を、テンソルの段（tensors.rs）に渡す
    for n in rows.iter().flat_map(|r| components_in(r, &lines)).collect::<std::collections::BTreeSet<String>>() {
        let sheet = Sheet::new(lines.clone(), params);
        if let Ok(Some(shares)) = sheet.product(&n) {
            if let Some(line) = component_rule(&n, &shares) {
                kept = format!("{kept}\n{line}");
                fewer = true;
            }
        }
    }
    // 定義の行の中の w・Δ も、距離の式に（f(x,y)=Δ(…)・L=Δ(…)）。読めない行は、そのまま（その行が誤りを言う）
    if sized_defs {
        let turned: Vec<String> = kept
            .lines()
            .map(|l| {
                let sheet = Sheet::new(lines.clone(), params);
                match read_line(l.trim(), &sheet) {
                    Ok(Some((New::Text(t), _))) if lengths(l.trim()) => t,
                    _ => l.to_string(),
                }
            })
            .collect();
        let turned = turned.join("\n");
        fewer |= turned != kept;
        kept = turned;
    }
    for k in own {
        let sheet = Sheet::new(lines.clone(), params);
        let line = rows[k].trim().to_string();
        let Some((new, notes)) = read_line(&line, &sheet)? else { continue };
        let used: Vec<String> = sheet.used.take();
        let text = match new {
            New::Text(t) => t,
            New::Own(reading) => {
                let key = format!("{MARK}{})", stamp(&format!("{line}{reading:?}")));
                MEMORY.with(|m| {
                    let found = &mut m.borrow_mut().found;
                    found.retain(|f| f.key != key);
                    // 前の頼みの行は、もう描かない
                    if found.len() >= 64 {
                        found.remove(0);
                    }
                    found.push(Found { key: key.clone(), reading, used: used.clone() });
                });
                key
            }
        };
        // 図の行は、ほかの段が触らないよう、終わりまで 0 にしておく
        rows[k] = if text.starts_with(MARK) { "0".into() } else { text.clone() };
        MEMORY.with(|m| m.borrow_mut().pending[held.0].push((k, text, notes, used)));
    }
    Ok(fewer.then_some(kept))
}

/// 文に `Y_222`・`Y_(221)` の形で出てくる、右辺のある大文字の名前
fn components_in(text: &str, lines: &[String]) -> Vec<String> {
    let shares = |n: &str| lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| name_of(h).as_deref() == Some(n) && ["@ddir((", "D_(", "{share}"].iter().any(|w| r.contains(w))));
    let mut out = Vec::new();
    for (k, _) in text.match_indices('_') {
        let Some(c) = text[..k].chars().next_back().filter(char::is_ascii_uppercase) else { continue };
        let alone = !text[..k - 1].ends_with(|c: char| c.is_alphanumeric() || "_{@".contains(c));
        let sub = text[k + 1..].trim_start_matches('(');
        if alone && sub.starts_with(|c: char| c.is_ascii_digit()) && shares(&c.to_string()) {
            out.push(c.to_string());
        }
    }
    out
}

/// 1 つの添字を共有するテンソルの、成分の定義 `Y_(ijk)=[i=j=k]`
fn component_rule(name: &str, shares: &[Share]) -> Option<String> {
    let [one] = shares else { return None };
    let letters: Vec<&str> = ["i", "j", "k", "l", "m", "n", "p", "q"].into_iter().take(one.points.len()).collect();
    if one.times != 1 || letters.len() != one.points.len() || letters.len() < 2 {
        return None;
    }
    let ranges: String = letters.iter().map(|l| format!(",1<={l}<={}", one.d)).collect();
    Some(format!("{name}_({})= @cases(1, {}; 0) {ranges}", letters.concat(), letters.join("=")))
}

fn stamp(text: &str) -> u32 {
    text.bytes().fold(2_166_136_261u32, |h, b| (h ^ u32::from(b)).wrapping_mul(16_777_619))
}

/// 書き直しが全部済んだ後に、図の行の印を入れ、注と使った名前を渡す
pub(crate) fn close(rows: &mut [String], held: Held) {
    for (k, text, notes, used) in MEMORY.with(|m| std::mem::take(&mut m.borrow_mut().pending[held.0])) {
        let Some(row) = rows.get_mut(k) else { continue };
        if text.starts_with(MARK) {
            *row = text;
        }
        notes.iter().for_each(|n| crate::textbook::tell(row, n));
        crate::textbook::depends(row, used);
    }
}

enum New {
    Text(String),
    Own(Reading),
}

type Turned = Option<(New, Vec<String>)>;

const SIZE_NOTE: &str = "Δ(I) は点の凸包の周の半分（2 点なら距離、1 点なら 0）、w は共有ごとの Δ·log₂ d の和";

fn read_line(line: &str, sheet: &Sheet) -> Result<Turned, String> {
    let own = |r: Reading| Ok(Some((New::Own(r), Vec::new())));
    let free = |w: &str| !sheet.owns(w);
    if let Some(inner) = command(line, "{detour}").filter(|_| free("{detour}")) {
        let points = sheet.points(&format!("({inner})"))?.filter(|p| p.len() == 3).ok_or("detour は平面の 3 点を書いてください: detour(P, Q, R)（P と Q を結ぶ線に、3 点目 R を足す）")?;
        return own(Reading::Detour(points));
    }
    if let Some(inner) = command(line, "{cuts}").filter(|_| free("{cuts}")) {
        return own(read_cuts(inner, sheet)?);
    }
    if let Some(inner) = command(line, "{places}").filter(|_| free("{places}")) {
        return own(Reading::Places(places::read(inner, sheet)?));
    }
    if let Some(inner) = command(line, "{embeddings}").filter(|_| free("{embeddings}")) {
        return own(Reading::Conjugates(conjugates::read(inner, sheet)?));
    }
    if let Some(r) = errors::read(line, sheet)? {
        return own(Reading::Errors(r));
    }
    // テンソルの定義と、共有だけの行
    let (name, body) = match line.split_once('=') {
        Some((h, r)) if name_of(h).is_some() && !r.contains(['=', '<', '>', '≤', '≥']) => (name_of(h), r.trim()),
        Some(_) => (None, ""),
        None => (None, line),
    };
    // 名前だけの行は、その定義の図
    let mut opened = None;
    if let Some(n) = name_of(body).filter(|_| name.is_none() && sheet.tensor_name(body)) {
        sheet.note(&n);
        opened = sheet.right(&n).map(|r| (n.clone(), r.to_string()));
    }
    let defines = opened.is_none();
    let (name, body) = match &opened {
        Some((n, r)) => (Some(n.clone()), r.as_str()),
        None => (name, body),
    };
    if body.contains("{share}") || body.contains("@ddir(") || body.contains("D_(") || body.contains('⊗') {
        if let Some(shares) = sheet.product(body)? {
            return own(Reading::Shares { name, defines, shares });
        }
    }
    if let Some((t, note)) = conjugates::whole_numbers(line, sheet)? {
        return Ok(Some((New::Text(t), vec![note])));
    }
    // 式や等式の中の w(Y)・Δ(I)・∏_p|x|_p・Tr
    let mut notes = Vec::new();
    let mut text = unrolled(&apart(line, sheet), sheet);
    if let Some((each, why)) = each_of(&text) {
        text = each;
        notes.push(why);
    }
    *sheet.loose.borrow_mut() = loose(&text, sheet);
    if free("w") {
        text = replaced(&text, &["w"], &mut |inner| {
            let Some(shares) = sheet.product(inner)? else {
                return match name_of(inner).and_then(|n| sheet.right(&n).map(str::to_string)).filter(|r| r.contains("e_") && r.contains('⊗')) {
                    Some(_) => Err(format!("w は、独立な添字の共有の積 D_I(d)⊗… にだけ決めてあります（{} は e_j の和で書いたテンソルです。cuts({0}) は項ごとの長さを出します）", named(inner))),
                    None => Ok(None),
                };
            };
            shares.iter().try_for_each(|s| expressible(&s.points))?;
            if !notes.iter().any(|n| n == SIZE_NOTE) {
                notes.push(SIZE_NOTE.to_string());
            }
            Ok(Some(weight(&shares)))
        })?;
    }
    text = replaced(&text, &["@lap ", "@lap"], &mut |inner| {
        let made = inner.contains(['∪', '∩', '∖']);
        let Some(points) = sheet.points(&format!("({inner})"))?.filter(|p| p.len() > 1 || made || name_of(inner.trim_matches(['(', ')'])).is_some()) else { return Ok(None) };
        if points.is_empty() {
            return Err(format!("{} は空集合です。Δ(I) は、空でない点の集合にだけ決めてあります", named(inner)));
        }
        expressible(&points)?;
        if notes.iter().all(|n| !n.starts_with("Δ(I) は")) {
            notes.push("Δ(I) は点の凸包の周の半分（2 点なら距離、1 点なら 0）と読みました".into());
        }
        Ok(Some(delta(&points)))
    })?;
    // 括弧の無い Δ I
    if let Some(k) = text.find("@lap ").filter(|k| !text[k + 5..].starts_with(['(', '@', ' '])) {
        let rest = &text[k + 5..];
        let end = rest.find(|c: char| !(c.is_alphanumeric() || "_{}".contains(c))).unwrap_or(rest.len());
        let set = name_of(&rest[..end]).and_then(|n| sheet.right(&n)).is_some_and(|r| r.starts_with('⦃'));
        if let Some(points) = if set { sheet.points(&rest[..end])? } else { None } {
            notes.push("Δ I は点の凸包の周の半分（2 点なら距離、1 点なら 0）と読みました".into());
            text = format!("{}({}){}", &text[..k], delta(&points), &rest[end..]);
        }
    }
    sheet.loose.borrow_mut().clear();
    text = places::product(&text, sheet, &mut notes)?;
    text = conjugates::traces(&text, sheet, &mut notes)?;
    if text != line {
        if let Some((t, why)) = every_count(&text) {
            text = t;
            notes.push(why);
        }
    }
    notes.dedup();
    Ok((text != line).then_some((New::Text(text), notes)))
}

/// 値を決めずに $w$・$\Delta$ の中で読んでよい文字: ∀・∃・Σ の文字と、座標 x, y, z
fn loose(line: &str, sheet: &Sheet) -> Vec<Loose> {
    let mut out: Vec<Loose> = Vec::new();
    for head in ["@forall(", "@exists(", "@sum(", "@prod("] {
        for (k, _) in line.match_indices(head) {
            let open = &line[k + head.len() - 1..];
            let Some(end) = matching(open) else { continue };
            let inner = &open[1..end];
            let (name, counts) = if let Some((n, set)) = inner.split_once('∈') {
                let listed = super::set_of_sets::braced(super::set_of_sets::bare(set)).is_some_and(|l| split(l, |c| c == ',').iter().all(|v| v.parse::<u64>().is_ok_and(|v| v >= 1)));
                (n, listed || matches!(set.trim(), "ℕ" | "ℤ_(>0)" | "ℤ_(≥1)" | "ℤ_(>=1)" | "ℤ^(+)"))
            } else {
                match split(inner, |c| c == ',')[..] {
                    [n, lo, _] => (n, lo.trim().parse::<i64>().is_ok_and(|v| v >= 1)),
                    _ => continue,
                }
            };
            if let Some(name) = name_of(name).filter(|n| !out.iter().any(|l| l.name == *n)) {
                out.push(Loose { name, counts });
            }
        }
    }
    // f(s,t)=Δ(…) の s, t
    let head = line.split_once('=').and_then(|(h, _)| h.trim().strip_suffix(')')?.split_once('(')).filter(|(f, _)| name_of(f).is_some());
    for v in head.map_or(Vec::new(), |(_, a)| split(a, |c| c == ',')).into_iter().filter_map(name_of) {
        if !out.iter().any(|l| l.name == v) && sheet.right(&v).is_none() {
            out.push(Loose { name: v, counts: false });
        }
    }
    for v in ["x", "y", "z"] {
        if !out.iter().any(|l| l.name == v) && !sheet.params.contains_key(v) && sheet.right(v).is_none() {
            out.push(Loose { name: v.into(), counts: false });
        }
    }
    out
}

/// 頭の `@forall(n∈集合)` を、文字・集合・残りに
fn quantified(line: &str) -> Option<(&str, &str, &str)> {
    let rest = line.trim().strip_prefix("@forall")?;
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    let (n, set) = rest[1..end].split_once('∈')?;
    let plain = |c: char| c.is_alphanumeric() || "{}_".contains(c);
    n.trim().chars().all(plain).then(|| (n.trim(), set.trim(), rest[end + 1..].trim_start_matches([',', ':', ' ']).trim()))
}

/// 続けて書いた $cA$（$c$ は ∀ の文字、$A$ は点などの名前）を、`c*A` に
fn apart(line: &str, sheet: &Sheet) -> String {
    let Some((n, _, body)) = quantified(line).filter(|q| ["@lap", "w("].iter().any(|w| q.2.contains(w))) else { return line.into() };
    let wordy = |c: char| c.is_alphanumeric() || "_{}".contains(c);
    let mut out = line[..line.len() - body.len()].to_string();
    let mut last = 0;
    for (k, _) in body.match_indices(n) {
        let rest = &body[k + n.len()..];
        let next = &rest[..rest.find(|c: char| !wordy(c)).unwrap_or(rest.len())];
        let own = &body[k..k + n.len() + next.len()];
        if k >= last && !body[..k].ends_with(|c: char| wordy(c) && !c.is_ascii_digit() || c == '@') && sheet.right(next).is_some() && sheet.right(own).is_none() {
            out += &format!("{}*", &body[last..k + n.len()]);
            last = k + n.len();
        }
    }
    out + &body[last..]
}

/// 並べた整数を動く ∀c∈{1,2,3} の、$w$・$\Delta$ の入った文を、1 つずつ入れた文の「かつ」に
fn each_of(line: &str) -> Option<(String, String)> {
    let (n, set, body) = quantified(line)?;
    if !["@lap", "w("].iter().any(|w| body.contains(w)) || body.contains(['∀', '∃']) || body.contains("@forall") || body.contains("@exists") {
        return None;
    }
    let list = split(super::set_of_sets::braced(super::set_of_sets::bare(set))?, |c| c == ',');
    if list.is_empty() || !list.iter().all(|v| v.parse::<i64>().is_ok()) {
        return None;
    }
    // 文字の無い等式を 3 つ以上 ∧ で並べると、真偽でなく平面の点の集合と読まれるので、等式なら ¬(l≠r ∨ …) の形で渡す
    let equal = body.split_once('=').filter(|(l, r)| !l.contains(['<', '>', '≤', '≥', '≠', '∧', '∨', '⇒', '¬', '∈']) && !r.contains(['=', '<', '>', '≤', '≥', '≠', '∧', '∨', '⇒', '¬', '∈']));
    let put = |t: &str, v: &str| substitute(t, n, &format!("({v})"));
    let text = match equal {
        Some((l, r)) => format!("¬({})", list.iter().map(|v| format!("({}≠{})", put(l, v), put(r, v))).collect::<Vec<_>>().join("∨")),
        None => list.iter().map(|v| format!("({})", put(body, v))).collect::<Vec<_>>().join("∧"),
    };
    // P_((2)) は P_2
    let text = list.iter().fold(text, |t, v| t.replace(&format!("_(({v}))"), &format!("_{v}")));
    Some((text, format!("{} に {} を 1 つずつ入れて、全部で成り立つかを見ました", named(n), list.join(", "))))
}

/// 1 以上の整数の全部を動く等式 ∀d∈ℕ で、両辺が $\log_2d$ の 1 次式のもの: $d=1$ と $d=2$ の 2 つで決まる
fn every_count(line: &str) -> Option<(String, String)> {
    let (d, set, body) = quantified(line)?;
    if !matches!(set, "ℕ" | "ℤ_(>0)" | "ℤ_(≥1)" | "ℤ_(>=1)" | "ℤ^(+)") {
        return None;
    }
    let (l, r) = body.split_once('=')?;
    if r.contains('=') || body.contains(['<', '>', '≤', '≥', '∈', '∧', '∨', '⇒', '¬', '≠']) || body.contains("@forall") || body.contains("@exists") {
        return None;
    }
    (affine(l, d) && affine(r, d)).then(|| {
        let at = |v: &str| substitute(body, d, v);
        (format!("({})∧({})", at("(1)"), at("(2)")), format!("両辺とも log₂ {0} の 1 次式なので、{0} = 1（log₂ が 0）と {0} = 2（log₂ が 1）の両方で等しければ、すべての {0} で等しい", named(d)))
    })
}

/// 対数の中が $d$・$4d$・$d^2$ のような、$d$ の単項式か（$\log_2$ が $\log_2d$ の 1 次式になる）
fn single_power(t: &str, d: &str) -> bool {
    let t = super::set_of_sets::bare(t).trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(['*', '·', ' ']);
    let digits = |e: &str| e.strip_prefix('(').and_then(|e| e.strip_suffix(')')).unwrap_or(e).chars().all(|c| c.is_ascii_digit());
    t == d || t.strip_prefix(d).and_then(|r| r.strip_prefix('^')).is_some_and(|e| !e.is_empty() && digits(e))
}

/// 文字 `d` が、項ごとに高々 1 つの因子 `@logbase(2)(d)` にだけ出てくるか
fn affine(text: &str, d: &str) -> bool {
    let has = |t: &str| crate::generic::Scan::new(t).is_none_or(|s| s.names().iter().any(|n| n == d));
    let t = super::set_of_sets::bare(text);
    if !has(t) {
        return true;
    }
    let mut cuts: Vec<usize> = super::set_of_sets::outside(t, |c| "+-−".contains(c)).into_iter().map(|c| c.0).collect();
    cuts.retain(|k| *k > 0);
    if !cuts.is_empty() {
        let ends = cuts.iter().copied().chain([t.len()]);
        let starts = [0].into_iter().chain(cuts.iter().copied());
        return starts.zip(ends).all(|(a, b)| affine(t[a..b].trim_start_matches(['+', '-', '−', ' ']), d));
    }
    // 掛け算 1 つの項: 割り算の後ろと冪には、文字を許さない
    let level = |k: &usize| t[..*k].matches(['(', '{']).count() == t[..*k].matches([')', '}']).count();
    let Some(k) = t.find("@logbase(2)").filter(level) else {
        // 数 × (…)
        return read::last_group(t).filter(|k| *k > 0 && !has(&t[..*k]) && !t[..*k].trim_end().ends_with(['/', '^', '_']) && !t[..*k].trim_end().ends_with(char::is_alphabetic)).is_some_and(|k| affine(&t[k..], d));
    };
    let (before, after) = (t[..k].trim_end(), t[k + "@logbase(2)".len()..].trim_start());
    let end = if after.starts_with('(') { matching(after).map_or(0, |e| e + 1) } else { after.find(|c: char| !(c.is_alphanumeric() || "{}_".contains(c))).unwrap_or(after.len()) };
    let tail = after[end..].trim_start();
    single_power(after[..end].trim(), d) && !has(before) && !has(tail) && !before.ends_with(['/', '^']) && !before.ends_with(char::is_alphabetic) && !tail.starts_with('^')
}

/// 番号つきの集合・点を使う有限和 $\sum_{k=1}^{3}\Delta(I_k)\log_2d_k$ を、項を並べた和に（端が決まらなければ、そのまま）
fn unrolled(line: &str, sheet: &Sheet) -> String {
    const HEAD: &str = "@sum(";
    let mut from = 0;
    let mut text = line.to_string();
    while let Some(at) = text[from..].find(HEAD).map(|k| k + from) {
        from = at + HEAD.len();
        let open = at + HEAD.len() - 1;
        let Some(end) = matching(&text[open..]).map(|e| e + open) else { break };
        let parts: Vec<String> = split(&text[open + 1..end], |c| c == ',').into_iter().map(String::from).collect();
        let [k, lo, hi] = &parts[..] else { continue };
        // 項は、次の + − = などか、閉じ括弧まで
        let rest = &text[end + 1..];
        let mut depth = 0i32;
        let mut stop = rest.len();
        for (j, c) in rest.char_indices() {
            match c {
                '(' | '[' | '⟦' | '⦃' | '{' => depth += 1,
                ')' | ']' | '⟧' | '⦄' | '}' => depth -= 1,
                _ => {}
            }
            if depth < 0 || depth == 0 && "+-−=<>≤≥≠∧∨⇒⇔,∈".contains(c) && !rest[..j].trim().is_empty() {
                stop = j;
                break;
            }
        }
        let body = &rest[..stop];
        let numbered = format!("_({k}");
        if !["@lap", "w(", "@ddir("].iter().any(|w| body.contains(w)) || !body.contains(&numbered) {
            continue;
        }
        let (Ok(lo), Ok(hi)) = (sheet.integer(lo, &[], "Σ の番号の端"), sheet.integer(hi, &[], "Σ の番号の端")) else { continue };
        let terms: Vec<String> = (lo..=hi).map(|j| format!("({})", substitute(body.trim(), k, &j.to_string()))).collect();
        let sum = if terms.is_empty() { "0".to_string() } else { terms.join("+") };
        let tail = rest[stop..].to_string();
        text = format!("{}({sum}){tail}", &text[..at]);
        from = at;
    }
    text
}

const LONG: &str = "成分が多く、時間の中で計算しきれませんでした（値の個数を小さくしてください）";

/// `頭(中身)` の全部を、`f` が返した式に（None なら、そのまま）
fn replaced(text: &str, heads: &[&str], f: &mut dyn FnMut(&str) -> Result<Option<String>, String>) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    'whole: while !rest.is_empty() {
        for h in heads {
            let Some(after) = rest.strip_prefix(h).filter(|a| a.starts_with('(')) else { continue };
            if out.ends_with(|c: char| c.is_alphabetic() || "_{@".contains(c)) {
                continue;
            }
            let Some(end) = matching(after) else { continue };
            // 導関数・添字の続くものは、別のもの
            if let Some(new) = f(after[1..end].trim())? {
                out += &format!("({new})");
                rest = &after[end + 1..];
                continue 'whole;
            }
        }
        let c = rest.chars().next().unwrap_or(' ');
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    Ok(out)
}

fn read_cuts(inner: &str, sheet: &Sheet) -> Result<Reading, String> {
    let mut tensors = Vec::new();
    let mut at: Vec<Pt> = Vec::new();
    let job = crate::timing::job();
    for a in split(inner, |c| c == ',') {
        if let Some(shares) = sheet.product(a)? {
            tensors.push((label(a), Tensor::Shares(shares)));
        } else if let Some(e) = sheet.explicit(a)? {
            let t = sheet.components(&e, &|| job.out_of_time())?.ok_or(LONG)?;
            tensors.push((label(a), Tensor::Explicit(e, t)));
        } else if let Some(p) = if a.contains('⊗') { None } else { sheet.points(a).ok().flatten() } {
            at = p;
        } else {
            sheet.note_text(a);
            tensors.push((label(a), Tensor::Named(a.into(), sheet.lines.iter().filter(|l| !l.contains("{cuts}")).cloned().collect())));
        }
    }
    if tensors.is_empty() {
        return Err("cuts には、テンソルを書いてください: cuts(Y)・cuts(Y, U)".into());
    }
    // 因子を置く点: 書いていなければ、共有の積に出てくる点の順
    if at.is_empty() {
        for (_, t) in &tensors {
            let Tensor::Shares(v) = t else { continue };
            for p in v.iter().flat_map(|s| &s.points) {
                if !at.iter().any(|q| q.text == p.text) {
                    at.push(p.clone());
                }
            }
        }
    }
    for (n, t) in &tensors {
        match t {
            Tensor::Named(..) => {}
            Tensor::Explicit(e, _) if !at.is_empty() && e.axes != at.len() => return Err(format!("{n} の因子は {} 個ですが、点は {} 個です", e.axes, at.len())),
            Tensor::Shares(v) => {
                if let Some(p) = v.iter().flat_map(|s| &s.points).find(|p| !at.iter().any(|q| q.text == p.text)) {
                    return Err(format!("{n} が使う点 {} が、書いた点の並びにありません", p.shown()));
                }
            }
            _ => {}
        }
    }
    Ok(Reading::Cuts { tensors, at })
}

/// 表に出す名前（長い式なら「T」）
fn label(text: &str) -> String {
    match name_of(text) {
        Some(n) => crate::expand::pretty_name(&n),
        None => "この式".into(),
    }
}

// ---------------------------------------------------------------------------
// 描く
// ---------------------------------------------------------------------------

/// 式の文の厳密値の文と値（厳密に書けなければ ≈ の小数）
fn exactly(row: &Row, text: &str) -> (String, f64) {
    let v = row.number(text, "長さ").unwrap_or(f64::NAN);
    let t = match crate::exact::evaluate(text, row.params).outcome {
        crate::exact::Outcome::Found(t) => crate::exact::plain::text(&t),
        _ => None,
    };
    // ln 3/(ln 2) は log₂ 3。ほかの対数の比は、小数だけ
    let t = match t {
        Some(t) if t.contains("ln") => t.strip_prefix("ln ").and_then(|t| t.strip_suffix("/(ln 2)")).filter(|k| k.chars().all(|c| c.is_ascii_digit())).map(|k| format!("log₂ {k}")),
        t => t,
    };
    let said = match t {
        Some(t) if t.parse::<f64>().is_ok() || t.contains('/') && !t.contains(|c: char| !c.is_ascii_digit() && c != '/' && c != '−') => format!("= {t}"),
        Some(t) => format!("= {t} ≈ {}", short(v)),
        None => format!("≈ {}", short(v)),
    };
    (said, v)
}

/// 名前の命令の行が、書き直されずに届いたとき（[`open`] を通らない頼み）
pub fn command_row(row: &Row) -> Result<Shaped, String> {
    let name = super::head(row.source).map(|h| h.name).unwrap_or_default();
    Err(format!("{name}(…) は、1 行にそれだけを書いてください"))
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.starts_with(MARK) {
        return Ok(Shaped::No);
    }
    let Some(found) = MEMORY.with(|m| m.borrow().found.iter().find(|f| f.key == row.source).cloned()) else { return Err("行を読み直してください".into()) };
    for n in &found.used {
        // 点の座標などのスライダーも数える
        if row.params.contains_key(n) {
            crate::expand::note_params(std::slice::from_ref(n));
        } else {
            let _ = row.numbers(n, "点");
        }
    }
    let scene = match &found.reading {
        Reading::Shares { name, defines, shares } => draw_shares(row, name.as_deref(), *defines, shares),
        Reading::Detour(p) => draw_detour(row, p),
        Reading::Cuts { tensors, at } => draw_cuts(row, tensors, at)?,
        Reading::Errors(r) => errors::draw(row, r)?,
        Reading::Places(r) => places::draw(row, r),
        Reading::Conjugates(r) => conjugates::draw(row, r)?,
    };
    Ok(Shaped::Scene(scene))
}

/// 画面の 1 目盛りほどの長さ（線を離す幅に使う）
fn gap(row: &Row) -> f64 {
    0.008 * (row.view[1] - row.view[0]).abs().min((row.view[3] - row.view[2]).abs())
}

fn place(row: &Row, p: P2) -> P3 {
    row.place(&p)
}

/// 点の名前の札と点
fn mark_points(row: &Row, s: &mut Scene, points: &[Pt]) {
    let at: Vec<P3> = points.iter().map(|p| place(row, p.at)).collect();
    s.point(Layer::new(Role::Main, &at));
    let mid = middle(&points.iter().map(|p| p.at).collect::<Vec<_>>());
    for p in points {
        // 図形の外の側に書く
        let (dx, dy) = (p.at[0] - mid[0], p.at[1] - mid[1]);
        let long = dx.hypot(dy);
        let step = 4.0 * gap(row);
        let out = if long > 0.0 { [p.at[0] + dx / long * step, p.at[1] + dy / long * step] } else { [p.at[0], p.at[1] + step] };
        s.labels.push(Label { at: place(row, out), text: p.shown(), role: Role::Main });
    }
}

fn middle(at: &[P2]) -> P2 {
    let n = at.len().max(1) as f64;
    [at.iter().map(|p| p[0]).sum::<f64>() / n, at.iter().map(|p| p[1]).sum::<f64>() / n]
}

/// 共有 1 つの札（`{P, Q, R}`）
fn group(points: &[Pt]) -> String {
    format!("{{{}}}", points.iter().map(Pt::shown).collect::<Vec<_>>().join(", "))
}

/// 共有ごとの凸包（色違い。重なる辺は並べる）
fn hulls(row: &Row, s: &mut Scene, shares: &[(Vec<Pt>, String)]) {
    let step = 1.6 * gap(row);
    type Edge = [u64; 4];
    let key = |a: P2, b: P2| -> Edge {
        let bits = |p: P2| p.map(|v| (v + 0.0).to_bits());
        let (a, b) = if (a[0], a[1]) <= (b[0], b[1]) { (bits(a), bits(b)) } else { (bits(b), bits(a)) };
        [a[0], a[1], b[0], b[1]]
    };
    let shapes: Vec<Vec<P2>> = shares.iter().map(|(p, _)| p.iter().map(|p| p.at).collect::<Vec<_>>()).map(|at| outline(&at).into_iter().map(|k| at[k]).collect()).collect();
    let edges = |v: &[P2]| -> Vec<[P2; 2]> { if v.len() == 2 { vec![[v[0], v[1]]] } else if v.len() < 2 { Vec::new() } else { (0..v.len()).map(|k| [v[k], v[(k + 1) % v.len()]]).collect() } };
    let mut total: std::collections::BTreeMap<Edge, usize> = Default::default();
    shapes.iter().flat_map(|v| edges(v)).for_each(|[a, b]| *total.entry(key(a, b)).or_default() += 1);
    let mut seen: std::collections::BTreeMap<Edge, usize> = Default::default();
    for (k, (v, (points, tag))) in shapes.iter().zip(shares).enumerate() {
        let tone = (k % 7) as u8 + 1;
        let name = format!("{tag}{}", group(points));
        let mut lines: Vec<P3> = Vec::new();
        for [a, b] in edges(v) {
            let id = key(a, b);
            let nth = seen.entry(id).or_default();
            let off = (*nth as f64 - (total[&id] as f64 - 1.0) / 2.0) * step;
            *nth += 1;
            // 向きは、辺ごとに決まった側へ
            let (p, q) = if (a[0], a[1]) <= (b[0], b[1]) { (a, b) } else { (b, a) };
            let long = (q[0] - p[0]).hypot(q[1] - p[1]);
            let n = [-(q[1] - p[1]) / long * off, (q[0] - p[0]) / long * off];
            if !lines.is_empty() {
                lines.push(BREAK);
            }
            lines.extend([a, b].map(|p| place(row, [p[0] + n[0], p[1] + n[1]])));
        }
        if v.len() > 2 {
            let tri: Vec<P3> = (1..v.len() - 1).flat_map(|j| [v[0], v[j], v[j + 1]]).map(|p| place(row, p)).collect();
            s.fill(Layer::new(Role::Aux, &tri).tone(tone).named(&name));
        }
        if !lines.is_empty() {
            s.line(Layer::new(Role::Main, &lines).tone(tone).named(&name));
        }
    }
}

fn draw_shares(row: &Row, name: Option<&str>, defines: bool, shares: &[Share]) -> Scene {
    let (total, _) = exactly(row, &weight(shares));
    let shown = name.map(crate::expand::pretty_name);
    let head = shown.as_ref().map_or("線の長さ w".to_string(), |n| format!("w({n})"));
    let mut s = Scene::new(format!("添字の共有 {} 個: {head} {total}", shares.iter().map(|s| s.times).sum::<u64>()));
    if let Some(n) = name.filter(|_| defines) {
        crate::expand::mark_def_line(n, Some(s.kind.clone()));
    }
    for share in shares.iter().take(8) {
        let who = share.letter.as_ref().map_or(String::new(), |l| format!("添字 {l}: "));
        let kind = match share.points.len() {
            1 => "1 点だけなので長さ 0".into(),
            2 => format!("線。距離 {}", exactly(row, &delta(&share.points)).0.trim_start_matches("= ")),
            n => format!("{n} 点で共有。凸包の周の半分 {}", exactly(row, &delta(&share.points)).0.trim_start_matches("= ")),
        };
        let bits = exactly(row, &format!("@logbase(2)({})", share.d_text)).0;
        let times = if share.times == 1 { String::new() } else { format!("、{} 個", share.times) };
        let mut t = format!("{who}{}（{kind}）、d = {} で log₂ d {bits}{times} → {}", group(&share.points), share.d, exactly(row, &share.cost()).0.trim_start_matches("= "));
        // 線に 3 点目を足したときの増え
        if let [a, b, c] = share.points.as_slice() {
            let more = format!("(({}+{}-{})/(2))", dist(a, c), dist(b, c), dist(a, b));
            t += &format!("。{} へも配る分は、1 ビットあたり {}", c.shown(), exactly(row, &more).0.trim_start_matches("= "));
        }
        s.note(t);
    }
    if shares.len() > 8 {
        s.note(format!("ほか {} 個の共有も足しています", shares.len() - 8));
    }
    s.note(SIZE_NOTE);
    if row.draw {
        let list: Vec<(Vec<Pt>, String)> = shares.iter().map(|s| (s.points.clone(), s.letter.as_ref().map_or(String::new(), |l| format!("{l}: ")))).collect();
        hulls(row, &mut s, &list);
        let mut points: Vec<Pt> = Vec::new();
        for p in shares.iter().flat_map(|s| &s.points) {
            if !points.iter().any(|q| q.text == p.text) {
                points.push(p.clone());
            }
        }
        mark_points(row, &mut s, &points);
    }
    s
}

/// 2 点 P, Q が共有する 1 ビットを、3 点目 R にも配る
fn draw_detour(row: &Row, points: &[Pt]) -> Scene {
    let [p, q, r] = points else { return Scene::new("") };
    let more = format!("(({}+{}-{})/(2))", dist(p, r), dist(q, r), dist(p, q));
    let (extra, c) = exactly(row, &more);
    let d = (p.at[0] - q.at[0]).hypot(p.at[1] - q.at[1]);
    let mut s = Scene::new(format!("{} へも配る分の長さ（1 ビットあたり）{extra}", r.shown()));
    let (pn, qn, rn) = (p.shown(), q.shown(), r.shown());
    s.note(format!("増えるのは Δ({{{pn}, {qn}, {rn}}}) − Δ({{{pn}, {qn}}}) = (|{pn}{rn}| + |{qn}{rn}| − |{pn}{qn}|)/2。等高線は {pn}, {qn} を焦点とする楕円（増え 0 は、線分 {pn}{qn} の上だけ）"));
    let (a, b) = ellipse(d, c.max(0.0));
    let axis = |t: String, v: f64| {
        let e = exactly(row, &t).0;
        if e.contains("NaN") { format!("≈ {}", short(v)) } else { e }
    };
    s.note(format!(
        "{rn} を通る楕円: 長半径 |{pn}{qn}|/2 + 増え {}、短半径 √(増え·(増え + |{pn}{qn}|)) {}",
        axis(format!("(({})/(2)+{more})", dist(p, q)), a),
        axis(format!("sqrt({more}*({more}+{}))", dist(p, q)), b)
    ));
    s.note(format!("線分 {pn}{qn} の途中から横へ離れるときは、始めはゆっくり増えます。端点 {pn}・{qn} の先へは、延ばした長さがそのまま増えます。端点では増え方が折れて、微分は決まりません（小さいグラフの角）"));
    if !row.draw {
        return s;
    }
    let mid = [(p.at[0] + q.at[0]) / 2.0, (p.at[1] + q.at[1]) / 2.0];
    let turn = if d > 0.0 { [(q.at[0] - p.at[0]) / d, (q.at[1] - p.at[1]) / d] } else { [1.0, 0.0] };
    let oval = |c: f64| -> Vec<P3> {
        let (a, b) = ellipse(d, c);
        (0..=180)
            .map(|k| {
                let (sin, cos) = (std::f64::consts::TAU * f64::from(k) / 180.0).sin_cos();
                let (u, v) = (a * cos, b * sin);
                place(row, [mid[0] + u * turn[0] - v * turn[1], mid[1] + u * turn[1] + v * turn[0]])
            })
            .collect()
    };
    // 等間隔の増え（R の位置で変わらない）
    let wide = (row.view[1] - row.view[0]).abs().min((row.view[3] - row.view[2]).abs()) / 2.0;
    let raw = wide / 6.0;
    let ten = 10f64.powf(raw.log10().floor());
    let step = [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().map(|k| k * ten).find(|v| *v >= raw).unwrap_or(raw);
    let mut lines: Vec<P3> = Vec::new();
    for k in 1..=8 {
        if !lines.is_empty() {
            lines.push(BREAK);
        }
        let level = step * f64::from(k);
        lines.extend(oval(level));
        let (_, b) = ellipse(d, level);
        s.labels.push(Label { at: place(row, [mid[0] - b * turn[1], mid[1] + b * turn[0]]), text: format!("+{}", short(level)), role: Role::Aux });
    }
    s.line(Layer::new(Role::Aux, &lines).named("増えが等しい所"));
    if c > 0.0 {
        s.line(Layer::new(Role::Result, &oval(c)).named(&format!("{rn} と同じ増え")));
    }
    s.line(Layer::new(Role::Main, &[place(row, p.at), place(row, q.at)]).named(&format!("線 {pn}{qn}")));
    s.line(Layer::new(Role::Aux, &[place(row, p.at), place(row, r.at), place(row, q.at)]).tone(2).named("回り道"));
    mark_points(row, &mut s, points);
    // 直線 PQ の上での増え: 線分の上は 0、先へは傾き 1。端点をちょうど通る点で折る
    if d > 0.0 {
        let xs = vec![-d, 0.0, d, 2.0 * d];
        let ys = xs.iter().map(|x| ((x.abs() + (x - d).abs() - d) / 2.0).max(0.0)).collect();
        let at = (r.at[0] - p.at[0]) * turn[0] + (r.at[1] - p.at[1]) * turn[1];
        let on = ((r.at[0] - p.at[0]) * turn[1] - (r.at[1] - p.at[1]) * turn[0]).abs() <= 1e-12 * d;
        s.graphs.push(MiniSeries {
            title: format!("直線 {pn}{qn} の上での増え（横は {pn} からの長さ）"),
            xs,
            series: vec![Series { name: "増え".into(), ys }],
            log: [false, false],
            follow: if on { Follow::At(at) } else { Follow::None },
        });
    }
    s
}

/// 切り方の表と、長さ
fn draw_cuts(row: &Row, tensors: &[(String, Tensor)], at: &[Pt]) -> Result<Scene, String> {
    let job = crate::timing::job();
    let stop = || job.out_of_time();
    let index = |p: &Pt| at.iter().position(|q| q.text == p.text).unwrap_or(0);
    let mut all: Vec<Vec<u128>> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    for (n, t) in tensors {
        let read;
        let t = match t {
            Tensor::Named(text, lines) => {
                read = Tensor::Explicit(Explicit { axes: 0, monos: Vec::new() }, outside(row.params, text, lines, &stop)?);
                &read
            }
            t => t,
        };
        let axes = match t {
            Tensor::Shares(_) => at.len(),
            Tensor::Explicit(_, t) => t.shape.len(),
            Tensor::Named(..) => 0,
        };
        if !at.is_empty() && axes != at.len() {
            return Err(format!("{n} の因子は {axes} 個ですが、点は {} 個です", at.len()));
        }
        let who = |k: usize| at.get(k).map_or_else(|| format!("{}", k + 1), Pt::shown);
        if axes < 2 {
            return Err(format!("{n} の因子は {axes} 個なので、2 つに分ける切り方がありません"));
        }
        let mut ranks: Vec<u128> = Vec::new();
        let mut table: Vec<String> = Vec::new();
        for cut in cuts(axes) {
            let r = match t {
                // 共有の積の階数は、切り方をまたぐ添字の値の個数の積
                Tensor::Shares(v) => v
                    .iter()
                    .filter(|s| s.points.iter().any(|p| cut[index(p)]) && s.points.iter().any(|p| !cut[index(p)]))
                    .try_fold(1u128, |r, s| r.checked_mul(u128::from(s.d).checked_pow(u32::try_from(s.times).ok()?)?))
                    .ok_or("階数が大きすぎて書けません（値の個数を小さくしてください）")?,
                Tensor::Explicit(_, t) => t.rank_across(&cut, &stop).ok_or(LONG)? as u128,
                Tensor::Named(..) => 0,
            };
            if table.len() < 7 {
                let side = |keep: bool| (0..axes).filter(|k| cut[*k] == keep).map(who).collect::<Vec<_>>().join(",");
                table.push(format!("{}｜{} → {r}", side(true), side(false)));
            }
            ranks.push(r);
            if stop() {
                return Err(LONG.into());
            }
        }
        let more = if ranks.len() > table.len() { format!("・ほか {} 通り（最小 {}・最大 {}）", ranks.len() - table.len(), ranks.iter().min().unwrap_or(&0), ranks.iter().max().unwrap_or(&0)) } else { String::new() };
        notes.push(format!("{n} の階数: {}{more}", table.join("・")));
        notes.push(lengths(row, n, t, at));
        all.push(ranks);
    }
    let names: Vec<&str> = tensors.iter().map(|t| t.0.as_str()).collect();
    let same = all.len() > 1 && all.windows(2).all(|w| w[0] == w[1]);
    let head = match all.as_slice() {
        [one] if one.iter().all(|r| r == &one[0]) => format!("どの切り方でも階数 {}", one[0]),
        [_] => "切り方ごとの階数".into(),
        _ if same => format!("{} の階数は、どの切り方でも等しい", names.join(" と ")),
        _ => format!("{} の階数は、切り方で違う", names.join(" と ")),
    };
    let mut s = Scene::new(format!("{head}（2 つに分ける切り方 {} 通り）", all[0].len()));
    notes.into_iter().for_each(|n| s.note(n));
    if all.len() > 1 {
        s.note(if same { "階数の表だけでは、この中のテンソルを見分けられません（長さの形は、階数の表に出ません）" } else { "階数の違う切り方があるので、階数で見分けられます" });
    }
    if row.draw && !at.is_empty() {
        let mut list: Vec<(Vec<Pt>, String)> = Vec::new();
        for (n, t) in tensors {
            match t {
                Tensor::Named(..) => {}
                Tensor::Shares(v) => list.extend(v.iter().map(|x| (x.points.clone(), format!("{n}: ")))),
                Tensor::Explicit(e, _) => {
                    for m in &e.monos {
                        list.extend(m.shares().into_iter().flatten().filter(|x| x.0.len() > 1).map(|x| (x.0.iter().map(|k| at[*k].clone()).collect(), format!("{n}: "))));
                    }
                }
            }
        }
        hulls(row, &mut s, &list);
        mark_points(row, &mut s, at);
    }
    Ok(s)
}

/// ほかの書き方で決めたテンソルの、0 でない成分
fn outside(params: &Params, text: &str, lines: &[String], stop: &dyn Fn() -> bool) -> Result<Sparse, String> {
    let bad = || format!("{} は、添字の共有の積 D_I(d)⊗… か、e_j で書いた和 Σ e_j⊗e_j⊗e_j か、成分で決めたテンソルにしてください", named(text));
    let again = || {
        let mut own = [format!("{{cutstensor}}={text}")];
        let _open = crate::tensors::open(&lines.join("\n"), &mut own, params).ok()?;
        crate::tensors::read(text)
    };
    // 先に、今の行を読み直す（前の一覧で決めた同じ名前のテンソルが、残っていることがある）
    let t = match again().or_else(|| crate::tensors::read(text)) {
        None => return Err(bad()),
        Some(Err(why)) => return Err(format!("{}: {}", named(text), why.text())),
        Some(Ok(t)) => t,
    };
    let mut out = Sparse { shape: t.shape().to_vec(), entries: Default::default() };
    for at in crate::tensors::places(t.shape()) {
        if stop() {
            return Err(LONG.into());
        }
        let v = t.at(&at).map_err(|why| why.text())?;
        let q = v.as_rat().ok_or_else(|| format!("{} の成分 {} が有理数でないので、階数を丸めずには計算できません", named(text), crate::tensors::place(&at)))?;
        if !q.is_zero() {
            out.put(at.iter().map(|k| k - 1).collect(), q);
        }
    }
    // 終わりの番号の成分が 0 でも、形は決めたとおり
    out.shape = t.shape().to_vec();
    Ok(out)
}

/// 共有の形で書いたときの長さの文
fn lengths(row: &Row, n: &str, t: &Tensor, at: &[Pt]) -> String {
    match t {
        Tensor::Named(..) => String::new(),
        Tensor::Explicit(e, _) if e.monos.is_empty() => format!("{n} は成分で決めたテンソルなので、使っている線の長さは決まりません"),
        Tensor::Shares(v) => format!("{n} は独立な共有の積: w({n}) {}", exactly(row, &weight(v)).0),
        Tensor::Explicit(e, _) => {
            let parts: Option<Vec<(usize, f64)>> = e
                .monos
                .iter()
                .filter(|m| !m.empty())
                .map(|m| {
                    let v = m.shares()?;
                    let wide = v.iter().map(|x| x.0.len()).max().unwrap_or(0);
                    let cost = v.iter().map(|(p, d)| half_perimeter(&p.iter().filter_map(|k| at.get(*k)).map(|p| p.at).collect::<Vec<_>>()) * (*d as f64).log2()).sum();
                    Some((wide, cost))
                })
                .collect();
            match parts {
                None => format!("{n} は、項を添字の共有の形に分けられないので、長さは出しません"),
                Some(v) if v.is_empty() => format!("{n} は 0 です"),
                Some(v) => {
                    let what = if v.iter().all(|x| x.0 <= 2) { "線" } else { "添字の共有" };
                    let cost = if at.is_empty() { "（因子を置く点を cuts(…, (P, Q, R)) と書くと、長さも出ます）".into() } else { 
                        // 値で文の長さが変わって、下の行が動かないように、小数 3 桁までで書く。どれも同じなら 1 つだけ
                        let three = |x: f64| format!("{x:.3}");
                        let same = v.iter().all(|x| (x.1 - v[0].1).abs() < 1e-9);
                        if same { format!("。長さはどれも ≈ {}", three(v[0].1)) } else { format!("。それぞれの長さ ≈ {}", v.iter().take(6).map(|x| three(x.1)).collect::<Vec<_>>().join(", ") + if v.len() > 6 { ", …" } else { "" }) }
                    };
                    format!("{n} は、{what} {} 組の和{cost}（和の全体には、w は決めていません）", v.len())
                }
            }
        }
    }
}

/// 番号つきの行 `Z_(n)=…` の、番号を入れた右辺
fn member(sheet: &Sheet, name: &str, n: &str) -> Option<String> {
    sheet.lines.iter().find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let (base, letter) = h.trim().strip_suffix(')')?.split_once("_(")?;
        (base.trim() == name && letter.chars().all(char::is_alphanumeric) && !r.starts_with('=')).then(|| substitute(r, letter, n))
    })
}
