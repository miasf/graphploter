//! 決めていない行列の宣言 $A,B\in M_2(\mathbb R)$ と、その行列を使う行。
//!
//! 宣言した文字の入った等式・不等式・含意は、「どの A・B でも」の文なので、頭に ∀ を付けて行列の文の判定（[`crate::judge::matrices`]）に渡す。
//! 前は、宣言の行が無いものとして A・B を数の文字と読み、$AB=BA$ を「真」と答えていた。
//!
//! | 行 | 直した文 |
//! |---|---|
//! | `A,B∈M_2(ℝ)` と `AB=BA` | `@forall(A∈M_2(ℝ)) @forall(B∈M_2(ℝ)) (AB=BA)` |
//! | `S=A+B` もあるときの `S^(T)=A^(T)+B^(T)` | 決めた行の右辺 `(A+B)` を入れてから、同じに |
//! | `A,B∈GL_2(ℝ)`・`SL(2,ℝ)`・`O_2(ℝ)`・`SO_2(ℝ)` と `AB=BA` | `… (((@det A≠0)∧(@det B≠0))⇒(AB=BA))`（群に入る条件を仮定に。[`Group`]） |
//! | 仮定の行 `A^(T)=A`・`Q^(T)Q=I`（宣言した文字だけの、対称・直交） | `… ((A^(T)=A)⇒(文))` |
//!
//! ベクトルの宣言 $u,v\in\mathbb R^3$ も同じ（[`vectors`]。前は数の文字と読み、$u\times v=-v\times u$ を「偽」と答えていた）。仮定の行は
//! $\lvert u\rvert=1$・$u\cdot v=0$・$u\ne0$。$\mathbb R^n$ の n がスライダーで決まっていなければ、小さい n で調べる。
//!
//! - 決めた名前・スライダーの文字は、宣言があっても今までどおり（$A\in M_2(\mathbb R)$ は、所属の文）
//! - 成分が複素数・有理数・整数の宣言は、行列の式の等式 1 つだけ: 成分の分数式の等式は、実数全体で成り立つことと、複素数・有理数・整数の全部で成り立つことが同じ

use std::collections::BTreeMap;

use crate::eval::Params;
use crate::generic::{left_name, Scan};
use crate::parser::{Rel, Tok};

pub(crate) mod scalars;
pub(crate) mod undeclared;
mod vectors;

/// 宣言した行列 1 つ
#[derive(Debug, Clone, PartialEq)]
struct Letter {
    name: String,
    /// `M_2(ℝ)`（成分が実数でない宣言も、ℝ に替えたもの）
    space: String,
    /// 成分の集合の字
    field: char,
    /// 行列の群 GL・SL・O・SO の宣言なら、その名前
    group: Option<Group>,
}

/// 行列の群
#[derive(Debug, Clone, Copy, PartialEq)]
enum Group {
    General,
    Special,
    Orthogonal,
    Rotations,
}

impl Group {
    /// 次数 `size` の行列 `n` が入る条件
    fn conditions(self, n: &str, size: &str) -> Vec<String> {
        let one = || format!("@det {n}=1");
        let unit = if size.bytes().all(|b| b.is_ascii_digit()) { format!("I_{size}") } else { "I".into() };
        let turned = || format!("{n}^(T){n}={unit}");
        match self {
            Group::General => vec![format!("@det {n}≠0")],
            Group::Special => vec![one()],
            Group::Orthogonal => vec![turned()],
            Group::Rotations => vec![turned(), one()],
        }
    }

    /// 群の名前（ほかの行が決めていれば、その集合）
    fn name(self) -> &'static str {
        match self {
            Group::General => "GL",
            Group::Special => "SL",
            Group::Orthogonal => "O",
            Group::Rotations => "SO",
        }
    }

    /// 宣言の行の種類の文に書く言葉
    fn said(self) -> &'static str {
        match self {
            Group::General => "正則な行列",
            Group::Special => "行列式が 1 の行列",
            Group::Orthogonal => "直交行列",
            Group::Rotations => "行列式が 1 の直交行列",
        }
    }
}

/// 行列の群の文 `GL_2(ℝ)`・`{SL}_(3)(ℝ)`・`GL(2,ℝ)`・`O(2)`・`{SO}(n)` を、群の名前と、行列の全体 `M_2(ℝ)` の文に
fn group(t: &str) -> Option<(Group, String)> {
    let (g, rest) = [("GL", Group::General), ("SL", Group::Special), ("SO", Group::Rotations), ("O", Group::Orthogonal)]
        .iter()
        .find_map(|(n, g)| Some((*g, t.strip_prefix(&format!("{{{n}}}")).or_else(|| t.strip_prefix(n))?)))?;
    if rest.starts_with('_') {
        return Some((g, format!("M{rest}")));
    }
    let inside = rest.strip_prefix('(')?.strip_suffix(')')?;
    let (size, field) = match inside.split_once(',') {
        Some(p) => p,
        // 次数だけの O(n)・SO(n) は、実数の行列
        None if matches!(g, Group::Orthogonal | Group::Rotations) && (inside.bytes().all(|b| b.is_ascii_digit()) || inside.len() == 1 && inside.bytes().all(|b| b.is_ascii_lowercase())) && !inside.is_empty() => (inside, "ℝ"),
        None => return None,
    };
    Some((g, format!("M_{size}({field})")))
}

/// 正方行列の全体 `M_2(ℝ)`・`M_(n)(ℝ)` の次数の文
fn order(space: &str) -> &str {
    space.trim_start_matches("M_").split('(').find(|p| !p.is_empty()).map_or("", |p| p.trim_end_matches(')'))
}

/// 決めた行列の所属の行 `A∈SL_2(ℝ)`・`AB^(-1)∈GL_2(ℝ)`・`A∉SO(2)` を、群に入る条件の文に。`known` は、値か宣言のある名前か
fn belongs(line: &str, known: &dyn Fn(&str) -> bool) -> Option<String> {
    if !line.contains(['∈', '∉']) || line.contains(['⦃', '∣']) {
        return None;
    }
    let s = Scan::new(line)?;
    let k = s.find_outside(|t| matches!(t, Tok::Sym('∈' | '∉')))?;
    let left = s.chars(0, s.start(k));
    let (left, right) = (left.trim(), s.from(k + 1));
    let right: String = right.chars().filter(|c| !c.is_whitespace()).collect();
    let (g, whole) = group(&right)?;
    let (m, field, _) = space(&sized_letters(&whole))?;
    let size = order(&m).to_string();
    // 次数だけの O(n) の n は、数だけ
    if field != 'ℝ' || known(g.name()) || !right.contains('ℝ') && !size.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let own = Scan::new(left)?;
    if own.outside(|t| matches!(t, Tok::Comma | Tok::Rel(_) | Tok::Sym('≠' | '⇒' | '⇔' | '∧' | '∨' | '¬'))) || matches!(own.tok(0), Some(Tok::Op(o)) if matches!(o.as_str(), "forall" | "exists")) {
        return None;
    }
    // 転置の印のほかの名前が、どれも決めた名前
    let names: Vec<String> = own.names().into_iter().filter(|n| n != "T").collect();
    if names.is_empty() || !names.iter().all(|n| known(n)) {
        return None;
    }
    let v = if own.len_tokens() == 1 { left.to_string() } else { format!("({left})") };
    let all = g.conditions(&v, &size);
    let text = if let [one] = all.as_slice() { one.clone() } else { all.iter().map(|c| format!("({c})")).collect::<Vec<_>>().join("∧") };
    Some(if s.tok(k) == Some(&Tok::Sym('∉')) { format!("¬({text})") } else { text })
}

/// 行列の全体 `M_2(ℝ)`・`M_(2,3)(ℂ)`・`ℝ^(2×3)` か、行列の群 `GL_2(ℝ)` の、実数の行列の文と、成分の集合・群の名前
fn space(text: &str) -> Option<(String, char, Option<Group>)> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if let Some((g, whole)) = group(&t) {
        // 直交行列の条件 AᵀA=I は、実数の成分だけ
        return space(&sized_letters(&whole)).filter(|s| s.1 == 'ℝ' || matches!(g, Group::General | Group::Special) && s.1 == 'ℂ').map(|(m, f, _)| (m, f, Some(g)));
    }
    let field = t.chars().find(|c| "ℝℂℚℤ".contains(*c))?;
    let size = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric());
    let sizes = |s: &str| s.split([',', '×']).count() <= 2 && s.split([',', '×']).all(size);
    let shaped = match t.strip_prefix("M_") {
        Some(rest) => {
            let rest = rest.strip_suffix(')')?.strip_suffix(field)?.strip_suffix('(')?;
            sizes(rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(rest))
        }
        None => t.strip_prefix(field)?.strip_prefix("^(")?.strip_suffix(')').is_some_and(|r| r.contains('×') && sizes(r)),
    };
    shaped.then(|| (t.replace(field, "ℝ"), field, None))
}

/// 添字が 1 文字の `M_n(` を `M_(n)(` にした文（文字の添字は、括弧が無いと字句にならない）
fn sized_letters(line: &str) -> String {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    while k < c.len() {
        if let [ 'M', '_', n, '(', .. ] = c[k..] {
            if n.is_ascii_lowercase() {
                out += &format!("M_({n})(");
                k += 4;
                continue;
            }
        }
        out.push(c[k]);
        k += 1;
    }
    out
}

/// 宣言の行 `A,B∈M_2(ℝ)`・`P∈M_2(ℝ),Q∈M_3(ℝ)` の文字
fn read(line: &str) -> Option<Vec<Letter>> {
    if !line.contains('∈') || !line.contains(['ℝ', 'ℂ', 'ℚ', 'ℤ', 'O']) || line.contains(['@', '⦃', '=', '∧', '⇒']) {
        return None;
    }
    let line = sized_letters(line.trim());
    let s = Scan::new(&line)?;
    let mut out = Vec::new();
    let mut waiting: Vec<String> = Vec::new();
    // 次数だけの O(3)・SO(3)
    let mut bare = false;
    let mut k = 0;
    loop {
        let Tok::Var(v) = s.tok(k)? else { return None };
        if !v.chars().next()?.is_uppercase() && !crate::parser::is_greek_letter(v) {
            return None;
        }
        waiting.push(v.clone());
        match s.tok(k + 1)? {
            Tok::Comma => k += 2,
            Tok::Sym('∈') => {
                // 空間は、括弧の外の次の , まで
                let end = (k + 2..s.len_tokens()).find(|j| s.tok(*j) == Some(&Tok::Comma) && s.around(*j).is_empty());
                let set = s.chars(s.start(k + 2), end.map_or(s.len(), |e| s.start(e)));
                bare |= !set.contains(['ℝ', 'ℂ', 'ℚ', 'ℤ']);
                let (text, field, group) = space(&set)?;
                out.extend(waiting.drain(..).map(|name| Letter { name, space: text.clone(), field, group }));
                match end {
                    Some(e) => k = e + 1,
                    // Q∈O(3) だけの行は、数の行列 S と合わせて調べる今までの道（`views/expansion/isotropy.rs`）
                    None => return Some(out).filter(|v: &Vec<Letter>| !(bare && v.len() == 1 && v[0].space.contains(|c: char| c.is_ascii_digit()))),
                }
            }
            _ => return None,
        }
    }
}

/// ベクトルの宣言 `x∈[-∞,∞]×[-∞,∞]`・`x,y∈ℝ^(5)` の名前と、範囲の文（行列の文の中で使うときだけ、一緒に動かす）
fn sized_vectors(line: &str) -> Vec<(String, String)> {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let Some((left, right)) = t.split_once('∈') else { return Vec::new() };
    let power = right.strip_prefix("ℝ^").map(|p| p.trim_start_matches('(').trim_end_matches(')')).is_some_and(|p| p.parse::<usize>().is_ok_and(|n| n > 1));
    if !power && (right.split('×').count() < 2 || right.split('×').any(|f| f != "[-∞,∞]" && f != "ℝ")) {
        return Vec::new();
    }
    let one = |n: &str| match Scan::new(n)?.tok(0)? {
        Tok::Var(v) if crate::generic::body::written(v) == n => Some((v.clone(), right.to_string())),
        _ => None,
    };
    left.split(',').map(one).collect::<Option<_>>().unwrap_or_default()
}

/// 宣言の文字だけの、対称・交代・直交を仮定する行 `A^(T)=A`・`A^(T)=-A`・`Q^(T)Q=I`・`QQ^(T)=I`
pub(crate) fn assumes(line: &str, name: &str) -> bool {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let n = crate::generic::body::written(name);
    let turned = format!("{n}^(T)");
    let shapes = [
        format!("{turned}={n}"),
        format!("{n}={turned}"),
        format!("{turned}=-{n}"),
        format!("{turned}{n}=I"),
        format!("{n}{turned}=I"),
        format!("{n}^(2)={n}"),
        format!("{n}^(2)=I"),
        format!("{n}^(2)=O"),
    ];
    shapes.contains(&t)
}

/// 宣言の文字の、行列式・跡・階数の値を決める条件の行 $\lvert A\rvert=2$・$\operatorname{tr}A=0$・$\lvert A\rvert\ne0$（右辺は数だけ）
fn scalar_condition(line: &str, letters: &[Letter]) -> bool {
    let t = line.trim();
    let head = ["abs(", "@det", "@tr", "@rank"].iter().any(|w| t.starts_with(w));
    if !head || t.contains(['⇒', '⇔', '∧', '∨', ',', ';']) {
        return false;
    }
    let Some(s) = Scan::new(t) else { return false };
    let signs: Vec<usize> = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Rel(_) | Tok::Sym('≠')))).collect();
    let [k] = signs[..] else { return false };
    let (left, right) = (s.until(k), s.from(k + 1));
    let names = |t: &str| Scan::new(t).map(|s| s.names()).unwrap_or_default();
    let own = names(&left);
    names(&right).is_empty() && !own.is_empty() && own.iter().all(|n| letters.iter().any(|l| l.name == *n))
}

/// 宣言の行の、正方行列ごとの大きさと、群に入る条件（成分が実数のときだけ）
pub(crate) fn conditions(line: &str) -> Option<Vec<(String, Vec<String>)>> {
    // O(3) だけの行も
    let line = line.trim();
    let v = read(line).or_else(|| read(&format!("{line},Z∈M_9(ℝ)")).map(|mut v| {
        v.pop();
        v
    }))?;
    v.iter().map(|l| {
        let size = l.space.trim_start_matches("M_").trim_start_matches("ℝ^").trim_end_matches("(ℝ)").trim_matches(['(', ')']);
        let (r, c) = size.split_once([',', '×']).unwrap_or((size, size));
        let rows = l.group.map_or(Vec::new(), |g| g.conditions(&l.name, r)).into_iter().map(|t| t.replace(&format!("I_{r}"), "I")).collect();
        (l.field == 'ℝ' && r == c).then(|| (r.to_string(), rows))
    }).collect()
}

/// 文か（等号・大小・論理の記号がある）
fn states(s: &Scan) -> bool {
    s.outside(|t| matches!(t, Tok::Rel(_) | Tok::Sym('≠' | '⇒' | '⇔' | '∧' | '∨' | '¬' | '∈' | '∉' | '≽' | '≻' | '≼' | '≺'))) || matches!(s.tok(0), Some(Tok::Op(o)) if matches!(o.as_str(), "forall" | "exists"))
}

/// 名前 `n` の字句を `with` に替えた文
fn replaced(text: &str, n: &str, with: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let mut out = String::new();
    let mut from = 0;
    for k in s.uses(n).collect::<Vec<_>>() {
        out += &s.chars(from, s.start(k));
        out += with;
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 一覧の宣言した文字（決めた名前・スライダーを除く）
fn declared(lines: &[&str], params: &Params) -> Vec<Letter> {
    let settled = |n: &str| params.contains_key(n) || lines.iter().any(|l| left_name(l).as_deref() == Some(n));
    let mut out: Vec<Letter> = Vec::new();
    for l in lines.iter().filter_map(|l| read(l)).flatten() {
        // 同じ文字を 2 度宣言したら、後のもの
        out.retain(|m| m.name != l.name);
        out.push(l);
    }
    // 群の名前をほかの行が決めていれば、その集合
    out.retain(|l| !settled(&l.name) && l.group.is_none_or(|g| !settled(g.name())));
    out
}

/// 宣言の行を替えた文（ほかの機能が、所属の文と読まないように）
const MARK: &str = "@matrixletters";

thread_local! {
    /// 描く行の宣言の文
    static DECLARED: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// 描く行が、宣言した行列の仮定の行（`A^(2)=I`）なら、その文と文字
    static ASSUMED: std::cell::RefCell<Option<(String, String)>> = const { std::cell::RefCell::new(None) };
    /// 宣言から ∀ を付けた行
    static HEADED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 行の頭の ∀ が、書いてあったのでなく、宣言から付けたものか
pub(crate) fn headed(source: &str) -> bool {
    HEADED.with(|h| h.borrow().iter().any(|r| r.trim() == source.trim()))
}

/// 宣言の行を除いた式の一覧。描く行が宣言した文字の文なら、∀ を付けた文に直す。宣言が無ければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let before = rows.to_vec();
    let out = opened(src, rows, params);
    if !rows.is_empty() {
        let new = rows.iter().zip(&before).filter(|(r, b)| r.starts_with("@forall(") && !b.trim_start().starts_with("@forall(")).map(|(r, _)| r.clone()).collect();
        HEADED.with(|h| *h.borrow_mut() = new);
    }
    out
}

fn opened(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    ASSUMED.with(|a| a.take());
    // 行を読む中から、定義だけでもう一度呼ばれたときは、覚えたまま
    if !rows.is_empty() {
        vectors::forget();
    }
    let lines: Vec<&str> = src.lines().collect();
    for r in rows.iter_mut() {
        if let Some(t) = undeclared::groups(r, &|n| lines.iter().any(|l| left_name(l).as_deref() == Some(n))) {
            *r = t;
        }
        // 偏角・主値の対数のある ∀z∈ℂ (z≠0 ⇒ …) は、0 を除いた範囲の文
        if r.contains("∈ℂ") && r.contains("≠0") && ["{Arg}", "{Log}", "arg("].iter().any(|w| r.contains(w)) {
            if let Some(t) = crate::views::complex_sets::textbook::ranged(r) {
                *r = t;
            }
        }
    }
    if !src.contains('∈') && !rows.iter().any(|r| r.contains(['∈', '∉'])) {
        undeclared::open(&lines, rows, params);
        return Ok(None);
    }
    // 宣言の行そのもの（決めた名前の A∈M_2(ℝ) は、所属の文のまま）
    for r in rows.iter_mut() {
        let settled = |n: &str| params.contains_key(n) || lines.iter().any(|l| left_name(l).as_deref() == Some(n));
        if read(r.trim()).is_some_and(|v| v.iter().all(|l| !settled(&l.name) && l.group.is_none_or(|g| !settled(g.name())))) {
            DECLARED.with(|d| *d.borrow_mut() = r.trim().to_string());
            *r = MARK.into();
        }
    }
    for r in rows.iter_mut() {
        let known = |n: &str| params.contains_key(n) || lines.iter().any(|l| left_name(l).as_deref() == Some(n) || read(l).is_some_and(|v| v.iter().any(|x| x.name == n)));
        if let Some(t) = belongs(r.trim(), &known) {
            *r = t;
        }
    }
    let own: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    // 自分の行の宣言は、自分には使わない
    let letters = declared(&lines, params);
    // 行列の入らない行の、ベクトルの宣言
    vectors::open(&lines, rows, params, &letters.iter().map(|l| l.name.as_str()).collect::<Vec<_>>())?;
    if letters.is_empty() {
        undeclared::open(&lines, rows, params);
        return Ok(None);
    }
    // 文字か、その成分 A_12（字句では 1 つの名前 A12）
    let part = |v: &str, n: &str| v.strip_prefix(n).is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()));
    // 宣言した文字を使って決めた名前と、その右辺（中の名前も開いたもの）
    // 自分の行 A_12=A_21 は、A_12 を決める行ではない
    let defined: Vec<String> = lines.iter().filter(|l| !own.iter().any(|o| o == l.trim())).filter_map(|l| left_name(l)).collect();
    let uses = |text: &str, n: &str| {
        let entry = |v: &str| part(v, n) && (v == n || !params.contains_key(v) && !defined.iter().any(|d| d == v));
        Scan::new(text).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if entry(v))))
    };
    let mut made: BTreeMap<String, String> = BTreeMap::new();
    // 画面は、自分の行を一覧に入れずに頼む
    let all: Vec<&str> = lines.iter().copied().chain(own.iter().map(String::as_str)).collect();
    for _ in 0..all.len() {
        let before = made.len();
        for l in &all {
            let Some(name) = left_name(l).filter(|n| !made.contains_key(n) && !letters.iter().any(|x| part(n, &x.name))) else { continue };
            let Some(right) = Scan::new(l).filter(|s| s.tok(1) == Some(&Tok::Rel(Rel::Eq))).map(|s| s.from(2)) else { continue };
            let opened = made.iter().try_fold(right, |t, (n, v)| replaced(&t, n, &format!("({v})")));
            if let Some(t) = opened.filter(|t| letters.iter().any(|x| uses(t, &x.name))) {
                made.insert(name, t);
            }
        }
        if made.len() == before {
            break;
        }
    }
    // 行列の値の関数 X(t)=e^(tA)（自分の行 X'(t)=AX(t) の X も開く）
    let curves: Vec<(String, String, String)> = all
        .iter()
        .filter_map(|l| undeclared::curve(l))
        .filter_map(|(x, t, body)| Some((x, t, made.iter().try_fold(body, |b, (n, v)| replaced(&b, n, &format!("({v})")))?)))
        .filter(|(x, _, body)| !letters.iter().any(|l| l.name == *x) && letters.iter().any(|l| uses(body, &l.name)))
        .collect();
    for (row, own) in rows.iter_mut().zip(&own) {
        // ベクトルの段が読んだ行
        if row.trim() != own {
            continue;
        }
        let Some(s) = Scan::new(own) else { continue };
        // S=A+B は、宣言した行列で決める行（ほかの行が決めた名前の 2 行目は、等式）
        if let Some(n) = left_name(own).filter(|n| made.contains_key(n) && s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && lines.iter().filter(|l| l.trim() != own).all(|l| left_name(l).as_deref() != Some(n))) {
            let names: Vec<String> = letters.iter().filter(|x| uses(&made[&n], &x.name)).map(|x| crate::expand::screen_name(&x.name).to_string()).collect();
            DECLARED.with(|d| *d.borrow_mut() = format!("{n}\n{}", names.join("、")));
            *row = MARK.into();
            continue;
        }
        if let Some((x, _, body)) = undeclared::curve(own).and_then(|c| curves.iter().find(|d| d.0 == c.0)).filter(|c| lines.iter().filter(|l| l.trim() != own).all(|l| left_name(l).as_deref() != Some(&c.0))) {
            let names: Vec<String> = letters.iter().filter(|l| uses(body, &l.name)).map(|l| crate::expand::screen_name(&l.name).to_string()).collect();
            DECLARED.with(|d| *d.borrow_mut() = format!("{x}\n{}", names.join("、")));
            *row = MARK.into();
            continue;
        }
        if read(own).is_some() || !states(&s) || own.contains('∣') {
            continue;
        }
        // 等式の条件 AB=BA・A²=A もある文（textbook/matrix_rules.rs）。開く定義の行 S=A+B は条件に数えない
        let only = lines.iter().any(|l| l.trim() != own && !l.contains('∈') && !letters.iter().any(|x| assumes(l, &x.name)) && !crate::generic::left_name(l).is_some_and(|n| made.contains_key(&n)));
        // 大きさの決まった行列の |A|=0・tr A=0 の下の文は、文字の行列の計算で決まらなければ、成分の計算へ
        let by_parts = lines.iter().any(|l| l.trim() != own && scalar_condition(l, &letters)) && letters.iter().all(|l| matches!(l.space.as_str(), "M_2(ℝ)" | "M_3(ℝ)"));
        let open = |t: &str| crate::derivatives::answered(t).is_some_and(|a| a.kind.contains("決められません"));
        if let Some((text, notes)) = only.then(|| crate::textbook::matrix_rules::under(&lines, own, params)).flatten().filter(|(t, _)| !(by_parts && open(t))) {
            crate::derivatives::ahead::note(&text, notes);
            *row = text;
            continue;
        }
        let own = &curves.iter().try_fold(own.clone(), |t, c| undeclared::applied(&t, c)).unwrap_or_else(|| own.clone());
        let Some(text) = made.iter().try_fold(own.clone(), |t, (n, v)| replaced(&t, n, &format!("({v})"))) else { continue };
        let used: Vec<&Letter> = letters.iter().filter(|l| uses(&text, &l.name)).collect();
        // |A|=0・tr A=0 の下の A²=O は、仮定でなく主張
        let premised = by_parts && lines.iter().take_while(|l| l.trim() != own).any(|l| scalar_condition(l, &letters));
        if let Some(l) = used.iter().find(|l| !premised && assumes(own, &l.name)) {
            ASSUMED.with(|a| *a.borrow_mut() = Some((own.clone(), crate::expand::screen_name(&l.name).to_string())));
            continue;
        }
        if used.is_empty() {
            continue;
        }
        // |A|=2 の行は、下の行の条件。群から選んだ A∈SO(n) の det A=1・式の det(AB−BA)=0 は主張
        let bare: String = own.chars().filter(|c| !matches!(c, ' ' | '(' | ')')).collect();
        let bare = bare.split(['=', '≠', '<', '>']).next().unwrap_or_default().trim_start_matches("abs").trim_start_matches("@det").trim_start_matches("@tr");
        // 下に A の行があるときだけ条件。終わりの行 tr A=1 は、どの A でもと読む主張
        let below = lines.iter().skip_while(|l| l.trim() != own).skip(1).any(|l| used.iter().any(|x| uses(l, &x.name)));
        let alone = matches!(used.as_slice(), [l] if l.group.is_none() && l.name == bare);
        if alone && below && scalar_condition(own, &letters) && !lines.iter().take_while(|l| l.trim() != own).any(|l| scalar_condition(l, &letters) || used.iter().any(|x| assumes(l, &x.name))) {
            ASSUMED.with(|a| *a.borrow_mut() = Some((own.clone(), used.iter().map(|l| crate::expand::screen_name(&l.name).to_string()).collect::<Vec<_>>().join("、"))));
            continue;
        }
        let mut assumed: Vec<String> = lines.iter().filter(|l| l.trim() != own && used.iter().any(|x| assumes(l, &x.name))).map(|l| l.trim().to_string()).collect();
        // 上の行の |A|=2・tr A=0
        assumed.extend(lines.iter().take_while(|l| l.trim() != own).filter(|l| scalar_condition(l, &letters) && used.iter().any(|x| uses(l, &x.name))).map(|l| l.trim().to_string()));
        if let Some(l) = used.iter().find(|l| l.field != 'ℝ') {
            // 成分の分数式の等式 1 つだけは、実数で調べれば足りる
            if !Scan::new(&text).is_some_and(|s| plain_operators(&s)) || !assumed.is_empty() {
                return Err(format!("成分が {} の行列 {} を動く文は、行列の式の等式 1 つだけ調べられます（ほかの文は、M_n(ℝ) と宣言してください）", l.field, crate::expand::screen_name(&l.name)));
            }
        }
        // 群に入る条件（GL・SL の複素数の行列の等式も、実数の GL・SL で調べれば足りる）
        assumed.extend(used.iter().flat_map(|l| l.group.map_or(Vec::new(), |g| g.conditions(&crate::generic::body::written(&l.name), order(&l.space)))));
        let moving = lines.iter().flat_map(|l| sized_vectors(l)).filter(|(n, _)| !params.contains_key(n) && !defined.contains(n) && uses(&text, n));
        let moving: String = moving.map(|(n, set)| format!("@forall({}∈{set}) ", crate::generic::body::written(&n))).collect();
        let heads: String = used.iter().map(|l| format!("@forall({}∈{}) ", crate::generic::body::written(&l.name), l.space)).collect::<String>() + &moving;
        *row = match assumed.as_slice() {
            [] => format!("{heads}{text}"),
            v => format!("{heads}(({})⇒({text}))", v.iter().map(|l| format!("({l})")).collect::<Vec<_>>().join("∧")),
        };
    }
    Ok(Some(lines.into_iter().filter(|l| read(l).is_none_or(|v| !v.iter().all(|x| letters.contains(x)))).collect::<Vec<_>>().join("\n")))
}

/// 描いた行の種類の文を、調べた範囲に合わせる（$\mathbb R^n$ の文を、小さい n で調べたとき）
pub(crate) fn limited(sizes: &str, kind: &str) -> Option<String> {
    vectors::limited(sizes, kind)
}

/// 描く行の $\mathbb R^n$ の文を調べる、n の値の文
pub(crate) fn sizes(source: &str) -> Option<String> {
    vectors::sizes(source)
}

/// 1 つの等式で、使う演算が行列式・跡・ブロック・クロネッカー積だけか
fn plain_operators(s: &Scan) -> bool {
    let fits = |t: &Tok| match t {
        Tok::Op(o) => matches!(o.as_str(), "det" | "tr" | "adj"),
        Tok::Func(_) => false,
        Tok::Sym(c) => matches!(c, '⊗'),
        Tok::Rel(r) => *r == Rel::Eq,
        Tok::Var(v) => !matches!(v.as_str(), "†" | "∗"),
        _ => true,
    };
    (0..s.len_tokens()).all(|k| s.tok(k).is_some_and(fits)) && (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Rel(_)))).count() == 1
}

/// 宣言の行（まだ決めていない文字）の種類の文
pub(crate) fn told(source: &str, params: &Params) -> Option<String> {
    if let Some(t) = vectors::told(source) {
        return Some(t);
    }
    if let Some((_, n)) = ASSUMED.with(|a| a.borrow().clone()).filter(|a| a.0 == source.trim()) {
        return crate::views::expansion::declared(source, params).or(Some(format!("{n} についての仮定。{n} の入ったほかの等式は、この条件の下で成り立つかを確かめます")));
    }
    if source != MARK {
        return None;
    }
    let text = DECLARED.with(|d| d.borrow().clone());
    if let Some((name, by)) = text.split_once('\n') {
        crate::expand::mark_def_line(name, None);
        return Some(format!("{} の定義（決めていない行列 {by} の式。{0} の入ったほかの等式は、どの {by} でも成り立つかを確かめます）", crate::expand::screen_name(name)));
    }
    let v = read(&text)?;
    let names: Vec<String> = v.iter().map(|l| crate::expand::screen_name(&l.name)).collect();
    let field = |c: char| match c {
        'ℝ' => "実数",
        'ℂ' => "複素数",
        'ℚ' => "有理数",
        _ => "整数",
    };
    let mut texts: Vec<String> = Vec::new();
    for l in &v {
        let size = l.space.trim_start_matches("M_").trim_start_matches("ℝ^").trim_end_matches("(ℝ)").trim_matches(['(', ')']);
        let size = match size.split_once([',', '×']) {
            Some((r, c)) => format!("{r}×{c}"),
            None => format!("{size}×{size}"),
        };
        let t = format!("成分が{}の {size} の{}", field(l.field), l.group.map_or("行列", Group::said));
        if !texts.contains(&t) {
            texts.push(t);
        }
    }
    let names = names.join("、");
    Some(format!("{names} は、{}（決めていない）。{names} の入ったほかの等式は、どの行列でも成り立つかを確かめます", texts.join("、")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(src: &str, own: &str) -> String {
        let mut rows = [own.to_string()];
        open(src, &mut rows, &Params::new()).unwrap();
        rows[0].clone()
    }

    #[test]
    fn statements_get_their_quantifiers() {
        assert_eq!(row("A,B∈M_2(ℝ)", "AB=BA"), "@forall(A∈M_2(ℝ)) @forall(B∈M_2(ℝ)) AB=BA");
        // 使わない文字は付けない
        assert_eq!(row("A,B∈M_(2,3)(ℝ)", "A=2A"), "@forall(A∈M_(2,3)(ℝ)) A=2A");
        assert_eq!(row("P∈ℝ^(2×3),Q∈M_2(ℝ)", "QP=P"), "@forall(P∈ℝ^(2×3)) @forall(Q∈M_2(ℝ)) QP=P");
        // 決めた行を開く
        assert_eq!(row("A,B∈M_2(ℝ)\nS=A+B", "S^(T)=S"), "@forall(A∈M_2(ℝ)) @forall(B∈M_2(ℝ)) (A+B)^(T)=(A+B)");
        assert_eq!(row("A,B∈M_2(ℝ)\nS=A+B", "S=A+B"), MARK);
        assert_eq!(row("A,B∈M_2(ℝ)", "S=A+B"), MARK);
        assert_eq!(row("A,B∈M_2(ℝ)\nS=A+B", "S=S^(T)"), "@forall(A∈M_2(ℝ)) @forall(B∈M_2(ℝ)) (A+B)=(A+B)^(T)");
        // 仮定の行
        assert_eq!(row("A∈M_2(ℝ)\nA^(T)=A", "@det A=1"), "@forall(A∈M_2(ℝ)) (((A^(T)=A))⇒(@det A=1))");
        // ベクトルの宣言も一緒に
        assert_eq!(row("A∈M_2(ℝ)\nx∈[-∞,∞]×[-∞,∞]", "Ax=x"), "@forall(A∈M_2(ℝ)) @forall(x∈[-∞,∞]×[-∞,∞]) Ax=x");
        assert_eq!(row("A∈M_n(ℝ)", "@tr A=1"), "@forall(A∈M_(n)(ℝ)) @tr A=1");
        // 行列の群
        assert_eq!(row("A∈GL_(n)(ℝ)", "@det A>0"), "@forall(A∈M_(n)(ℝ)) (((@det A≠0))⇒(@det A>0))");
        assert_eq!(row("A,B∈SO(2)", "@det A=1"), "@forall(A∈M_2(ℝ)) (((A^(T)A=I_2)∧(@det A=1))⇒(@det A=1))");
        assert_eq!(row("A∈O(n)", "A∈O(n)"), MARK);
        assert_eq!(row("A∈O(3)", "@det A=1"), "@det A=1");
        assert_eq!(row("A,B∈O(3)\nO=⦃1,2⦄", "@det A=1"), "@det A=1");
        // 決めた名前・宣言だけの行・値の行は、そのまま
        assert_eq!(row("A∈M_2(ℝ)\nA=⟦1,2;3,4⟧", "A^(T)=A"), "A^(T)=A");
        assert_eq!(row("A=⟦1,2;3,4⟧", "A∈M_2(ℝ)"), "A∈M_2(ℝ)");
        assert_eq!(row("A∈M_2(ℝ)", "A∈M_2(ℝ)"), "@matrixletters");
        assert_eq!(row("A∈M_2(ℝ)", "x+1=y"), "x+1=y");
        assert_eq!(row("a∈ℝ", "a=1"), "a=1");
    }

    #[test]
    fn groups_of_matrices_become_conditions() {
        assert_eq!(row("A,B∈GL_2(ℝ)", "AB=BA"), "@forall(A∈M_2(ℝ)) @forall(B∈M_2(ℝ)) (((@det A≠0)∧(@det B≠0))⇒(AB=BA))");
        assert_eq!(row("A∈SL(3,ℝ)", "@det A=1"), "@forall(A∈M_3(ℝ)) (((@det A=1))⇒(@det A=1))");
        assert_eq!(row("P∈SO_2(ℝ)", "@det P=1"), "@forall(P∈M_2(ℝ)) (((P^(T)P=I_2)∧(@det P=1))⇒(@det P=1))");
        assert_eq!(row("A,B∈GL_2(ℂ)", "AB=BA"), "@forall(A∈M_2(ℝ)) @forall(B∈M_2(ℝ)) (((@det A≠0)∧(@det B≠0))⇒(AB=BA))");
        // 決めた行列の所属
        assert_eq!(row("A=⟦2,1;1,1⟧", "A∈SL_2(ℝ)"), "@det A=1");
        assert_eq!(row("A=⟦2,1;1,1⟧", "A∉SO(2)"), "¬((A^(T)A=I_2)∧(@det A=1))");
        assert_eq!(row("A=⟦2,1;1,1⟧
B=⟦1,3;0,1⟧", "AB^(-1)∈GL_2(ℝ)"), "@det (AB^(-1))≠0");
        // 1 文字だけの O(2) は、等方の行が読む
        assert_eq!(row("", "P∈O(2)"), "P∈O(2)");
        assert_eq!(row("", "A∈GL_2(ℝ)"), MARK);
    }

    #[test]
    fn other_fields_only_for_identities() {
        assert_eq!(row("A,B∈M_2(ℂ)", "AB=BA"), "@forall(A∈M_2(ℝ)) @forall(B∈M_2(ℝ)) AB=BA");
        let mut rows = ["A^(†)=A".to_string()];
        assert!(open("A∈M_2(ℂ)", &mut rows, &Params::new()).is_err());
        let mut rows = ["@det A>=0".to_string()];
        assert!(open("A∈M_2(ℚ)", &mut rows, &Params::new()).is_err());
    }
}
