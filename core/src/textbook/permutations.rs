//! 置換と対称群の書き方（文書 35 の DT1）: $\sigma\in S_n$・$\sigma(i)$・$\sigma\circ\tau$・$\sigma^{-1}$・$\operatorname{sgn}(\sigma)$・2 行の書き方・
//! 巡回の書き方 $(1\ 2\ 3)$ を、辞書順の番号（1, …, n!。[`crate::permutation`]）の整数の式に直す。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | `@sumset(sigma; sigma∈S_3) …` | `@sumset(sigma; 1<=sigma<=6) …` |
//! | `@forall(sigma∈S_3)`・`⦃sigma∣sigma∈S_3⦄` | `sigma∈(ℤ∩[1,6])` |
//! | `sigma(i)`・`(sigma∘tau)(i)`・`sigma^(-1)(i)` | `@permute(0,3,…,i)` |
//! | `sign(sigma)` | `@permute(1,3,sigma,0)` |
//! | `{count}(S_3)` | `6` |
//! | `@prodset(i; ⊤)`・`@prodset(i; i<j)`（中に σ(i)） | 番号の範囲 1, …, n を足す |
//!
//! - 新しい読みにするのは、行の形で決まるときだけ: 対称群は `σ∈S_n`・`#S_n`・それだけの行で、同じ名前の数列・集合・値の行が無いとき。
//!   置換の文字は、その ∈ の範囲の中か、置換の値を決めた行（[`constant`]）の名前
//!   （2 行の書き方は行列と同じ形なので、行列として使っている名前 $v\cdot\sigma v$・$\det\sigma$ は行列のまま。[`tables`]）
//! - 名前を付けた置換は、使う行に番号を直に入れる（その行が変われば計算し直す。[`super::depends`]）
//! - 行の絵のために、置換を決めた行（[`constant_of`]）と、置換の集合の行（[`set_of`]）を覚える（描くのは `views/permutation.rs`）

mod tables;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use super::{Read, Sheet};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};
use crate::permutation::{self as group, What, MAX};

/// 全部の置換を足し合わせる和・積・∀ の n の上限（これより大きいと、項が $n!$ 個で終わらない）
const TERMS: usize = 8;

/// 置換の名前によく使う文字（2 行の書き方・巡回の書き方だけで、置換と決める）
const LETTERS: [&str; 8] = ["sigma", "tau", "rho", "varsigma", "mu", "nu", "eta", "pi"];

/// 名前を付けた置換
#[derive(Debug, Clone)]
struct Named {
    images: Vec<usize>,
    /// 場合分けの関数 `sigma(k)=@cases(…)` で決めたもの（σ(i) は、その関数の値のまま）
    function: bool,
    /// 巡回の書き方で決めたもの（書いていない番号は動かないので、どの番号にも値がある）
    ring: bool,
    /// 決めた行の文（同じ名前の 2 つ目の行 `rho=(1 3)` は、等しいかを聞く文）
    line: String,
}

/// 式の一覧から分かる、置換の名前
#[derive(Debug, Clone, Default)]
pub(crate) struct Names {
    /// ほかの行が決めている名前
    heads: BTreeSet<String>,
    constants: BTreeMap<String, Named>,
    /// 置換の集合の名前と、n
    sets: BTreeMap<String, usize>,
    /// ベクトル・行列の値を決めた名前
    things: BTreeSet<String>,
    /// この行に関わる書き方が、一覧に 1 つも無い
    idle: bool,
}

thread_local! {
    /// 置換を決めた行の文・名前・置換
    static CONSTANTS: RefCell<Vec<(String, String, Vec<usize>)>> = const { RefCell::new(Vec::new()) };
    /// 置換の集合の行（書き直した文）と、n
    static SETS: RefCell<Vec<(String, usize)>> = const { RefCell::new(Vec::new()) };
    /// 置換を動かす文字と、n
    static MOVING: RefCell<Vec<(String, usize)>> = const { RefCell::new(Vec::new()) };
}

/// 巡回の書き方の置換を決める行 `σ=(1 2 3)∈S_3` は、`σ=(1 2 3)`（どの群の元かを書き添えたもの）
pub(crate) fn plain(line: &str) -> Option<&str> {
    let (head, group) = line.rsplit_once('∈')?;
    let n: usize = group.trim().strip_prefix("S_")?.trim_matches(['(', ')']).parse().ok()?;
    let (name, cycles) = head.split_once('=')?;
    let numbers: Vec<usize> = cycles.split(|c: char| !c.is_ascii_digit()).filter(|t| !t.is_empty()).map(|t| t.parse().ok()).collect::<Option<_>>()?;
    let shaped = cycles.trim().starts_with('(') && cycles.trim().ends_with(')') && cycles.contains(' ') && cycles.chars().all(|c| c.is_ascii_digit() || matches!(c, '(' | ')' | ' '));
    (shaped && name.trim().chars().all(|c| c.is_ascii_lowercase()) && !name.trim().is_empty() && numbers.iter().all(|k| (1..=n).contains(k))).then(|| head.trim_end())
}

/// 式の一覧を読み直す前に、覚えた行を消す
pub(super) fn forget() {
    FREE.with(|f| *f.borrow_mut() = None);
    CONSTANTS.with(|c| c.borrow_mut().clear());
    SETS.with(|c| c.borrow_mut().clear());
    MOVING.with(|c| c.borrow_mut().clear());
}

/// 行が置換 1 つを決めた行なら、その名前と置換
pub(crate) fn constant_of(line: &str) -> Option<(String, Vec<usize>)> {
    CONSTANTS.with(|c| c.borrow().iter().find(|x| x.0 == line.trim()).map(|x| (x.1.clone(), x.2.clone())))
}

/// 行が置換の集合の行なら、n
pub(crate) fn set_of(line: &str) -> Option<usize> {
    SETS.with(|c| c.borrow().iter().find(|x| x.0 == line.trim()).map(|x| x.1))
}

/// 文字の字句（字句では虚数単位になる i も、番号の文字）
fn letter(t: Option<&Tok>) -> Option<String> {
    match t? {
        Tok::Var(v) => Some(v.clone()),
        Tok::Const(Constant::I) => Some("i".into()),
        _ => None,
    }
}

fn int(t: Option<&Tok>) -> Option<usize> {
    if let Some(Tok::Num(v)) = t { (v.fract() == 0.0 && (1.0..=1e6).contains(v)).then_some(*v as usize) } else { None }
}

/// 2 行の書き方 `⟦1,2,3;2,1,3⟧`（`at` は ⟦）の置換と、⟧ の字句
fn two_rows(s: &Scan, at: usize) -> Option<(Vec<usize>, usize)> {
    if s.tok(at) != Some(&Tok::LMat) {
        return None;
    }
    let end = s.close(at)?;
    let mut rows = vec![Vec::new()];
    for k in at + 1..end {
        match s.tok(k)? {
            Tok::Comma => {}
            Tok::Semi => rows.push(Vec::new()),
            t => rows.last_mut()?.push(int(Some(t))?),
        }
    }
    let [top, bottom] = rows.as_slice() else { return None };
    if top.len() < 2 || top.len() != bottom.len() || group::rank(top).is_none() || group::rank(bottom).is_none() {
        return None;
    }
    let mut out = vec![0; top.len()];
    top.iter().zip(bottom).for_each(|(a, b)| out[a - 1] = *b);
    Some((out, end))
}

/// 巡回の書き方 `(1 2 3)`（`at` は開き括弧。番号は 2 つ以上）の置換と、閉じ括弧の字句
fn cycle(s: &Scan, at: usize) -> Option<(Vec<usize>, usize)> {
    if s.tok(at) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(at)?;
    let ring: Vec<usize> = (at + 1..end).map(|k| int(s.tok(k))).collect::<Option<_>>()?;
    let n = *ring.iter().max()?;
    if ring.len() < 2 || n > MAX || ring.iter().enumerate().any(|(k, v)| ring[..k].contains(v)) {
        return None;
    }
    let mut out: Vec<usize> = (1..=n).collect();
    (0..ring.len()).for_each(|k| out[ring[k] - 1] = ring[(k + 1) % ring.len()]);
    Some((out, end))
}

/// 巡回の書き方のある行か。空白で区切った違う番号の並びは、数の積・桁の区切りには書かない
fn cyclic(s: &Scan) -> bool {
    (0..s.len_tokens()).any(|k| cycle(s, k).is_some())
}

/// 場合分けで決めた関数 `sigma(k)=@cases(2,k=1;1,k=2;3,k=3)` の、名前と置換
fn by_cases(s: &Scan) -> Option<(String, Vec<usize>)> {
    let (Tok::Var(name), Tok::LParen, k, Tok::RParen, Tok::Rel(Rel::Eq), Tok::Op(o), Tok::LParen) = (s.tok(0)?, s.tok(1)?, letter(s.tok(2))?, s.tok(3)?, s.tok(4)?, s.tok(5)?, s.tok(6)?) else {
        return None;
    };
    let end = s.close(6).filter(|e| o == "cases" && e + 1 == s.len_tokens())?;
    let mut pairs = Vec::new();
    let mut at = 7;
    while at < end {
        // 値, k = 番号
        let (v, Tok::Comma, var, Tok::Rel(Rel::Eq), i) = (int(s.tok(at))?, s.tok(at + 1)?, letter(s.tok(at + 2))?, s.tok(at + 3)?, int(s.tok(at + 4))?) else { return None };
        if var != k || at + 5 < end && s.tok(at + 5) != Some(&Tok::Semi) {
            return None;
        }
        pairs.push((i, v));
        at += 6;
    }
    let mut out = vec![0; pairs.len()];
    for (i, v) in pairs {
        *out.get_mut(i - 1).filter(|o| **o == 0)? = v;
    }
    group::rank(&out)?;
    Some((name.clone(), out))
}

/// 行の中で、名前が置換として使われているか: `sign(σ)`・`σ∘τ`・`σ^(-1)(2)`
/// （小文字の名前の値 `p(4)`・`p(i)` と `{ord}(p)` も）。`others` は、2 行 3 列より大きい置換の形で決めた名前の全部
/// （行列ならべきも積も無い形なので、`p^2`・`p q` も置換）
fn used_as_permutation(s: &Scan, name: &str, others: &[String]) -> bool {
    let wide = others.iter().any(|o| o == name);
    let small = name.starts_with(|c: char| c.is_ascii_lowercase());
    let result = s.uses(name).any(|k| {
        let before = |d: usize| k.checked_sub(d).and_then(|j| s.tok(j));
        let inverse = s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::Minus) && s.tok(k + 6) == Some(&Tok::LParen);
        before(1) == Some(&Tok::Func(Func::Sign))
            || before(1) == Some(&Tok::LParen) && before(2) == Some(&Tok::Func(Func::Sign)) && s.tok(k + 1) == Some(&Tok::RParen)
            || before(1) == Some(&Tok::Compose)
            || s.tok(k + 1) == Some(&Tok::Compose)
            || inverse
            || before(1) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::RParen) && matches!(before(2), Some(Tok::Var(o)) if o == "ord")
            || small && s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::RParen) && (int(s.tok(k + 2)).is_some() || letter(s.tok(k + 2)).is_some_and(|v| ["i", "j", "k", "l", "m", "n"].contains(&v.as_str())))
            // p(q(4))
            || small && s.tok(k + 1) == Some(&Tok::LParen) && matches!(s.tok(k + 2), Some(Tok::Var(o)) if others.contains(o)) && s.tok(k + 3) == Some(&Tok::LParen)
            // 動く置換 g∈S_n の隣
            || wide && [k.checked_sub(1), Some(k + 1)].into_iter().flatten().any(|j| matches!(s.tok(j), Some(Tok::Var(g)) if s.uses(g).any(|u| s.tok(u + 1) == Some(&Tok::Sym('∈')) && matches!(s.tok(u + 2), Some(Tok::Var(m)) if ["S", "frak_S"].iter().any(|n| m.strip_prefix(n).is_some_and(|r| r.bytes().all(|b| b.is_ascii_digit())))))))
            || wide && (s.tok(k + 1) == Some(&Tok::Caret) || matches!(s.tok(k + 1), Some(Tok::Var(o)) if others.contains(o)) || matches!(before(1), Some(Tok::Var(o)) if others.contains(o)))
    });
    result
}

/// 行の頭の、決めている名前（`a_(n)=…` は a、`f(x)=…` は f）
fn head(s: &Scan) -> Option<(String, bool)> {
    let Tok::Var(v) = s.tok(0)? else { return None };
    match s.tok(1)? {
        Tok::Rel(Rel::Eq) => Some((v.clone(), false)),
        Tok::LParen => (s.tok(s.close(1)? + 1) == Some(&Tok::Rel(Rel::Eq))).then(|| (v.clone(), true)),
        Tok::Sub => (s.tok(s.close(2)? + 1) == Some(&Tok::Rel(Rel::Eq))).then(|| (v.clone(), true)),
        _ => None,
    }
}

/// 置換の書き方があるかもしれない文か（字の並びだけ）
fn maybe(line: &str) -> bool {
    let ring = |l: &str| l.split('(').skip(1).any(|t| t.split(')').next().is_some_and(|t| t.trim().contains(' ') && t.chars().all(|c| c.is_ascii_digit() || c == ' ')));
    ["S_", "frak_S", "sign", "∘", "=⟦", "= ⟦"].iter().any(|w| line.contains(w)) || ring(line) || LETTERS.iter().any(|l| line.trim_start().trim_start_matches('{').starts_with(l))
}

impl Names {
    pub(super) fn read(sheet: &Sheet) -> Names {
        if !sheet.lines.iter().any(|l| maybe(l)) {
            return Names { idle: true, ..Names::default() };
        }
        let read: Vec<(&String, Scan)> = sheet.lines.iter().filter_map(|l| Some((l, Scan::new(l)?))).collect();
        let scans: Vec<&Scan> = read.iter().map(|x| &x.1).collect();
        let mut out = Names::default();
        for s in &scans {
            for name in super::entries::declared(s) {
                out.heads.insert(format!("{name}_"));
                out.heads.insert(name);
            }
            // ℓ(σ)=3 は、ℓ を決めた行ではない
            let count = matches!((s.tok(0), s.tok(2)), (Some(Tok::Var(f)), Some(Tok::Var(v))) if matches!(f.as_str(), "ell" | "inv") && LETTERS.contains(&v.as_str()));
            if let Some((name, indexed)) = head(s).filter(|_| !count) {
                // S = … の行があっても、S_3 は別の名前。S_n = … なら、S_3 はその項
                out.heads.insert(if indexed { format!("{name}_") } else { name.clone() });
                out.heads.insert(name);
            }
        }
        let wide: Vec<String> = scans.iter().filter_map(|s| head(s).filter(|h| !h.1 && two_rows(s, 2).is_some_and(|p| p.0.len() > 2 && p.1 + 1 == s.len_tokens())).map(|h| h.0)).collect();
        let used = |name: &str| scans.iter().any(|s| used_as_permutation(s, name, &wide));
        let things = tables::things(&scans, &used);
        // 置換を決めた行。ほかの置換で決めた行 ρ = σ∘τ もあるので、増えなくなるまで
        loop {
            let before = out.constants.len();
            for (text, s) in &read {
                if let Some((name, p)) = by_cases(s).filter(|(n, _)| used(n)) {
                    out.constants.entry(name).or_insert(Named { images: p, function: true, ring: false, line: text.to_string() });
                    continue;
                }
                let Some((name, false)) = head(s) else { continue };
                if out.constants.contains_key(&name) || sheet.params.contains_key(&name) {
                    continue;
                }
                let line = Line { s, names: &out, sheet, scopes: Vec::new(), n: 0, used: RefCell::default(), literal: true };
                let Some((Perm::Known(p), end)) = line.product(2) else { continue };
                let written = two_rows(s, 2).is_some() || cycle(s, 2).is_some();
                // 巡回の書き方は、どの名前でも（座標は除く）。2 行の書き方は、ふつうの行列と同じ形なので名前と使い方で
                let ring = cycle(s, 2).is_some() && !["x", "y", "z"].contains(&name.as_str());
                let named = ring || LETTERS.iter().any(|l| name.trim_end_matches(|c: char| c.is_ascii_digit()) == *l);
                // 2 行の書き方だけの行は、行列として使っていれば行列。2×2 で上の行が 1, 2 の順でないものも
                let table = two_rows(s, 2).is_some_and(|t| t.1 + 1 == s.len_tokens());
                let turned = p.len() == 2 && int(s.tok(3)) != Some(1);
                if table && !used(&name) && (turned || scans.iter().any(|s| tables::used_as_matrix(s, &name, &things, false))) {
                    continue;
                }
                if end == s.len_tokens() && (!written || named || used(&name)) {
                    let ring = line.free(2, end);
                    out.constants.insert(name, Named { images: p, function: false, ring, line: text.to_string() });
                }
            }
            if out.constants.len() == before {
                break;
            }
        }
        // 置換の集合の名前 G = {σ ∈ S_4 ∣ …}・H = S_3
        loop {
            let before = out.sets.len();
            for s in &scans {
                let Some((name, false)) = head(s) else { continue };
                if let Some(n) = out.set_from(s, 2, sheet).filter(|_| !out.sets.contains_key(&name)) {
                    out.sets.insert(name, n);
                }
            }
            if out.sets.len() == before {
                break;
            }
        }
        out.things = things;
        out.idle = out.constants.is_empty() && !scans.iter().any(|s| cyclic(s) || (0..s.len_tokens()).any(|k| out.group(s, k, sheet).is_some() || s.tok(k) == Some(&Tok::Func(Func::Sign))));
        out
    }

    /// 対称群 `S_3`・`S_(n)`・`{frak_S}_3` の字句なら、n と、後ろの字句
    fn group(&self, s: &Scan, k: usize, sheet: &Sheet) -> Option<(Result<usize, String>, usize)> {
        let Tok::Var(v) = s.tok(k)? else { return None };
        let taken = |n: &str| self.heads.contains(n) || sheet.params.contains_key(n);
        for name in ["S", "frak_S"] {
            let Some(rest) = v.strip_prefix(name) else { continue };
            if self.heads.contains(&format!("{name}_")) || taken(v) && !rest.is_empty() {
                return None;
            }
            if let Ok(n) = rest.parse::<usize>() {
                return Some((sized(n as f64), k + 1));
            }
            if rest.is_empty() && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
                let end = s.close(k + 2)?;
                // 座標の文字の S_x は、切り口の族など
                if matches!(s.tok(k + 3), Some(Tok::Var(v)) if matches!(v.as_str(), "x" | "y" | "z" | "w" | "t" | "u" | "v")) {
                    return None;
                }
                return Some((size(s, k + 3, end, sheet), end + 1));
            }
        }
        None
    }

    /// `k` から行の終わりまでが置換の集合なら、n: `⦃σ∣(σ∈S_4)∧…⦄`・`S_3`・名前と、その ∪・∩・∖
    fn set_from(&self, s: &Scan, k: usize, sheet: &Sheet) -> Option<usize> {
        if s.tok(k) == Some(&Tok::Sym('⦃')) && s.close(k)? + 1 == s.len_tokens() && s.tok(k + 2) == Some(&Tok::Sym('∣')) {
            let x = letter(s.tok(k + 1))?;
            return s.uses(&x).filter(|j| *j > k + 2 && s.tok(j + 1) == Some(&Tok::Sym('∈'))).find_map(|j| self.member(s, j + 2, sheet)).and_then(|(n, _)| n.ok());
        }
        let mut at = k;
        let mut n = 0;
        loop {
            let (m, next) = self.member(s, at, sheet)?;
            n = n.max(m.ok()?);
            if next == s.len_tokens() {
                return Some(n);
            }
            if !matches!(s.tok(next), Some(Tok::Sym('∪' | '∩' | '∖'))) {
                return None;
            }
            at = next + 1;
        }
    }

    /// ∈ の右に書ける置換の集合（対称群か、名前）の n と、後ろの字句
    fn member(&self, s: &Scan, k: usize, sheet: &Sheet) -> Option<(Result<usize, String>, usize)> {
        if let Some(g) = self.group(s, k, sheet) {
            return Some(g);
        }
        let Tok::Var(v) = s.tok(k)? else { return None };
        self.sets.get(v).map(|n| (Ok(*n), k + 1))
    }
}

/// 番号の上限 n の文（数か、整数のスライダー）
fn size(s: &Scan, a: usize, b: usize, sheet: &Sheet) -> Result<usize, String> {
    let text = s.chars(s.start(a), s.start(b));
    let v = match (b - a, s.tok(a)) {
        (1, Some(Tok::Num(v))) => *v,
        (1, Some(Tok::Var(v))) if sheet.params.contains_key(v) => {
            sheet.params[v].re
        }
        _ => return Err(format!("対称群 S_{0} の {0} の値が決まっていません（スライダー {0} = 3 を足すか、S_3 のように数で書いてください）", text.trim())),
    };
    sized(v)
}

/// 数で書いた $S_{25}$ の 25（個数 $n!$ を小数で持てる所まで）
fn written_size(s: &Scan, k: usize) -> Option<usize> {
    let Some(Tok::Var(v)) = s.tok(k) else { return None };
    let v = v.strip_prefix("frak_").unwrap_or(v);
    v.strip_prefix('S')?.parse().ok().filter(|m| (1..=170).contains(m))
}

/// 対称群の大きさにできる数か
fn sized(v: f64) -> Result<usize, String> {
    if v.fract() != 0.0 || !(1.0..=MAX as f64).contains(&v) {
        return Err(format!("対称群 S_n の n は、1 から {MAX} までの整数にしてください（今は {v}）"));
    }
    Ok(v as usize)
}

/// 置換の値
enum Perm {
    /// 値が決まっている
    Known(Vec<usize>),
    /// 動く文字を含む: 番号の式
    Moving(String),
}

/// 置換を動く文字と、その範囲（字句）
struct Scope {
    name: String,
    n: usize,
    from: usize,
    to: usize,
}

struct Line<'a> {
    s: &'a Scan,
    names: &'a Names,
    sheet: &'a Sheet<'a>,
    scopes: Vec<Scope>,
    /// この行の置換を、どの S_n の番号で書くか（出てくる n の最大）
    n: usize,
    /// 使った定義の名前とスライダー
    used: RefCell<Vec<String>>,
    /// 名前の無い 2 行・巡回の書き方だけでも読むか（`sign` の中・置換を決める行）
    literal: bool,
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let names = sheet.permutations();
    if names.idle {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // 置換を組・集合の中の元に使う行は、置換のまま（views/set_of_sets/perms.rs）
    let group = |t: &str| Scan::new(t).is_some_and(|s| names.member(&s, 0, sheet).is_some_and(|m| m.1 == s.len_tokens()));
    if crate::views::set_of_sets::perms::inside(line, &group) {
        return Ok(None);
    }
    // 置換を決めた行は、文を変えない（使う行に番号を直に入れる）
    if let Some((name, c)) = head(&s).and_then(|(name, call)| names.constants.get(&name).filter(|c| c.function == call && c.line == line).map(|c| (name, c))) {
        if !c.function {
            CONSTANTS.with(|v| v.borrow_mut().push((line.into(), name, c.images.clone())));
        }
        return Ok(None);
    }
    // 置換は番号の値で持つので、ベクトル・行列と掛けると番号の倍になってしまう
    if let Some(name) = names.constants.keys().find(|n| tables::used_as_matrix(&s, n, &names.things, true)) {
        let name = crate::expand::screen_name(name);
        return Err(format!("{name} は置換（番号の並べ替え）なので、ベクトル・行列との積や、行列式・トレースは計算できません（行列として使うときは、置換とは別の名前にしてください）"));
    }
    let end = s.len_tokens();
    let ring = cyclic(&s);
    let mut l = Line { s: &s, names, sheet, scopes: Vec::new(), n: 0, used: RefCell::default(), literal: ring };
    let found = l.measure()?;
    if !found && !ring {
        return Ok(None);
    }
    if ring {
        l.n = (0..end).filter_map(|k| cycle(&s, k)).map(|c| c.0.len()).fold(l.n, usize::max);
    }
    // 置換の集合どうしの包含 H⊆S_3 は、元の全部を調べる文に
    if let Some(at) = s.find_outside(|t| matches!(t, Tok::Sym('⊆' | '⊇'))) {
        let whole = |k: usize, stop: usize| names.member(&s, k, sheet).is_some_and(|m| m.1 == stop);
        if whole(0, at) && whole(at + 1, end) {
            let (l, r) = (s.chars(0, s.start(at)), s.from(at + 1));
            let (small, large) = if s.tok(at) == Some(&Tok::Sym('⊆')) { (l, r) } else { (r, l) };
            let p = moving_letter(names, sheet);
            return read(&format!("@forall({{{p}}}∈{}) {{{p}}}∈{}", small.trim(), large.trim()), sheet, notes);
        }
    }
    let from = if matches!(head(&s), Some((n, false)) if !names.constants.contains_key(&n)) { 2 } else { 0 };
    let set = names.set_from(&s, from, sheet);
    // 置換だけの行 σ∘τ・σ^{-1}・(1 2)(2 3)
    if let Some((Perm::Known(p), last)) = l.product(0) {
        if last == end && p.len() <= MAX {
            let out = format!("{{permutation}}({},{})", p.len().max(l.n), group::rank(&extended(&p, l.n)).unwrap_or(1));
            super::depends(&out, l.used.take());
            return Ok(Some(out));
        }
    }
    // 決まった置換どうしの = ・≠（片側が単位元 e でも）
    if let Some((Perm::Known(a), at)) = l.product(0).or_else(|| l.unit(0)) {
        let sign = match s.tok(at) {
            Some(Tok::Rel(Rel::Eq)) => Some(1),
            Some(Tok::Sym('≠')) => Some(0),
            _ => None,
        };
        if let (Some(sign), Some((Perm::Known(b), last))) = (sign, l.product(at + 1).or_else(|| l.unit(at + 1))) {
            if last == end {
                let rank = |p: &[usize]| group::rank(&extended(p, l.n)).unwrap_or(1);
                let out = format!("{{permutation}}({},{},{},{sign})", l.n, rank(&a), rank(&b));
                super::depends(&out, l.used.take());
                return Ok(Some(out));
            }
        }
    }
    if !found {
        return Ok(None);
    }
    l.literal = false;
    let mut out = l.emit(0, end)?;
    if let Some(n) = set {
        if !out.contains('⦃') || out.contains("⦄∪") || out.contains("⦄∩") || out.contains("⦄∖") {
            // 対称群そのもの・置換の集合の ∪∩∖
            let own = s.chars(0, if from == 0 { 0 } else { s.start(from) });
            let p = moving_letter(names, sheet);
            let body = l.emit(from, end)?;
            out = format!("{own}⦃{{{p}}}∣{{{p}}}∈({})⦄", body.trim());
        }
        SETS.with(|v| v.borrow_mut().push((out.clone(), n)));
    }
    if out == line {
        return Ok(None);
    }
    if l.n > 0 && set.is_none() && l.scopes.iter().any(|s| s.to > s.from) {
        notes.push(format!("S_{0} は、1 から {0} までの番号の置換全体（{0}! = {1} 個）です", l.n, group::factorial(l.n)));
    }
    super::depends(&out, l.used.take());
    if !l.scopes.is_empty() {
        MOVING.with(|v| v.borrow_mut().extend(l.scopes.iter().map(|s| (s.name.clone(), s.n))));
    }
    Ok(Some(out))
}

/// これから読む行か、ほかの行で動く置換の文字なら、番号の値の書き方（反例・例の文に使う）
pub(crate) fn value_text(name: &str, rank: &crate::exact::num::Rat) -> Option<String> {
    let n = MOVING.with(|v| v.borrow().iter().rev().find(|x| x.0 == name).map(|x| x.1))?;
    let k = u64::try_from(&crate::exact::num::as_int(rank)?).ok()?;
    group::unrank(n, k).map(|p| group::cycles(&p))
}

/// 置換を動かす文字のある行を読んだか
pub(crate) fn moving(name: &str) -> bool {
    MOVING.with(|v| v.borrow().iter().any(|x| x.0 == name))
}

/// 置換を動かす文字（ほかの行の名前・スライダーと重ならないもの）
fn moving_letter(names: &Names, sheet: &Sheet) -> &'static str {
    LETTERS.into_iter().find(|l| !names.heads.contains(*l) && !sheet.params.contains_key(*l)).unwrap_or("sigma")
}

thread_local! {
    /// この行で、値の決まっていない番号のまま $n!$ と読んだ $\lvert S_n\rvert$ の文字
    static FREE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// [`FREE`]（誤りの文に、読みを添えるため）
pub(crate) fn free_letter() -> Option<String> {
    FREE.with(|f| f.borrow().clone())
}

/// 値の決まっていない文字 1 つの番号 `S_(n)` なら、その文字の文（`k` は S、`next` は後ろの字句）
fn free_size(s: &Scan, k: usize, next: usize, sheet: &Sheet) -> Option<String> {
    let one = s.tok(k + 1) == Some(&Tok::Sub) && next == k + 5;
    one.then(|| letter(s.tok(k + 3))).flatten().filter(|v| !sheet.params.contains_key(v))
}

fn extended(p: &[usize], n: usize) -> Vec<usize> {
    p.iter().copied().chain(p.len() + 1..=n.max(p.len())).collect()
}

impl Line<'_> {
    /// 動く文字の範囲と、n を決める。置換の書き方が 1 つも無ければ偽
    fn measure(&mut self) -> Result<bool, String> {
        let s = self.s;
        let end = s.len_tokens();
        let mut found = false;
        for k in 0..end {
            if let Some((n, next)) = self.names.group(s, k, self.sheet) {
                (k..next).filter_map(|j| letter(s.tok(j))).filter(|v| self.sheet.params.contains_key(v)).for_each(|v| self.note(&v));
                let role = self.role(k);
                if role == Role::Other {
                    continue;
                }
                if role == Role::Count && free_size(s, k, next, self.sheet).is_some() {
                    found = true;
                    continue;
                }
                // 番号を付けられない大きさでも、数で書いた n なら個数は言える
                if role == Role::Count && written_size(s, k).is_some() {
                    found = true;
                    continue;
                }
                let n = n?;
                found = true;
                // 個数は n! を直に書くので、大きくてもよい
                if role != Role::Count {
                    self.n = self.n.max(n);
                }
            }
            // (1 2 3)∈G・(σ∘τ)∉S_3 の右
            if matches!(s.tok(k), Some(Tok::Sym('∈' | '∉'))) {
                if let Some((Ok(n), _)) = self.names.member(s, k + 1, self.sheet) {
                    self.n = self.n.max(n);
                    found = true;
                }
            }
            if let Some(v) = letter(s.tok(k)) {
                if let Some(n) = self.names.sets.get(&v) {
                    self.n = self.n.max(*n);
                    found = true;
                }
                // σ^k の k がスライダーなら、整数だけ
                let power = s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 4) == Some(&Tok::RParen);
                if let (true, true, Some(e)) = (power, self.names.constants.contains_key(&v), letter(s.tok(k + 3))) {
                    if let Some(x) = self.sheet.params.get(&e).map(|x| x.re).filter(|x| x.fract() != 0.0) {
                        return Err(format!("置換のべき {0}^{1} の {1} は、整数にしてください（今は {x}）", crate::expand::screen_name(&v), crate::expand::screen_name(&e)));
                    }
                }
                if let Some(c) = self.names.constants.get(&v) {
                    self.n = self.n.max(c.images.len());
                    found = true;
                }
                if s.tok(k + 1) == Some(&Tok::Sym('∈')) {
                    if let Some((Ok(n), _)) = self.names.member(s, k + 2, self.sheet) {
                        found = true;
                        self.n = self.n.max(n);
                        if let Some((from, to, all)) = self.bound(k, &v) {
                            if all && n > TERMS {
                                return Err(format!("S_{n} の置換は {n}! = {} 個あるので、全部は調べられません（n は {TERMS} まで。行列式の値なら \\det(A) と書いてください）", group::factorial(n)));
                            }
                            self.scopes.push(Scope { name: v, n, from, to });
                        }
                    }
                }
            }
            if s.tok(k) == Some(&Tok::Func(Func::Sign)) {
                let at = if s.tok(k + 1) == Some(&Tok::LParen) && cycle(s, k + 1).is_none() { k + 2 } else { k + 1 };
                if let Some((p, _)) = two_rows(s, at).or_else(|| cycle(s, at)) {
                    self.n = self.n.max(p.len());
                    found = true;
                }
            }
        }
        // 定義・動く文字と混ざった 2 行・巡回の書き方の番号
        if found {
            for k in 0..end {
                let head = k.checked_sub(1).and_then(|j| s.tok(j));
                let composed = |t: Option<&Tok>| t == Some(&Tok::Compose);
                if let Some((p, e)) = two_rows(s, k).filter(|(_, e)| composed(head) || composed(s.tok(e + 1))).or_else(|| cycle(s, k)) {
                    if e < end && !matches!(head, Some(Tok::Op(_))) {
                        self.n = self.n.max(p.len());
                    }
                }
            }
        }
        Ok(found)
    }

    /// 対称群の字句 `k` の役
    fn role(&self, k: usize) -> Role {
        let s = self.s;
        let before = |d: usize| k.checked_sub(d).and_then(|j| s.tok(j));
        let Some((_, next)) = self.names.group(s, k, self.sheet) else { return Role::Other };
        if matches!(before(1), Some(Tok::Sym('∈' | '∉'))) {
            return Role::Range;
        }
        // H⊆S_3・S_3⊇H・S_3∖H: 相手が置換の集合
        let known = |j: Option<usize>| j.and_then(|j| self.names.member(s, j, self.sheet)).is_some();
        let relation = |t: Option<&Tok>| matches!(t, Some(Tok::Sym('⊆' | '⊂' | '⊊' | '⊇' | '⊃' | '⊋' | '∪' | '∩' | '∖')));
        if relation(before(1)) && known(k.checked_sub(2)) || relation(s.tok(next)) && known(Some(next + 1)) {
            return Role::Whole;
        }
        let counted = matches!(before(2), Some(Tok::Var(m)) if m == "count") || before(2) == Some(&Tok::Func(Func::Abs));
        if counted && before(1) == Some(&Tok::LParen) && s.tok(next) == Some(&Tok::RParen) {
            return Role::Count;
        }
        let from = if matches!(head(s), Some((_, false))) { 2 } else { 0 };
        // 行がその群だけなら、大きすぎるときの理由も言う
        let alone = k == from && next == s.len_tokens();
        if alone || self.names.set_from(s, from, self.sheet).is_some() { Role::Whole } else { Role::Other }
    }

    /// 字句 `k` の文字を動かしている束縛の範囲と、全部の置換を調べるもの（Σ・Π・∀・∃・{…}）か
    fn bound(&self, k: usize, v: &str) -> Option<(usize, usize, bool)> {
        let s = self.s;
        let around = s.around(k);
        for open in &around {
            let op = open.checked_sub(1).and_then(|o| s.tok(o));
            if let Some(Tok::Op(o)) = op {
                if matches!(o.as_str(), "sumset" | "prodset" | "forall" | "exists" | "unique") {
                    let outer = s.around(open - 1).first().and_then(|o| s.close(*o)).unwrap_or(s.len_tokens());
                    return Some((*open, outer, true));
                }
            }
            if s.tok(*open) == Some(&Tok::Sym('⦃')) && letter(s.tok(open + 1)).as_deref() == Some(v) && s.tok(open + 2) == Some(&Tok::Sym('∣')) {
                return Some((*open, s.close(*open)?, true));
            }
        }
        None
    }

    fn scope(&self, k: usize, v: &str) -> Option<&Scope> {
        self.scopes.iter().rev().find(|s| s.name == v && s.from < k && k < s.to)
    }

    fn note(&self, name: &str) {
        let mut u = self.used.borrow_mut();
        if !u.iter().any(|n| n == name) {
            u.push(name.into());
        }
    }

    /// 番号の式の文
    fn text(&self, p: &Perm) -> String {
        match p {
            Perm::Known(p) => group::rank(&extended(p, self.n)).unwrap_or(1).to_string(),
            Perm::Moving(t) => t.clone(),
        }
    }

    /// 置換 1 つ（と、そのべき）。後ろの字句も返す
    fn atom(&self, k: usize) -> Option<(Perm, usize)> {
        let s = self.s;
        let (mut p, mut next) = match s.tok(k)? {
            Tok::Var(v) => {
                if let Some(scope) = self.scope(k, v) {
                    let name = s.chars(s.start(k), s.end(k));
                    let t = if scope.n == self.n { name } else { group::text(What::Extend, self.n, &name, &scope.n.to_string()) };
                    (Perm::Moving(t), k + 1)
                } else if let Some(c) = self.names.constants.get(v) {
                    self.note(v);
                    (Perm::Known(c.images.clone()), k + 1)
                } else if v == "id" && !self.names.heads.contains("id") {
                    (Perm::Known(Vec::new()), k + 1)
                } else {
                    return None;
                }
            }
            Tok::LMat => {
                let (p, e) = two_rows(s, k)?;
                (Perm::Known(p), e + 1)
            }
            Tok::LParen => match cycle(s, k) {
                Some((p, e)) => (Perm::Known(p), e + 1),
                None => {
                    let e = s.close(k)?;
                    let (p, end) = self.product(k + 1)?;
                    if end != e {
                        return None;
                    }
                    (p, e + 1)
                }
            },
            _ => return None,
        };
        // σ^{-1}・σ^2・σ^k
        while s.tok(next) == Some(&Tok::Caret) && s.tok(next + 1) == Some(&Tok::LParen) {
            let e = s.close(next + 1)?;
            let power = s.chars(s.start(next + 2), s.start(e)).trim().to_string();
            let slider = self.sheet.params.get(&power).map(|v| v.re).filter(|v| v.fract() == 0.0 && v.abs() < 1e15);
            if slider.is_some() {
                self.note(&power);
            }
            p = match (power.replace('−', "-").parse::<i64>().or(slider.map(|v| v as i64).ok_or(())), p) {
                (Ok(k), Perm::Known(p)) => Perm::Known(group::power(&p, k)),
                (Ok(-1), p) => Perm::Moving(group::text(What::Inverse, self.n, &self.text(&p), "0")),
                (_, p) => Perm::Moving(group::text(What::Power, self.n, &self.text(&p), &self.emit(next + 2, e).ok()?)),
            };
            next = e + 1;
        }
        Some((p, next))
    }

    /// 置換の積 `σ∘τ`・`σ τ`・`(1 2)(2 3)`（右から順に使う）。名前も動く文字も無い 1 つだけの `(1 2)`・`⟦…⟧` は、`literal` のときだけ
    fn product(&self, k: usize) -> Option<(Perm, usize)> {
        let s = self.s;
        let (mut p, mut next) = self.atom(k)?;
        let mut plain = two_rows(s, k).is_some() || cycle(s, k).is_some();
        loop {
            let at = if s.tok(next) == Some(&Tok::Compose) || s.tok(next) == Some(&Tok::Star) { next + 1 } else { next };
            let Some((q, e)) = self.atom(at) else {
                // σ∘f の f は置換でない
                if at != next && s.tok(next) == Some(&Tok::Compose) {
                    return None;
                }
                break;
            };
            plain = plain && at == next && cycle(s, at).is_some();
            p = match (p, q) {
                (Perm::Known(a), Perm::Known(b)) => Perm::Known(group::compose(&a, &b)),
                (a, b) => Perm::Moving(group::text(What::Compose, self.n, &self.text(&a), &self.text(&b))),
            };
            next = e;
        }
        // 数の積 (1 2) と同じ形なので、ほかに置換の書き方のある行か、置換を聞く所だけ
        if plain && !self.literal && self.n == 0 {
            return None;
        }
        Some((p, next))
    }

    /// 等号の片側だけに書いた単位元 $e$（`e` を決めた行があれば、その値）
    fn unit(&self, k: usize) -> Option<(Perm, usize)> {
        let edge = |t: Option<&Tok>| matches!(t, None | Some(Tok::Rel(Rel::Eq) | Tok::Sym('≠' | '⦄' | '∧' | '∨' | '⇒' | '⇔') | Tok::RParen | Tok::Comma));
        let own = self.s.tok(k) == Some(&Tok::Const(Constant::E)) && !self.sheet.params.contains_key("e") && !self.sheet.lines.iter().any(|l| l.trim_start().starts_with('e') && l.trim_start()[1..].trim_start().starts_with('='));
        (own && edge(self.s.tok(k + 1))).then(|| (Perm::Known(Vec::new()), k + 1))
    }

    /// 字句 `a..b` の置換が、巡回の書き方（と、それで決めた名前）だけでできているか
    fn free(&self, a: usize, b: usize) -> bool {
        let mut k = a;
        let mut hit = false;
        while k < b {
            if let Some((_, e)) = cycle(self.s, k) {
                hit = true;
                k = e + 1;
                continue;
            }
            match self.s.tok(k) {
                Some(Tok::Var(v)) if v != "id" => match self.names.constants.get(v) {
                    Some(c) if c.ring && self.scope(k, v).is_none() => hit = true,
                    _ => return false,
                },
                Some(Tok::LMat) => return false,
                _ => {}
            }
            k += 1;
        }
        hit
    }

    /// 字句 `a..b` の文
    fn emit(&self, a: usize, b: usize) -> Result<String, String> {
        let s = self.s;
        let raw = |k: usize| s.chars(s.start(k), if k + 1 < s.len_tokens() { s.start(k + 1) } else { s.len() });
        let mut out = String::new();
        let mut k = a;
        while k < b {
            let before = k.checked_sub(1).and_then(|j| s.tok(j));
            let tok = s.tok(k);
            // sgn(σ)・sgn σ・ℓ(σ)
            let asks = match tok {
                Some(Tok::Func(Func::Sign)) => Some(What::Sign),
                Some(Tok::Var(v)) if (v == "ell" || v == "inv") && !self.names.heads.contains(v) => Some(What::Inversions),
                _ => None,
            };
            if let Some(what) = asks {
                let own = Line { s, names: self.names, sheet: self.sheet, scopes: Vec::new(), n: self.n, used: RefCell::default(), literal: true };
                let here = |k: usize| self.product(k).or_else(|| own.product(k));
                let inner = if s.tok(k + 1) == Some(&Tok::LParen) && cycle(s, k + 1).is_none() {
                    s.close(k + 1).and_then(|e| here(k + 2).filter(|x| x.1 == e).map(|x| (x.0, e + 1)))
                } else if what == What::Sign {
                    here(k + 1)
                } else {
                    None
                };
                if let Some((p, next)) = inner {
                    out += &group::text(what, self.n, &self.text(&p), "0");
                    out.push(' ');
                    k = next;
                    continue;
                }
            }
            // 個数 #S_n・|S_n|
            let counts = matches!(tok, Some(Tok::Var(v)) if v == "count") || tok == Some(&Tok::Func(Func::Abs));
            if counts && s.tok(k + 1) == Some(&Tok::LParen) {
                if let Some((n, next)) = self.names.group(s, k + 2, self.sheet) {
                    if s.tok(next) == Some(&Tok::RParen) {
                        // n が文字のままなら、個数は n!（どの n でも）
                        out += &match free_size(s, k + 2, next, self.sheet) {
                            Some(m) => {
                                FREE.with(|f| *f.borrow_mut() = Some(m.clone()));
                                format!("(({m})!)")
                            }
                            // 数で書いた n なら、番号を付けられない大きさでも個数は言える
                            None => match written_size(s, k + 2) {
                                Some(m) => format!("({})", group::order(m)),
                                None => format!("({})", group::factorial(n?)),
                            },
                        };
                        k = next + 1;
                        continue;
                    }
                }
            }
            // 番号の範囲の無い Π_i・Π_{i<j}
            if let Some((text, next)) = self.ranged(k, b)? {
                out += &text;
                k = next;
                continue;
            }
            if let Some((text, next)) = self.pairs(k)? {
                out += &text;
                k = next;
                continue;
            }
            // 対称群
            if let Some((n, next)) = self.names.group(s, k, self.sheet).filter(|_| self.role(k) == Role::Whole) {
                out += &format!("(ℤ∩[1,{}])", group::factorial(n?));
                k = next;
                continue;
            }
            // σ ∈ S_n
            if let Some((text, next)) = self.belongs(k)? {
                out += &text;
                k = next;
                continue;
            }
            // 単位元 e=σ^2・σ^2=e
            let equal = |t: Option<&Tok>| matches!(t, Some(Tok::Rel(Rel::Eq) | Tok::Sym('≠')));
            if equal(s.tok(k + 1)) && !matches!(before, Some(Tok::Caret | Tok::Var(_) | Tok::Num(_))) && self.unit(k).is_some() && self.product(k + 2).is_some() {
                out += "1 ";
                k += 1;
                continue;
            }
            // 置換と、その値 σ(i)。関数・命令の引数の括弧は、置換の括弧ではない
            let argument = tok == Some(&Tok::LParen) && matches!(before, Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Sub | Tok::Caret));
            if !argument && !matches!(tok, Some(Tok::LMat)) || tok == Some(&Tok::LMat) && self.starts(k) {
                if let Some((p, next)) = self.product(k) {
                    let bare = next == k + 1;
                    let function = matches!(tok, Some(Tok::Var(v)) if self.scope(k, v).is_none() && self.names.constants.get(v).is_some_and(|c| c.function));
                    if s.tok(next) == Some(&Tok::LParen) {
                        let e = s.close(next).ok_or("閉じ括弧が必要です")?;
                        if s.arguments(next, e).len() == 1 {
                            let arg = self.emit(next + 1, e)?;
                            if bare && function {
                                out += &format!("{}({arg})", s.chars(s.start(k), s.end(k)));
                            } else {
                                out += &group::text(if self.free(k, next) { What::Free } else { What::At }, self.n, &self.text(&p), arg.trim());
                            }
                            out.push(' ');
                            k = e + 1;
                            continue;
                        }
                    }
                    out += &self.text(&p);
                    out.push(' ');
                    k = next;
                    if equal(s.tok(k)) && self.unit(k + 1).is_some() {
                        out += &raw(k);
                        out += "1 ";
                        k += 2;
                    }
                    continue;
                }
            }
            out += &raw(k);
            k += 1;
        }
        Ok(out)
    }

    /// 2 行の書き方が、置換の計算の頭か（`⟦…⟧∘σ`・`⟦…⟧=σ`。ほかの行列は、そのまま）
    fn starts(&self, k: usize) -> bool {
        let Some((_, e)) = two_rows(self.s, k) else { return false };
        let equal = |t: Option<&Tok>| matches!(t, Some(Tok::Rel(Rel::Eq) | Tok::Sym('≠')));
        self.s.tok(e + 1) == Some(&Tok::Compose) || equal(self.s.tok(e + 1)) || equal(k.checked_sub(1).and_then(|j| self.s.tok(j)))
    }

    /// `σ∈S_n`・`σ∘τ∈S_3`・`σ∈G`
    fn belongs(&self, k: usize) -> Result<Option<(String, usize)>, String> {
        let s = self.s;
        let Some((p, at)) = self.product(k) else { return Ok(None) };
        let Some(Tok::Sym(sign @ ('∈' | '∉'))) = s.tok(at) else { return Ok(None) };
        let Some((n, next)) = self.names.member(s, at + 1, self.sheet) else { return Ok(None) };
        let n = n?;
        if let (Some(Tok::Var(v)), true) = (s.tok(k), at == k + 1) {
            // 動く文字の範囲
            if let Some(scope) = self.scope(k, v) {
                let name = s.chars(s.start(k), s.end(k));
                let summed = s.around(k).first().and_then(|o| o.checked_sub(1)).is_some_and(|o| matches!(s.tok(o), Some(Tok::Op(o)) if o == "sumset" || o == "prodset"));
                if self.names.group(s, at + 1, self.sheet).is_none() || n != scope.n {
                    return Ok((n == scope.n).then(|| (s.chars(s.start(k), s.end(next - 1)), next)));
                }
                let all = group::factorial(n);
                return Ok(Some((if summed && *sign == '∈' { format!("1<={name}<={all}") } else { format!("{name}{sign}(ℤ∩[1,{all}])") }, next)));
            }
        }
        // 決まった置換: 大きすぎなければ S_n の番号にする
        if let Perm::Known(p) = &p {
            let moved = (1..=p.len()).rev().find(|j| p[j - 1] != *j).unwrap_or(0);
            let rank = if moved <= n { group::rank(&extended(&p[..moved], n)).unwrap_or(0) } else { 0 };
            let set = if self.names.group(s, at + 1, self.sheet).is_some() { format!("(ℤ∩[1,{}])", group::factorial(n)) } else { s.chars(s.start(at + 1), s.end(next - 1)) };
            return Ok(Some((format!("{rank}{sign}{set}"), next)));
        }
        // 動く置換の式 σ∘τ∈S_3: 同じ大きさの群なら、番号の範囲
        if self.names.group(s, at + 1, self.sheet).is_some() && n == self.n {
            return Ok(Some((format!("{}{sign}(ℤ∩[1,{}])", self.text(&p), group::factorial(n)), next)));
        }
        Ok(None)
    }

    /// 番号の文字が、`a..b` の中で置換の引数 σ(i) に入っているか
    fn indexes(&self, v: &str, a: usize, b: usize) -> bool {
        let s = self.s;
        (a..b).any(|k| {
            letter(s.tok(k)).as_deref() == Some(v)
                && s.around(k).first().is_some_and(|&o| {
                    s.tok(o) == Some(&Tok::LParen)
                        && match o.checked_sub(1).and_then(|j| s.tok(j)) {
                            Some(Tok::Var(f)) => self.scope(o - 1, f).is_some() || self.names.constants.contains_key(f),
                            // (σ∘τ)(i)・σ^{-1}(i)
                            Some(Tok::RParen) => (0..o).any(|j| self.product(j).is_some_and(|x| x.1 == o)),
                            _ => false,
                        }
                })
        })
    }

    /// 範囲の書いていない `@prodset(i; ⊤)`・`@prodset(i; i<j)` に、番号の範囲 1, …, n を足す
    fn ranged(&self, k: usize, b: usize) -> Result<Option<(String, usize)>, String> {
        let s = self.s;
        let Some(Tok::Op(o)) = s.tok(k) else { return Ok(None) };
        if self.n == 0 || !matches!(o.as_str(), "sumset" | "prodset") || s.tok(k + 1) != Some(&Tok::LParen) || s.tok(k + 3) != Some(&Tok::Semi) {
            return Ok(None);
        }
        let Some(end) = s.close(k + 1) else { return Ok(None) };
        let Some(first) = letter(s.tok(k + 2)) else { return Ok(None) };
        let mut letters = vec![first];
        let whole = s.tok(k + 4) == Some(&Tok::Sym('⊤')) && end == k + 5;
        if !whole {
            for j in k + 4..end {
                match (letter(s.tok(j)), s.tok(j)) {
                    (Some(v), _) => {
                        if !letters.contains(&v) {
                            letters.push(v);
                        }
                    }
                    (None, Some(Tok::Rel(_) | Tok::Sym('≠') | Tok::Comma)) => {}
                    _ => return Ok(None),
                }
            }
            if letters.iter().any(|v| self.sheet.params.contains_key(v)) {
                return Ok(None);
            }
        }
        if !letters.iter().any(|v| self.indexes(v, end, b)) {
            return Ok(None);
        }
        let mut conditions: Vec<String> = letters.iter().map(|v| format!("1<={v}<={}", self.n)).collect();
        if !whole {
            conditions.push(s.chars(s.start(k + 4), s.start(end)).trim().to_string());
        }
        let names = if let [v] = letters.as_slice() { v.clone() } else { format!("({})", letters.join(",")) };
        Ok(Some((format!("@{o}({names}; {}) ", conditions.join(",")), end + 1)))
    }

    /// 番号の組の集合 `⦃(i,j)∣i<j, sigma(i)>sigma(j)⦄` に、番号の範囲を足す
    fn pairs(&self, k: usize) -> Result<Option<(String, usize)>, String> {
        let s = self.s;
        if self.n == 0 || s.tok(k) != Some(&Tok::Sym('⦃')) || s.tok(k + 1) != Some(&Tok::LParen) {
            return Ok(None);
        }
        let (Some(end), Some(close)) = (s.close(k), s.close(k + 1)) else { return Ok(None) };
        let letters: Vec<String> = (k + 2..close).step_by(2).filter_map(|j| letter(s.tok(j))).collect();
        if s.tok(close + 1) != Some(&Tok::Sym('∣')) || letters.len() * 2 != close - k - 1 || !letters.iter().all(|v| self.indexes(v, close, end)) {
            return Ok(None);
        }
        let numbers = format!("⦃{}⦄", (1..=self.n).map(|v| v.to_string()).collect::<Vec<_>>().join(","));
        let tuple = format!("({})", letters.join(","));
        let mut out = format!("⦃{tuple}∣({tuple}∈{})", vec![numbers; letters.len()].join("×"));
        let mut from = close + 2;
        let mut depth = 0i32;
        for j in from..=end {
            let t = s.tok(j);
            if j == end || depth == 0 && t == Some(&Tok::Comma) {
                out += &format!("∧({})", self.emit(from, j)?.trim());
                from = j + 1;
            }
            depth += i32::from(matches!(t, Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')))) - i32::from(matches!(t, Some(Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄'))));
        }
        Ok(Some((out + "⦄", end + 1)))
    }
}

/// 対称群の字句の役
#[derive(Debug, Clone, Copy, PartialEq)]
enum Role {
    /// ∈ の右
    Range,
    /// 個数 #S_n
    Count,
    /// 行の全体（と、名前を付ける行の右辺）
    Whole,
    Other,
}
