//! 番号 2 つの成分の書き方（文書 35 の DT1）: 成分で決めた行列・小行列・$\varepsilon_{ijk}$ を、今までの行列 `⟦…⟧` と成分 `A_(i,j)` に直す。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | `H_(ij)=1/(i+j-1),1<=i<=3,1<=j<=3` | `H=⟦1/(1+1-1),…⟧` |
//! | `V=@matrixof(i,1,n;j,1,n)(x_(i)^(j-1))`（$(x_i^{j-1})_{1\le i,j\le n}$） | `V=⟦…⟧` |
//! | `a_(i @permute(…))`・`a_12`・`A_(1j)` | `A_(i,@permute(…))`・`A_(1,2)`・`A_(1,j)` |
//! | `A_({hat_i} {hat_j})`（$A_{\hat i\hat j}$） | `@minor(A,i,j)`（i 行 j 列を除いた行列） |
//! | `M_(1j)`（M を決めた行が無く、行の中の行列が 1 つ） | `@det(@minor(A,1,j))` |
//! | `{varepsilon}_(ijk)`（同じ名前の行が無いとき） | `(sign(j-i)*sign(k-i)*sign(k-j))` |
//! | `@sumset(j; ⊤)`（中に $A_{1j}$） | `@sumset(j; 1<=j<=3)` |
//!
//! - 大きさは、書いた範囲 → 右辺で同じ番号を使う行列・点（$u_iv_j$）・偏微分（$\partial_i\partial_jf$ の引数の数）→ その行列を並べた行の範囲 → スライダー n の順に決める。決まらなければ、書き方を案内する
//! - 小文字の $a_{ij}$ を行列 A の成分と読むのは、a を決めた行もスライダーも無いときだけ
//! - 偏微分の添字 $u_{xy}$ と紛れないように、座標の文字は番号の文字にしない

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use super::{Read, Sheet};
use crate::expand::linalg::MAX_SIZE;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};
use crate::views::set_of_sets::split;

/// 成分の式から行列を作る命令（`@matrixof(i,1,n;j,1,n)(式)`。`latex.ts` が $(\dots)_{1\le i,j\le n}$ から作る）
pub(crate) const NAME: &str = "matrixof";

/// 番号の範囲（両端の文）
pub(crate) type Range = (String, String);

/// 2 つの番号で決めた式 `H_(ij)=式`
#[derive(Debug, Clone)]
struct Rule {
    letters: [String; 2],
    body: String,
    ranges: [Option<Range>; 2],
}

thread_local! {
    /// 番号 1 つの式の行 `x_(i)=i`（行列の成分に使うもの）と、名前
    static LISTS: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 式の一覧を読み直す前に、覚えた行を消す
pub(super) fn forget() {
    LISTS.with(|l| l.borrow_mut().clear());
}

/// 行が、行列の成分に使う番号 1 つの式 `x_(i)=i` なら、その名前
pub(crate) fn list_of(line: &str) -> Option<String> {
    LISTS.with(|l| l.borrow().iter().find(|x| x.0 == line.trim()).map(|x| x.1.clone()))
}

/// 式の一覧から分かる行列
#[derive(Debug, Clone, Default)]
pub(crate) struct Tables {
    heads: BTreeSet<String>,
    /// 関数の値を左辺に書いた行 `D(…)=…` の D（行の数だけ）
    functions: Vec<String>,
    /// 行列の名前と大きさ
    sizes: BTreeMap<String, (usize, usize)>,
    /// 組で決めた点 `u=(1,2,3)` の成分の数と、2 つ以上の引数を持つ関数の、引数の数
    points: BTreeMap<String, usize>,
    arities: BTreeMap<String, usize>,
    rules: BTreeMap<String, Rule>,
    /// 行列の大きさを決めるスライダー
    sliders: BTreeMap<String, Vec<String>>,
    /// 番号 1 つの式 `x_(i)=i`（x は座標の文字なので、ふつうの数列にならない）: 文字と右辺
    lists: BTreeMap<String, (String, String)>,
    /// 番号 1 つの式 `t_(i)=@sum(j,1,3) {sigma}_(i,j)n_(j)` のうち、番号の個数が右辺の行列・点から決まるもの: 文字・右辺・個数
    columns: BTreeMap<String, (String, String, usize)>,
    /// 2 回出る番号について足した右辺と、その番号（名前ごと）
    contracted: BTreeMap<String, (String, Vec<String>)>,
    /// 大きさを値から調べた行列（`S=QK^(T)`。小行列式 M_{ij} のもとの行列は、書いた行列からだけ選ぶ）
    computed: BTreeSet<String>,
    idle: bool,
}

pub(crate) fn letter(t: Option<&Tok>) -> Option<String> {
    match t? {
        Tok::Var(v) => Some(v.clone()),
        Tok::Const(Constant::I) => Some("i".into()),
        _ => None,
    }
}

/// 番号に使える文字か（座標の文字は、偏微分の添字と読む）
fn index_letter(v: &str) -> bool {
    !matches!(v, "x" | "y" | "z" | "w" | "t" | "u" | "v") && !v.starts_with("hat_")
}

/// 添字 1 つ: 文と、帽子（除く番号）か
#[derive(Debug, Clone, PartialEq)]
struct Index {
    text: String,
    hat: bool,
}

/// 添字の括弧の中 `a..b` を、番号の並びに分ける（`ij`・`1i`・`i @permute(…)`・`i,j`・`{hat_i} {hat_j}`）。番号が 1 つなら 1 つ
fn indices(s: &Scan, a: usize, b: usize) -> Option<Vec<Index>> {
    let one = |t: String| match t.strip_prefix("hat_") {
        Some(h) => Index { text: h.into(), hat: true },
        None => Index { text: t, hat: false },
    };
    let mut depth = 0i32;
    let mut commas = Vec::new();
    for k in a..b {
        match s.tok(k)? {
            Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => depth -= 1,
            Tok::Comma if depth == 0 => commas.push(k),
            _ => {}
        }
    }
    if !commas.is_empty() {
        let mut out = Vec::new();
        let mut from = a;
        for c in commas.into_iter().chain([b]) {
            out.push(match letter(s.tok(from)).filter(|v| c == from + 1 && v.starts_with("hat_")) {
                Some(v) => one(v),
                None => Index { text: s.chars(s.start(from), s.start(c)).trim().into(), hat: false },
            });
            from = c + 1;
        }
        return out.iter().all(|i| !i.text.is_empty()).then_some(out);
    }
    let mut out = Vec::new();
    let mut k = a;
    while k < b {
        let call = |open: usize| (s.tok(open) == Some(&Tok::LParen)).then(|| s.close(open)).flatten().filter(|e| *e < b);
        match s.tok(k)? {
            Tok::Num(v) if v.fract() == 0.0 && *v >= 0.0 => {
                s.chars(s.start(k), s.end(k)).trim().chars().for_each(|c| out.push(Index { text: c.into(), hat: false }));
                k += 1;
            }
            Tok::Op(o) if o == crate::permutation::NAME => {
                let e = call(k + 1)?;
                out.push(Index { text: s.chars(s.start(k), s.end(e)), hat: false });
                k = e + 1;
            }
            // 番号を入れた後の `(2)(1)`
            Tok::LParen => {
                let e = call(k).filter(|e| *e > k + 1)?;
                out.push(Index { text: s.chars(s.start(k + 1), s.start(e)).trim().into(), hat: false });
                k = e + 1;
            }
            t => {
                let v = letter(Some(t))?;
                // 番号の関数 s(i)
                match call(k + 1).filter(|_| !v.starts_with("hat_")) {
                    Some(e) => {
                        out.push(Index { text: s.chars(s.start(k), s.end(e)), hat: false });
                        k = e + 1;
                    }
                    None => {
                        out.push(one(if v.starts_with("hat_") { v } else { s.chars(s.start(k), s.end(k)) }));
                        k += 1;
                    }
                }
            }
        }
    }
    Some(out)
}

/// [`indices`] の文だけ（帽子の付いた番号があれば None）
pub(crate) fn plain_indices(s: &Scan, a: usize, b: usize) -> Option<Vec<String>> {
    indices(s, a, b)?.into_iter().map(|i| (!i.hat).then_some(i.text)).collect()
}

/// 字句 `k` の名前に、番号が 2 つ付いているか（`M_(1,2)`・`M_(i,sigma(i))`）
pub(crate) fn paired(s: &Scan, k: usize) -> bool {
    let list = || indices(s, k + 3, s.close(k + 2)?);
    s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) && list().is_some_and(|v| v.len() == 2)
}

/// `=` でなく ∼・∈ で決めた名前: 乱数 `{varepsilon}_(k)∼N(0,1)`・`X,Y∼N(0,1)`、選んだ元 `a_(k)∈[0,1]`
pub(super) fn declared(s: &Scan) -> Vec<String> {
    let Some(at) = s.find_outside(|t| matches!(t, Tok::Sym('∼' | '∈'))) else { return Vec::new() };
    let mut out = Vec::new();
    let mut k = 0;
    while k < at {
        match s.tok(k) {
            Some(Tok::Var(v)) => out.push(v.clone()),
            // 番号の文字は、決めた名前ではない
            Some(Tok::Sub) => k = s.close(k + 1).unwrap_or(at),
            Some(Tok::Comma) => {}
            _ => return Vec::new(),
        }
        k += 1;
    }
    out
}

/// 行の頭 `H_(ij)=`・`x_(i)=` の、名前・番号の文字・右辺の始まりの字句
fn indexed_head(s: &Scan) -> Option<(String, Vec<String>, usize)> {
    let Tok::Var(name) = s.tok(0)? else { return None };
    if s.tok(1) != Some(&Tok::Sub) {
        return None;
    }
    let end = s.close(2)?;
    if s.tok(end + 1) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let letters: Vec<String> = indices(s, 3, end)?.into_iter().map(|i| (!i.hat).then_some(i.text)).collect::<Option<_>>()?;
    let word = |v: &String| v.chars().count() == 1 && v.chars().all(char::is_alphabetic) && index_letter(v);
    (letters.iter().all(word) && letters.iter().enumerate().all(|(k, v)| !letters[..k].contains(v))).then(|| (name.clone(), letters, end + 2))
}

/// 条件 `1<=i<=n` の、文字と両端
pub(crate) fn condition(text: &str) -> Option<(String, Range)> {
    let s = Scan::new(text)?;
    let rels: Vec<usize> = (0..s.len_tokens()).filter(|&k| s.around(k).is_empty() && matches!(s.tok(k), Some(Tok::Rel(_)))).collect();
    let [a, b] = rels.as_slice() else { return None };
    if *b != a + 2 {
        return None;
    }
    let v = letter(s.tok(a + 1))?;
    let (lo, hi) = (s.chars(0, s.start(*a)).trim().to_string(), s.chars(s.end(*b), s.len()).trim().to_string());
    let lo = match s.tok(*a)? {
        Tok::Rel(Rel::Le) => lo,
        Tok::Rel(Rel::Lt) => format!("{lo}+1"),
        _ => return None,
    };
    let hi = match s.tok(*b)? {
        Tok::Rel(Rel::Le) => hi,
        Tok::Rel(Rel::Lt) => format!("{hi}-1"),
        _ => return None,
    };
    Some((v, (lo, hi)))
}

/// 条件 `1<=i<=n` が文字 `v` の範囲なら、両端の文
pub(crate) fn ends_of(text: &str, v: &str) -> Option<Range> {
    condition(text).filter(|c| c.0 == v).map(|c| c.1)
}

/// 終わりに付いた範囲 `式 (i,j=1,…,3)` の、式・文字・範囲
fn listed_range(text: &str) -> Option<(String, Vec<String>, Range)> {
    let s = Scan::new(text)?;
    let last = s.len_tokens().checked_sub(1)?;
    let open = (0..last).rev().find(|&k| s.tok(k) == Some(&Tok::LParen) && s.close(k) == Some(last) && s.around(k).is_empty())?;
    let eq = (open..last).find(|&k| s.tok(k) == Some(&Tok::Rel(Rel::Eq)))?;
    let names: Vec<String> = (open + 1..eq).step_by(2).map(|k| letter(s.tok(k))).collect::<Option<_>>()?;
    let dots = (eq..last).find(|&k| s.tok(k) == Some(&Tok::Ellipsis))?;
    let lo = s.chars(s.start(eq + 1), s.start(eq + 2)).trim().to_string();
    let hi = s.chars(s.start(dots + 2), s.start(last)).trim().to_string();
    (s.tok(eq + 2) == Some(&Tok::Comma) && s.tok(dots + 1) == Some(&Tok::Comma) && open > 0).then(|| (s.until(open).trim().to_string(), names, (lo, hi)))
}

fn rule(s: &Scan) -> Option<(String, Rule)> {
    let (name, letters, from) = indexed_head(s)?;
    let letters: [String; 2] = letters.try_into().ok()?;
    let right = s.from(from);
    // 番号のまま読む族（`index_rows.rs`）
    if right.starts_with(super::index_rows::NAME) {
        return None;
    }
    let parts = split(&right, |c| c == ',');
    let mut body = parts.first()?.to_string();
    let mut ranges = [None, None];
    let mut put = |v: &str, r: Range| letters.iter().position(|l| l == v).map(|k| ranges[k] = Some(r));
    for p in &parts[1..] {
        let (v, r) = condition(p)?;
        put(&v, r)?;
    }
    if let Some((e, names, r)) = listed_range(&right) {
        body = e;
        for v in names {
            put(&v, r.clone())?;
        }
    }
    if !numeric(&body) || vector(&body) || crate::views::families::set_text(&body) {
        return None;
    }
    Some((name, Rule { letters, body, ranges }))
}

/// 番号で決めた数の式か。集合の族 F_{a,b}={…}・区間・関係の合成 Q_{ij}=R∘S は、数の成分ではない
pub(super) fn numeric(body: &str) -> bool {
    let Some(b) = Scan::new(body) else { return false };
    let set = (0..b.len_tokens()).any(|k| b.around(k).is_empty() && matches!(b.tok(k), Some(Tok::Compose | Tok::Rel(_) | Tok::Sym('⦃' | '∪' | '∩' | '∖' | '△' | '∁' | '∂' | '∅' | 'ℝ' | 'ℤ' | 'ℕ' | 'ℚ' | 'ℂ' | '∈' | '∧' | '∨' | '⇒' | '⇔'))));
    // max_k min(R_{ik}, S_{kj}) は、関係の合成（`views/fuzzy`）が読む
    let chosen = (0..b.len_tokens()).any(|k| matches!(b.tok(k), Some(Tok::Op(o)) if o.starts_with("choice") || matches!(o.as_str(), "max" | "min" | "sup" | "inf")));
    !set && !chosen && !(b.tok(0) == Some(&Tok::LBracket) && b.close(0) == b.len_tokens().checked_sub(1))
}

/// 組 `(a,b)` だけの式か
fn vector(body: &str) -> bool {
    Scan::new(body).is_some_and(|b| b.tok(0) == Some(&Tok::LParen) && b.close(0) == b.len_tokens().checked_sub(1) && b.arguments(0, b.len_tokens() - 1).len() > 1)
}

/// 書いた行列 `⟦…⟧`（`at` は ⟦）の大きさ
fn literal(s: &Scan, at: usize) -> Option<(usize, usize)> {
    let end = s.close(at).filter(|_| s.tok(at) == Some(&Tok::LMat))?;
    let mut depth = 0i32;
    let (mut rows, mut commas) = (1, 0);
    for k in at + 1..end {
        match s.tok(k)? {
            Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => depth -= 1,
            Tok::Semi if depth == 0 => rows += 1,
            Tok::Comma if depth == 0 => commas += 1,
            _ => {}
        }
    }
    Some((rows, commas / rows + 1))
}

impl Tables {
    pub(super) fn read(sheet: &Sheet) -> Tables {
        let maybe = |l: &String| l.contains('⟦') || l.contains("J_(") || l.contains("@slope(") || l.contains("hat_") || l.contains("epsilon}_") || l.contains(NAME) || l.contains("; ⊤)") || l.split_once('=').is_some_and(|(h, _)| h.contains("_("));
        if !sheet.lines.iter().any(maybe) {
            return Tables { idle: true, ..Tables::default() };
        }
        let scans: Vec<Scan> = sheet.lines.iter().filter_map(|l| Scan::new(l)).collect();
        let mut out = Tables::default();
        for s in &scans {
            out.heads.extend(declared(s));
            let Some(name) = letter(s.tok(0)).filter(|n| crate::expand::callable(n) || crate::expand::definable(n)) else { continue };
            let end = match s.tok(1) {
                Some(Tok::Sub) => s.close(2).map(|e| e + 1),
                Some(Tok::LParen) => s.close(1).map(|e| e + 1),
                _ => Some(1),
            };
            if end.is_some_and(|e| s.tok(e) == Some(&Tok::Rel(Rel::Eq))) {
                if s.tok(1) == Some(&Tok::LParen) {
                    out.functions.push(name.clone());
                }
                out.heads.insert(name);
            }
        }
        let blocks = super::block_literals::sizes(&scans, sheet.params);
        out.arities = sheet.functions().iter().filter(|(_, f)| f.0.len() > 1).map(|(n, f)| (n.clone(), f.0.len())).collect_tree();
        for s in &scans {
            if let (Some(Tok::Var(name)), Some(Tok::Rel(Rel::Eq)), Some(Tok::LParen)) = (s.tok(0), s.tok(1), s.tok(2)) {
                let whole = s.close(2).filter(|e| Some(*e) == s.len_tokens().checked_sub(1));
                if let Some(n) = whole.map(|e| s.arguments(2, e).len()).filter(|n| *n > 1) {
                    out.points.entry(name.clone()).or_insert(n);
                }
            }
            if let Some((name, r)) = rule(s).filter(|(n, _)| !sheet.params.contains_key(n)) {
                out.rules.entry(name).or_insert(r);
                continue;
            }
            if let Some((name, letters, from)) = indexed_head(s) {
                if let ([v], true) = (letters.as_slice(), matches!(name.as_str(), "x" | "y" | "z" | "w" | "t" | "u" | "v") && !s.from(from).starts_with(super::index_rows::NAME)) {
                    out.lists.entry(name).or_insert((v.clone(), s.from(from)));
                }
                continue;
            }
            if let (Some(Tok::Var(name)), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1)) {
                if let Some(size) = blocks.get(name) {
                    // ブロック行列の大きさは、並べた全体の大きさ（決まらなければ、番号の範囲も決めない）
                    if let Some(size) = size.filter(|(r, c)| *r > 1 && *c > 1) {
                        out.sizes.entry(name.clone()).or_insert(size);
                    }
                } else if let Some(size) = literal(s, 2).filter(|(r, c)| *r > 1 && *c > 1 && s.close(2) == s.len_tokens().checked_sub(1)) {
                    out.sizes.entry(name.clone()).or_insert(size);
                } else if let Some((i, j, _, _)) = frame(s, 2) {
                    out.sliders.insert(name.clone(), moving(&[&i.1, &j.1], sheet));
                    if let (Ok((_, r)), Ok((_, c))) = (count(&i.1, sheet), count(&j.1, sheet)) {
                        out.sizes.entry(name.clone()).or_insert((r, c));
                    }
                }
            }
        }
        // 番号 2 つの式の大きさ。ほかの行列から決まるものもあるので、増えなくなるまで
        let mut asked = BTreeSet::new();
        loop {
            let before = out.sizes.len() + out.points.len();
            out.measure(sheet, &scans, &mut asked);
            out.contract(sheet, &scans);
            out.stack(sheet, &scans);
            for (name, r) in out.rules.clone() {
                if out.sizes.contains_key(&name) {
                    continue;
                }
                let sides = [0, 1].map(|k| out.side(&name, &r, k, sheet, &scans).and_then(|r| count(&r, sheet)));
                if let [Ok((_, rows)), Ok((_, cols))] = sides {
                    let ranges: Vec<Range> = [0, 1].iter().filter_map(|k| out.side(&name, &r, *k, sheet, &scans).ok()).collect();
                    out.sliders.insert(name.clone(), moving(&ranges.iter().collect::<Vec<_>>(), sheet));
                    out.sizes.insert(name, (rows, cols));
                }
            }
            if out.sizes.len() + out.points.len() == before {
                break;
            }
        }
        let named = !out.sizes.is_empty() || !out.rules.is_empty() || !out.columns.is_empty();
        out.idle = !named && !sheet.lines.iter().any(|l| l.contains("epsilon}_") || l.contains("@slope(") || l.contains(NAME) || l.contains("hat_") || l.contains("; ⊤)"));
        out
    }

    /// 成分の番号を付けて使っているのに大きさの分からない名前（`S=QK^(T)` の $S_{ij}$・`(R,U)=polar(F)` の $R_{12}$）の大きさを、値から
    fn measure(&mut self, sheet: &Sheet, scans: &[Scan], asked: &mut BTreeSet<String>) {
        let mut wanted: BTreeSet<String> = BTreeSet::new();
        for s in scans {
            for k in 0..s.len_tokens() {
                let Some(name) = letter(s.tok(k)) else { continue };
                if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
                    wanted.insert(name);
                } else if let Some((h, _)) = numbered(&name) {
                    wanted.insert(h.to_string());
                }
            }
        }
        let known = |t: &Tables, n: &String| t.sizes.contains_key(n) || t.points.contains_key(n) || t.rules.contains_key(n) || t.lists.contains_key(n) || t.columns.contains_key(n);
        // 名前そのものを決めた行（`S=…`・`(R,U)=…`）があるものだけ
        wanted.retain(|n| !known(self, n) && !sheet.params.contains_key(n) && !asked.contains(n) && scans.iter().any(|s| defines(s, n)));
        if wanted.is_empty() {
            return;
        }
        // 大きさの分かった番号の式は、その大きさの仮の行列に替えて読む
        let lines: Vec<String> = sheet
            .lines
            .iter()
            .map(|l| match Scan::new(l).and_then(|s| indexed_head(&s)).map(|h| h.0) {
                Some(n) if self.sizes.contains_key(&n) => {
                    let (r, c) = self.sizes[&n];
                    let row = |i: usize| (0..c).map(|j| format!("1/{}", i + j + 1)).collect::<Vec<_>>().join(",");
                    format!("{}=⟦{}⟧", crate::views::written(&n), (0..r).map(row).collect::<Vec<_>>().join(";"))
                }
                Some(n) if self.columns.contains_key(&n) => format!("{}=({})", crate::views::written(&n), vec!["1"; self.columns[&n].2].join(",")),
                _ => l.clone(),
            })
            .collect();
        for (name, (r, c)) in crate::views::tensor_uses::shapes::of_names(&lines, &wanted, sheet.params) {
            if c > 1 {
                self.sizes.insert(name.clone(), (r, c));
                self.computed.insert(name.clone());
            } else {
                self.points.insert(name.clone(), r);
            }
            asked.insert(name);
        }
    }

    /// 2 回出る番号について足す書き方 t_i=σ_{ij}n_j の右辺を、和を書いた式に
    fn contract(&mut self, sheet: &Sheet, scans: &[Scan]) {
        for s in scans {
            let Some((name, _, _)) = indexed_head(s).filter(|h| !self.contracted.contains_key(&h.0)) else { continue };
            let Some((text, letters)) = summed(s, self, sheet) else { continue };
            if let Some(r) = self.rules.get_mut(&name) {
                r.body = text.clone();
            }
            self.contracted.insert(name, (text, letters));
        }
    }

    /// 番号 1 つの式で、番号の個数が右辺から決まるもの $t_i=\sum_j\sigma_{ij}n_j$（自分自身を使う漸化式・2 行以上で決めたものは、数列のまま）
    fn stack(&mut self, sheet: &Sheet, scans: &[Scan]) {
        for s in scans {
            let Some((name, letters, from)) = indexed_head(s) else { continue };
            let ([v], false) = (letters.as_slice(), self.columns.contains_key(&name)) else { continue };
            // 同じ行が定義の一覧とこれから読む行の両方にあれば、1 つに数える
            let rows: BTreeSet<&str> = sheet.lines.iter().map(|l| l.trim()).filter(|l| Scan::new(l).is_some_and(|o| letter(o.tok(0)).as_deref() == Some(&name) && matches!(o.tok(1), Some(Tok::Sub | Tok::Rel(Rel::Eq) | Tok::LParen)))).collect();
            if rows.len() != 1 || sheet.params.contains_key(v) || sheet.params.contains_key(&name) || self.points.contains_key(&name) {
                continue;
            }
            let right = self.contracted.get(&name).map_or_else(|| s.from(from), |c| c.0.clone());
            let Some(b) = Scan::new(&right) else { continue };
            // 範囲を書いた行・自分を使う行・座標の文字の番号（偏微分）
            if b.outside(|t| *t == Tok::Comma) || b.uses(&name).next().is_some() || !index_letter(v) || !numeric(&right) || vector(&right) || right.starts_with(super::index_rows::NAME) {
                continue;
            }
            let Some(n) = self.extent(v, &b, 0, b.len_tokens()).filter(|n| *n > 1) else { continue };
            self.columns.insert(name.clone(), (v.clone(), right, n));
            self.points.insert(name, n);
        }
    }

    /// 行 `line` の番号 2 つの式が、1 から始まる大きさ 6 までの行列と決まるか
    pub(super) fn sized(&self, line: &str, name: &str) -> bool {
        let Some((_, r)) = Scan::new(line).and_then(|s| rule(&s)) else { return false };
        let from_one = |r: &Option<Range>| r.as_ref().is_none_or(|r| r.0 == "1");
        self.rules.contains_key(name) && r.ranges.iter().all(from_one) && self.sizes.get(name).is_some_and(|(r, c)| (1..=MAX_SIZE).contains(r) && (1..=MAX_SIZE).contains(c))
    }

    /// 名前の番号 2 つの式が、どれも 1 から始まる大きさ 6 までの行列と決まるか（[`Tables::sized`] の、行の分からないとき）
    pub(super) fn small(&self, name: &str) -> bool {
        let from_one = |r: &Option<Range>| r.as_ref().is_none_or(|r| r.0 == "1");
        self.rules.get(name).is_some_and(|r| r.ranges.iter().all(from_one)) && self.sizes.get(name).is_some_and(|(r, c)| (1..=MAX_SIZE).contains(r) && (1..=MAX_SIZE).contains(c))
    }

    /// 番号 2 つの式 `name` の、`k` 番目の番号の範囲
    fn side(&self, name: &str, r: &Rule, k: usize, sheet: &Sheet, scans: &[Scan]) -> Result<Range, String> {
        if let Some(range) = &r.ranges[k] {
            return Ok(range.clone());
        }
        let one = |n: usize| ("1".to_string(), n.to_string());
        if let Some(n) = Scan::new(&r.body).and_then(|s| self.extent(&r.letters[k], &s, 0, s.len_tokens())) {
            return Ok(one(n));
        }
        // その成分を並べた行 A=(a_{ij})_{1≤i,j≤3}
        for s in scans {
            let Some((i, j, from, to)) = (0..s.len_tokens()).find_map(|at| frame(s, at)) else { continue };
            let uses = s.uses(name).filter(|u| from <= *u && *u < to).find_map(|u| indices(s, u + 3, s.close(u + 2)?));
            let Some(v) = uses.filter(|v| v.len() == 2).map(|v| v[k].text.clone()) else { continue };
            if let Some(range) = [i, j].into_iter().find(|x| x.0 == v) {
                return Ok(range.1);
            }
        }
        if sheet.params.contains_key("n") && !sheet.lines.iter().any(|l| l.trim_start().starts_with("n(")) {
            return Ok(("1".into(), "n".into()));
        }
        Err(format!("{0} の大きさが決まっていません。{0}_{{{1}{2}}} = …（1 ≤ {1}, {2} ≤ 3）のように、番号の範囲を書いてください", crate::expand::pretty_name(name), r.letters[0], r.letters[1]))
    }

    /// 行列・点の成分の番号か、偏微分の番号に使っている文字 `v` の、番号の個数
    fn extent(&self, v: &str, s: &Scan, a: usize, b: usize) -> Option<usize> {
        self.entry_extent(v, s, a, b).or_else(|| crate::views::tensor_uses::strain::slope_extent(v, s, a, b)).or_else(|| {
            // \partial_i\partial_jf: 番号は、すぐ後ろの関数の引数の番号
            let k = (a..b).find(|&k| matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") && letter(s.tok(k + 2)).as_deref() == Some(v) && s.close(k + 1) == Some(k + 3))?;
            let mut f = k;
            while matches!(s.tok(f), Some(Tok::Op(o)) if o == "diff") {
                f = s.close(f + 1)? + 1;
            }
            // 座標の文字を番号にした \partial_xf は、その文字での微分
            self.arities.get(&letter(s.tok(f))?).copied().filter(|_| index_letter(v))
        })
    }

    fn entry_extent(&self, v: &str, s: &Scan, a: usize, b: usize) -> Option<usize> {
        (a..b).filter(|&k| s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)).find_map(|k| {
            let name = letter(s.tok(k))?;
            let list = indices(s, k + 3, s.close(k + 2)?)?;
            let at = list.iter().position(|i| i.text == v)?;
            if list.len() >= 2 && self.is_sign(&name) {
                return Some(list.len());
            }
            if let ([_], Some(n)) = (list.as_slice(), self.points.get(&name)) {
                return Some(*n);
            }
            let (r, c) = self.matrix(&name, list.len() == 2).and_then(|m| self.sizes.get(&m)).copied().or_else(|| (name == "M" && !self.heads.contains("M")).then(|| self.only(s)).flatten().map(|m| self.sizes[&m]))?;
            (list.len() == 2).then_some(if at == 0 { r } else { c })
        })
    }

    /// 行列か、組で決めた点があるか
    pub(super) fn known(&self) -> bool {
        !self.sizes.is_empty() || !self.points.is_empty()
    }

    /// 行列の大きさ
    pub(super) fn size_of(&self, name: &str) -> Option<(usize, usize)> {
        self.sizes.get(name).copied()
    }

    /// 番号 `indices` 個で使った表の、番号ごとの個数
    pub(super) fn shape(&self, name: &str, indices: usize) -> Option<Vec<usize>> {
        match indices {
            1 => self.points.get(name).map(|n| vec![*n]),
            2 => self.matrix(name, true).and_then(|m| self.size_of(&m)).map(|(r, c)| vec![r, c]),
            _ => None,
        }
    }

    /// 成分の名前の行列: 行列の名前そのものか、大文字の行列の小文字
    fn matrix(&self, name: &str, pair: bool) -> Option<String> {
        if self.sizes.contains_key(name) {
            return Some(name.into());
        }
        let mut cs = name.chars();
        let (c, None) = (cs.next()?, cs.next()) else { return None };
        let upper = c.to_uppercase().to_string();
        (pair && c.is_lowercase() && !self.heads.contains(name) && self.sizes.contains_key(&upper)).then_some(upper)
    }

    /// 行の中に出てくる行列が 1 つだけなら、その名前（小行列式 $M_{ij}$ のもとの行列）
    fn only(&self, s: &Scan) -> Option<String> {
        let own = matches!(s.tok(1), Some(Tok::Sub | Tok::Rel(Rel::Eq))).then(|| letter(s.tok(0))).flatten().unwrap_or_default();
        let at_head = |k: usize| k == 0 && !own.is_empty() && self.sizes.contains_key(&own);
        let mut found: BTreeSet<String> = BTreeSet::new();
        for k in (0..s.len_tokens()).filter(|k| !at_head(*k)) {
            if let Some(Tok::Var(v)) = s.tok(k) {
                let pair = s.tok(k + 1) == Some(&Tok::Sub);
                let own = pair || self.sizes.contains_key(v);
                found.extend(self.matrix(v, pair).filter(|m| own && !self.computed.contains(m)));
                found.extend(numbered(v).and_then(|(h, _)| self.matrix(h, true)));
            }
        }
        // 行に 1 つも無ければ、一覧の中の 1 つだけの行列
        match found.len() {
            1 => found.into_iter().next(),
            0 => {
                let mut rest = self.sizes.keys().filter(|n| **n != own && !self.computed.contains(*n));
                rest.next().filter(|_| rest.next().is_none()).cloned()
            }
            _ => None,
        }
    }

    /// 決めた行の無い $\varepsilon$
    fn is_sign(&self, name: &str) -> bool {
        matches!(name, "varepsilon" | "epsilon") && !self.heads.contains(name)
    }
}

/// 字句の名前 `a12`（$a_{12}$）の、文字と番号
fn numbered(v: &str) -> Option<(&str, &str)> {
    let at = v.find(|c: char| c.is_ascii_digit())?;
    let (h, d) = v.split_at(at);
    (d.len() >= 2 && d.bytes().all(|b| (b'1'..=b'9').contains(&b)) && !h.is_empty()).then_some((h, d))
}

/// `@matrixof(i,1,n;j,1,n)(式)`（`at` は命令）の、番号ごとの文字と範囲・式の字句の範囲
#[allow(clippy::type_complexity)]
pub(crate) fn frame(s: &Scan, at: usize) -> Option<((String, Range), (String, Range), usize, usize)> {
    if !matches!(s.tok(at), Some(Tok::Op(o)) if o == NAME) {
        return None;
    }
    let end = s.close(at + 1)?;
    let inner = s.chars(s.start(at + 2), s.start(end));
    let sides: Vec<(String, Range)> = split(&inner, |c| c == ';')
        .into_iter()
        .map(|p| match split(p, |c| c == ',').as_slice() {
            [v, lo, hi] => Some((v.to_string(), (lo.to_string(), hi.to_string()))),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let [i, j] = <[(String, Range); 2]>::try_from(sides).ok()?;
    let close = s.close(end + 1).filter(|_| s.tok(end + 1) == Some(&Tok::LParen))?;
    Some((i, j, end + 2, close))
}

/// 範囲の端に使うスライダー
fn moving(ranges: &[&Range], sheet: &Sheet) -> Vec<String> {
    ranges.iter().flat_map(|r| [&r.0, &r.1]).filter_map(|t| Scan::new(t)).flat_map(|s| s.names()).filter(|n| sheet.params.contains_key(n)).collect()
}

/// 範囲の下端の値と、番号の個数
fn count(r: &Range, sheet: &Sheet) -> Result<(i64, usize), String> {
    let (lo, hi) = (whole(&r.0, sheet)?, whole(&r.1, sheet)?);
    let n = usize::try_from(hi - lo + 1).unwrap_or(0);
    // 文字の残る成分の 7×7 からは、行列を計算する所（`Mat::checked`）が言う
    if n == 0 {
        return Err("成分で決める行列の番号が、1 つもありません".into());
    }
    crate::expand::linalg::check_numbers(n, 1)?;
    Ok((lo, n))
}

/// 番号の端の値: 数・スライダー・その ± 数
fn whole(text: &str, sheet: &Sheet) -> Result<i64, String> {
    let bad = || format!("行列の番号の端 {} の値が決まっていません（スライダー {} を足すか、数で書いてください）", text.trim(), text.trim());
    let s = Scan::new(text).ok_or_else(bad)?;
    let mut total = 0.0;
    let mut sign = 1.0;
    for k in 0..s.len_tokens() {
        match s.tok(k) {
            Some(Tok::Num(v)) => total += sign * v,
            Some(Tok::Var(v)) => {
                // 端が n−1 でも、足すのは n の行
                let open = || format!("行列の番号の端 {} に使う {1} の値が決まっていません（{1} = 3 のような行を足すか、数で書いてください）", text.trim(), crate::expand::screen_name(v));
                total += sign * sheet.params.get(v).ok_or_else(open)?.re;
                crate::expand::note_params(std::slice::from_ref(v));
            }
            Some(Tok::Plus) => {
                sign = 1.0;
                continue;
            }
            Some(Tok::Minus) => {
                sign = -1.0;
                continue;
            }
            _ => return Err(bad()),
        }
        if k + 1 < s.len_tokens() && !matches!(s.tok(k + 1), Some(Tok::Plus | Tok::Minus)) {
            return Err(bad());
        }
    }
    if total.fract() != 0.0 || total.abs() > 1e6 {
        return Err(format!("行列の番号の端 {} は、整数にしてください（今は {total}）", text.trim()));
    }
    Ok(total as i64)
}

/// 番号の文字に値を入れた文。中の Σ が同じ文字を使い直していれば、その中はそのまま
/// （場合分け `@cases(i,i=j;0)`・クロネッカーのデルタ `@cdiff(i,j+1)`・部分の番号の i は、使い直しではない）
pub(crate) fn placed(text: &str, put: &[(&str, String)]) -> Option<String> {
    let s = Scan::new(text)?;
    let mut shadow: Vec<(String, usize, usize)> = Vec::new();
    for k in 0..s.len_tokens() {
        if let (Some(Tok::Op(_)), Some(Tok::LParen), Some(v)) = (s.tok(k), s.tok(k + 1), letter(s.tok(k + 2))) {
            if matches!(s.tok(k + 3), Some(Tok::Comma | Tok::Semi)) && !matches!(s.tok(k), Some(Tok::Op(o)) if o == crate::permutation::NAME || matches!(o.as_str(), "minor" | "cases" | "cdiff" | "submat")) {
                let outer = s.around(k).first().and_then(|o| s.close(*o)).unwrap_or(s.len_tokens());
                shadow.push((v, k + 2, outer));
            }
        }
    }
    let mut out = String::new();
    let mut from = 0;
    for k in 0..s.len_tokens() {
        let Some(v) = letter(s.tok(k)) else { continue };
        let hat = v.strip_prefix("hat_");
        let Some((_, new)) = put.iter().find(|p| p.0 == hat.unwrap_or(&v)) else { continue };
        if hat.is_some() {
            out += &s.chars(from, s.start(k));
            out += &format!("{{hat_{new}}}");
            from = s.end(k);
            continue;
        }
        if shadow.iter().any(|(n, a, b)| *n == v && (a..b).contains(&&k)) {
            continue;
        }
        out += &s.chars(from, s.start(k));
        // 括弧の中の 1 つだけの番号は、そのまま（x_(1)）
        let alone = |t: Option<&Tok>| matches!(t, Some(Tok::LParen | Tok::RParen | Tok::Comma | Tok::Semi));
        let plain = new.bytes().all(|b| b.is_ascii_digit()) && alone(k.checked_sub(1).and_then(|j| s.tok(j))) && alone(s.tok(k + 1));
        out += &if plain { new.clone() } else { format!("({new})") };
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 整数だけで書いた成分 `min (2,3)`・`(2)^((3)-1)` の値。式のままの成分が並ぶと、行列式の展開が何十倍にも大きくなる
pub(super) fn integer(text: &str) -> Option<i64> {
    use crate::functions::Func::*;
    let s = Scan::new(text)?;
    let plain = |t: &Tok| match t {
        Tok::Num(v) => v.fract() == 0.0,
        Tok::Func(f) => matches!(f, Min | Max | Abs | Sign | Gcd | Lcm | Mod | Floor | Ceil),
        Tok::Op(o) => matches!(o.as_str(), "cases" | "cdiff") || o == crate::permutation::NAME,
        Tok::Plus | Tok::Minus | Tok::Star | Tok::Caret | Tok::LParen | Tok::RParen | Tok::Comma | Tok::Semi | Tok::Rel(_) => true,
        _ => false,
    };
    if s.len_tokens() < 2 || !(0..s.len_tokens()).all(|k| s.tok(k).is_some_and(plain)) {
        return None;
    }
    crate::expand::isolated(|| {
        let none = crate::eval::Params::new();
        let e = crate::expand::expand(&crate::parser::parse(text).ok()?, &none).ok()?;
        let program = crate::eval::Program::compile_with(&e, &[], &none).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        program.eval_batch(&[], &mut out);
        (out[0].im == 0.0 && out[0].re.fract() == 0.0 && out[0].re.abs() < 1e12).then_some(out[0].re as i64)
    })
}

struct Line<'a> {
    t: &'a Tables,
    sheet: &'a Sheet<'a>,
    /// 行が決める関数 `D(M)=…` の引数の文字（行列を渡すかもしれない）
    formal: Vec<String>,
    /// 行の中の行列が 1 つだけなら、その名前
    only: Option<String>,
    /// 行が決める行列 `A=…` の名前
    own: Option<String>,
    used: Vec<String>,
    notes: Vec<String>,
}

/// 成分・番号 1 つで決めた行を、行列・ベクトルの行に直した式の一覧（大きさや固有値を、段より前に調べる所が使う）
pub(crate) fn settled(lines: &[String], params: &crate::eval::Params) -> Vec<String> {
    let head = |l: &String| l.split_once('=').is_some_and(|(h, _)| h.contains("_("));
    if !lines.iter().any(head) {
        return lines.to_vec();
    }
    let sheet = Sheet::new(params, lines, &[]);
    lines.iter().map(|l| if head(l) { read(l, &sheet, &mut Vec::new()).ok().flatten().unwrap_or_else(|| l.clone()) } else { l.clone() }).collect()
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = sheet.entries();
    if !line.contains('_') && !line.contains(NAME) && !line.contains("@slope(") && t.sliders.values().all(Vec::is_empty) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    if let Some((name, _, _)) = indexed_head(&s).filter(|(n, v, _)| v.len() == 1 && t.lists.contains_key(n)) {
        let used = |l: &String| *l != line && (l.contains(NAME) || Scan::new(l).is_some_and(|s| rule(&s).is_some())) && l.contains(&format!("{name}_("));
        if sheet.lines.iter().any(used) {
            LISTS.with(|l| l.borrow_mut().push((line.into(), name)));
            return Ok(None);
        }
    }
    if t.idle && formal(&s, t).is_empty() {
        return Ok(None);
    }
    // 2 回出る番号について足す書き方 t_i=σ_{ij}n_j（右辺は [`Tables::contract`] が直してある）
    if let Some((_, letters)) = indexed_head(&s).and_then(|h| t.contracted.get(&h.0)) {
        notes.push(format!("2 回出る番号 {} について足しました", letters.join("・")));
    }
    let own = if s.tok(1) == Some(&Tok::Rel(Rel::Eq)) { letter(s.tok(0)) } else { None };
    let mut l = Line { t, sheet, formal: formal(&s, t), only: t.only(&s), own, used: Vec::new(), notes: Vec::new() };
    let out = if let Some((name, _)) = rule(&s).filter(|(n, _)| t.rules.contains_key(n)) {
        // 番号 2 つで決めた行は、行列の定義の行に
        let r = t.rules[&name].clone();
        let scans: Vec<Scan> = sheet.lines.iter().filter_map(|l| Scan::new(l)).collect();
        let ranges = [0, 1].map(|k| t.side(&name, &r, k, sheet, &scans));
        let [i, j] = ranges;
        let (i, j) = (i?, j?);
        format!("{}={}", crate::views::written(&name), l.matrix(&r.letters[0], &i, &r.letters[1], &j, &r.body, 0)?)
    } else if let Some((name, (v, body, n))) = indexed_head(&s).and_then(|(name, _, _)| t.columns.get(&name).cloned().map(|c| (name, c))) {
        // 番号 1 つで決めたベクトル t_i=Σ_jσ_{ij}n_j は、成分を並べた組に。座標と同じ文字の名前は、範囲を書いた族に
        let body = l.emit(&body, 0)?;
        if crate::expand::definable(&name) || matches!(name.as_str(), "t" | "u" | "v") {
            let mut items = Vec::new();
            for k in 1..=n {
                let at = placed(&body, &[(&v, k.to_string())]).ok_or("成分の式を読めません")?;
                items.push(l.emit(&at, 1)?.trim().to_string());
            }
            format!("{}=({})", crate::views::written(&name), items.join(","))
        } else {
            format!("{}_({v})={}{v};;{};1<={v}<={n})", crate::views::written(&name), super::index_rows::NAME, body.trim())
        }
    } else if let Some((v, from)) = indexed_head(&s).and_then(|(_, v, from)| if let [v] = v.as_slice() { Some((v.clone(), from)) } else { None }).filter(|(v, _)| grows(&s, v, sheet)) {
        // D_n = det (…)_{1≤i,j≤n}: 大きさが番号で決まるので、番号ごとの式に
        let right = s.from(from);
        let mut cases = Vec::new();
        for k in 1..=MAX_SIZE {
            let at = placed(&right, &[(&v, k.to_string())]).ok_or("右辺を読めません")?;
            cases.push(format!("{},{v}={k}", l.emit(&at, 0)?.trim()));
        }
        l.notes.push(format!("大きさが番号 {v} で決まる行列なので、{v} = {MAX_SIZE} までの値です"));
        format!("{}@cases({})", s.until(from), cases.join(";"))
    } else {
        l.emit(line, 0)?
    };
    if out == line {
        if !l.used.is_empty() {
            super::depends(line, l.used);
        }
        return Ok(None);
    }
    notes.append(&mut l.notes);
    super::depends(&out, l.used);
    Ok(Some(out))
}

/// 行 `s` が、名前 `name` そのものを決める行 `S=…`・`(R,U)=…` か
fn defines(s: &Scan, name: &str) -> bool {
    match s.tok(0) {
        Some(Tok::Var(v)) => v == name && s.tok(1) == Some(&Tok::Rel(Rel::Eq)),
        // ψ の字句は、関数の名前
        Some(Tok::Func(crate::functions::Func::Digamma)) => name == "psi" && s.tok(1) == Some(&Tok::Rel(Rel::Eq)),
        Some(Tok::LParen) => s.close(0).is_some_and(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq)) && (1..e).any(|k| letter(s.tok(k)).as_deref() == Some(name))),
        _ => false,
    }
}

/// 番号の定義の行の右辺（範囲の条件の前まで）で、1 つの項にちょうど 2 回出て、ほかで決まっていない番号について足した式と、その番号。
/// 括弧の中の和は項ごとに見る: $\frac12(F_{ki}F_{kj}-\delta_{ij})$ の k は、かっこの中の 1 つ目の項だけで足す
fn summed(s: &Scan, t: &Tables, sheet: &Sheet) -> Option<(String, Vec<String>)> {
    let (_, own, from) = indexed_head(s)?;
    let right = s.from(from);
    if right.starts_with(super::index_rows::NAME) {
        return None;
    }
    let b = Scan::new(&right)?;
    let end = b.find_outside(|t| *t == Tok::Comma).unwrap_or(b.len_tokens());
    let mut walk = Contract { b: &b, t: Some(t), params: sheet.params, own: &own, all: Vec::new(), outer: Vec::new(), once: BTreeSet::new(), deep: 0 };
    let (text, _) = walk.sum(0, end)?;
    (!walk.all.is_empty()).then_some((text, walk.all))
}

/// 右辺に番号 3 つ以上の成分がある行 $\sigma_{ij}=C_{ijkl}\varepsilon_{kl}$ の、2 回出る番号に `@sumset(k; ⊤)` を付けた行と、その番号
/// （個数は、テンソルの段 `crate::tensors` が決める）
pub(crate) fn open_sums(line: &str, params: &crate::eval::Params) -> Option<(String, Vec<String>)> {
    let s = Scan::new(line)?;
    let plain = matches!(s.tok(0), Some(Tok::Var(_))) && s.tok(1) == Some(&Tok::Rel(Rel::Eq));
    let (own, from) = indexed_head(&s).map(|h| (h.1, h.2)).or(plain.then_some((Vec::new(), 2)))?;
    let right = s.from(from);
    let b = Scan::new(&right)?;
    // 番号の無い左辺は、名前の付いた 2 つの番号が残らず組になる積 ½s_{ij}s_{ij} だけ（演算の印 ¬_(K)・族 ζ_k の並びは違う）
    let named = |k: usize| k > 0 && letter(b.tok(k - 1)).is_some();
    let lower = |v: &String| v.chars().all(char::is_lowercase);
    let two = |k: usize| named(k) && b.close(k + 1).and_then(|e| plain_indices(&b, k + 2, e)).is_some_and(|v| v.len() > 1 && v.iter().all(lower));
    let subs: Vec<usize> = (0..b.len_tokens()).filter(|&k| b.tok(k) == Some(&Tok::Sub)).collect();
    let whole = plain && !right.contains("@sum") && !right.contains(NAME) && !right.contains([',', '=', '∣']) && subs.iter().all(|k| named(*k)) && subs.iter().any(|k| two(*k));
    let many = |k: usize| b.tok(k) == Some(&Tok::Sub) && b.tok(k + 1) == Some(&Tok::LParen) && b.close(k + 1).and_then(|e| plain_indices(&b, k + 2, e)).is_some_and(|v| v.len() > 2);
    if right.starts_with(super::index_rows::NAME) || if plain { !whole } else { !right.contains("@slope(") && !(0..b.len_tokens()).any(many) } {
        return None;
    }
    let end = b.find_outside(|t| *t == Tok::Comma).unwrap_or(b.len_tokens());
    let mut walk = Contract { b: &b, t: None, params, own: &own, all: Vec::new(), outer: Vec::new(), once: BTreeSet::new(), deep: 0 };
    let (text, left) = walk.sum(0, end)?;
    if plain && !left.is_empty() {
        return None;
    }
    let tail = if end < b.len_tokens() { b.from(end) } else { String::new() };
    (!walk.all.is_empty()).then(|| (format!("{}{text}{tail}", s.until(from)), walk.all))
}

/// 2 回出る番号について足す（[`summed`]）
struct Contract<'a> {
    b: &'a Scan,
    /// 番号の個数を調べる行列（無ければ、範囲を付けない）
    t: Option<&'a Tables>,
    params: &'a crate::eval::Params,
    /// 左辺の番号
    own: &'a [String],
    /// 足した番号
    all: Vec<String>,
    /// 外の Σ・Π が動かしている番号（かっこの中で、もう一度足さない）
    outer: Vec<String>,
    /// かっこの外の項に、1 回だけ出る番号
    once: BTreeSet<String>,
    /// かっこの深さ
    deep: usize,
}

/// 等号で分けた式の並び `sides` で、1 つの項に 2 回出る番号について足した式・その番号・残る番号（どの項にも 1 回ずつの番号）。
/// 足すものが無ければ None
pub(super) fn repeated_sums(sides: &[String], params: &crate::eval::Params) -> Option<(Vec<String>, Vec<String>, Vec<String>)> {
    let walk = |own: &[String]| -> Option<(Vec<String>, Vec<String>, BTreeSet<String>)> {
        let (mut texts, mut all, mut once) = (Vec::new(), Vec::new(), BTreeSet::new());
        for side in sides {
            let b = Scan::new(side)?;
            let mut walk = Contract { b: &b, t: None, params, own, all: Vec::new(), outer: Vec::new(), once: BTreeSet::new(), deep: 0 };
            texts.push(walk.sum(0, b.len_tokens())?.0);
            all.extend(walk.all.into_iter().filter(|v| !all.contains(v)).collect::<Vec<_>>());
            once.extend(walk.once);
        }
        Some((texts, all, once))
    };
    let own: Vec<String> = walk(&[])?.2.into_iter().collect();
    let (texts, all, _) = walk(&own)?;
    (!all.is_empty()).then_some((texts, all, own))
}

impl Contract<'_> {
    /// 字句 `a..z` の和（同じ深さの + と − で分ける）の文と、足さずに残った番号の回数（項ごとの最大）
    fn sum(&mut self, a: usize, z: usize) -> Option<(String, BTreeMap<String, usize>)> {
        let (mut out, mut most) = (String::new(), BTreeMap::new());
        let mut from = a;
        let mut k = a;
        loop {
            if k < z && !matches!(self.b.tok(k), Some(Tok::Plus | Tok::Minus)) {
                k = match self.b.tok(k) {
                    Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃')) => self.b.close(k)? + 1,
                    _ => k + 1,
                };
                continue;
            }
            let (text, counts) = self.term(from, k)?;
            if self.deep == 0 {
                self.once.extend(counts.iter().filter(|(v, n)| **n == 1 && !self.params.contains_key(*v) && v.chars().all(char::is_alphabetic)).map(|x| x.0.clone()));
            }
            out += &text;
            for (v, n) in counts {
                let best = most.entry(v).or_insert(0);
                *best = n.max(*best);
            }
            if k >= z {
                return Some((out, most));
            }
            out += if self.b.tok(k) == Some(&Tok::Minus) { "-" } else { "+" };
            k += 1;
            from = k;
        }
    }

    /// 項 1 つ
    fn term(&mut self, a: usize, z: usize) -> Option<(String, BTreeMap<String, usize>)> {
        let b = self.b;
        let (mut out, mut counts, mut bound) = (String::new(), BTreeMap::<String, usize>::new(), Vec::new());
        let next = |k: usize| if k < b.len_tokens() { b.start(k) } else { b.len() };
        let mut k = a;
        while k < z {
            let open = b.tok(k + 1) == Some(&Tok::LParen) && k + 1 < z;
            match b.tok(k)? {
                Tok::Sub if open => {
                    let e = b.close(k + 1)?;
                    for v in plain_indices(b, k + 2, e)? {
                        *counts.entry(v).or_insert(0) += 1;
                    }
                    out += &b.chars(b.start(k), next(e + 1));
                    k = e + 1;
                }
                // Σ・Π が動かす文字
                Tok::Op(o) if open && o != crate::views::tensor_uses::strain::SLOPE && matches!(b.tok(k + 3), Some(Tok::Comma | Tok::Semi)) && letter(b.tok(k + 2)).is_some() => {
                    let e = b.close(k + 1)?;
                    bound.extend(letter(b.tok(k + 2)));
                    out += &b.chars(b.start(k), next(e + 1));
                    k = e + 1;
                }
                // クロネッカーの δ_{ij}
                Tok::Op(o) if open && o == "cdiff" => {
                    let e = b.close(k + 1)?;
                    for v in plain_indices(b, k + 2, e)? {
                        *counts.entry(v).or_insert(0) += 1;
                    }
                    out += &b.chars(b.start(k), next(e + 1));
                    k = e + 1;
                }
                // ∂u_k/∂x_i の番号
                Tok::Op(o) if open && o == crate::views::tensor_uses::strain::SLOPE => {
                    let e = b.close(k + 1)?;
                    for v in b.arguments(k + 1, e).iter().skip(1).take(2).filter(|v| v.trim().chars().all(char::is_alphabetic)) {
                        *counts.entry(v.trim().to_string()).or_insert(0) += 1;
                    }
                    out += &b.chars(b.start(k), next(e + 1));
                    k = e + 1;
                }
                // 番号の組を動かす `@sumset((j,k); ⊤)`
                Tok::Op(o) if open && o.ends_with("set") && b.tok(k + 2) == Some(&Tok::LParen) => {
                    let (e, inner) = (b.close(k + 1)?, b.close(k + 2)?);
                    bound.extend((k + 3..inner).filter_map(|j| letter(b.tok(j))));
                    out += &b.chars(b.start(k), next(e + 1));
                    k = e + 1;
                }
                Tok::LParen => {
                    let e = b.close(k)?;
                    // 引数の並びは、カンマごとに
                    out += "(";
                    let mut from = k + 1;
                    let commas: Vec<usize> = (k + 1..e).filter(|&j| b.tok(j) == Some(&Tok::Comma) && b.around(j).first() == Some(&k)).chain([e]).collect();
                    let depth = self.outer.len();
                    self.outer.extend(bound.iter().cloned());
                    for (i, &c) in commas.iter().enumerate() {
                        self.deep += 1;
                        let read = self.sum(from, c);
                        self.deep -= 1;
                        let (text, inner) = read?;
                        if i > 0 {
                            out += ",";
                        }
                        out += &text;
                        for (v, n) in inner {
                            *counts.entry(v).or_insert(0) += n;
                        }
                        from = c + 1;
                    }
                    self.outer.truncate(depth);
                    out += ")";
                    k = e + 1;
                }
                _ => {
                    out += &b.chars(b.start(k), next(k + 1));
                    k += 1;
                }
            }
        }
        let one = |v: &str| v.chars().count() == 1 && v.chars().all(char::is_alphabetic) && index_letter(v);
        let twice: Vec<String> = counts.iter().filter(|(v, n)| **n == 2 && one(v) && !self.own.contains(v) && !bound.contains(*v) && !self.outer.contains(*v) && !self.params.contains_key(*v)).map(|x| x.0.clone()).collect();
        for v in bound {
            counts.remove(&v);
        }
        for v in twice {
            out = match self.t {
                Some(t) => format!("@sum({v},1,{}) ({})", t.extent(&v, b, a, z)?, out.trim()),
                None => format!("@sumset({v}; ⊤) ({})", out.trim()),
            };
            counts.remove(&v);
            if !self.all.contains(&v) {
                self.all.push(v);
            }
        }
        Some((out, counts))
    }
}

/// 関数の定義の行 `D(M)=…` の、大文字の引数
fn formal(s: &Scan, t: &Tables) -> Vec<String> {
    let (Some(Tok::Var(f)), Some(Tok::LParen)) = (s.tok(0), s.tok(1)) else { return Vec::new() };
    let Some(end) = s.close(1).filter(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq))) else { return Vec::new() };
    let names: Vec<String> = s.arguments(1, end);
    let upper = |n: &String| n.chars().count() == 1 && n.chars().all(char::is_uppercase);
    // D(A)=… の A が行列の行で、D を決めた行がほかにあれば、D の値の等式（A は行列のほう）
    let equation = names.iter().all(|n| t.sizes.contains_key(n)) && t.functions.iter().filter(|g| *g == f).count() > 1;
    if equation { Vec::new() } else { names.into_iter().filter(upper).collect() }
}

/// 行の行列の大きさが、行の番号 `v` で決まるか（スライダーの v は、その値）
fn grows(s: &Scan, v: &str, sheet: &Sheet) -> bool {
    !sheet.params.contains_key(v) && (0..s.len_tokens()).filter_map(|k| frame(s, k)).any(|(i, j, ..)| [i, j].iter().any(|x| x.1 .1.contains(v)))
}

impl Line<'_> {
    fn note(&mut self, name: &str) {
        for n in self.t.sliders.get(name).into_iter().flatten() {
            if !self.used.contains(n) {
                self.used.push(n.clone());
            }
        }
        if self.t.heads.contains(name) && !self.used.iter().any(|n| n == name) {
            self.used.push(name.into());
        }
    }

    /// 成分の式を並べた行列
    fn matrix(&mut self, i: &str, rows: &Range, j: &str, cols: &Range, body: &str, depth: usize) -> Result<String, String> {
        for t in [&rows.0, &rows.1, &cols.0, &cols.1] {
            Scan::new(t).into_iter().flat_map(|s| s.names()).filter(|n| self.sheet.params.contains_key(n)).for_each(|n| self.used.push(n));
        }
        let ((a, m), (b, n)) = (count(rows, self.sheet)?, count(cols, self.sheet)?);
        // 番号の文字のまま a_{ik}・M_{ij} を読んでから、番号を入れる（入れた後の数の並びは、2 桁の番号と見分けられない）
        let body = self.emit(body, depth + 1)?;
        let mut out = Vec::with_capacity(m);
        for r in 0..m as i64 {
            let mut row = Vec::with_capacity(n);
            for c in 0..n as i64 {
                let at = placed(&body, &[(i, (a + r).to_string()), (j, (b + c).to_string())]).ok_or("成分の式を読めません")?;
                let at = super::settled_cases::settled(&at);
                let text = self.emit(&at, depth + 1)?.trim().to_string();
                row.push(integer(&text).map_or(text, |v| v.to_string()));
            }
            out.push(row.join(","));
        }
        Ok(format!("⟦{}⟧", out.join(";")))
    }

    /// 文の中の成分・小行列・ε・範囲の無い Σ を直す
    fn emit(&mut self, text: &str, depth: usize) -> Result<String, String> {
        if depth > 16 {
            return Err("成分の決め方が、自分自身を使っています".into());
        }
        let Some(s) = Scan::new(text) else { return Ok(text.into()) };
        let end = s.len_tokens();
        let mut out = String::new();
        let mut k = 0;
        while k < end {
            let next = |k: usize| if k < end { s.start(k) } else { s.len() };
            if let Some((i, j, a, b)) = frame(&s, k) {
                let body = s.chars(s.start(a), s.start(b));
                out += &self.matrix(&i.0, &i.1, &j.0, &j.1, &body, depth)?;
                k = b + 1;
                continue;
            }
            if let Some((t, to)) = self.ranged(&s, k) {
                out += &t;
                k = to;
                continue;
            }
            if let Some(Tok::Var(v)) = s.tok(k) {
                let v = v.clone();
                if self.t.sliders.get(&v).is_some_and(|l| !l.is_empty()) {
                    self.note(&v);
                }
                let found = if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
                    let Some(e) = s.close(k + 2) else { return Ok(text.into()) };
                    indices(&s, k + 3, e).map(|list| (v.clone(), list, e + 1))
                } else if !self.sheet.params.contains_key(&v) && !self.t.heads.contains(&v) {
                    numbered(&v).map(|(h, d)| (h.to_string(), d.chars().map(|c| Index { text: c.into(), hat: false }).collect(), k + 1))
                } else {
                    None
                };
                if let Some((name, list, to)) = found {
                    if let Some(t) = self.entry(&s, k, &name, list, depth)? {
                        out += &t;
                        k = to;
                        continue;
                    }
                }
            }
            out += &s.chars(s.start(k), next(k + 1));
            k += 1;
        }
        Ok(out)
    }

    /// 成分 1 つの文（読まなければ None）
    fn entry(&mut self, s: &Scan, at: usize, name: &str, list: Vec<Index>, depth: usize) -> Result<Option<String>, String> {
        if list.len() >= 2 && self.t.is_sign(name) && !self.sheet.params.contains_key(name) && list.iter().all(|i| !i.hat) {
            return Ok(Some(levi(&list)));
        }
        // x_{(1)} の x_1 がスライダーなら、その名前に
        if let ([i], 1) = (list.as_slice(), name.chars().count()) {
            if i.text.bytes().all(|b| b.is_ascii_digit()) && self.sheet.params.contains_key(&format!("{name}{}", i.text)) {
                return Ok(Some(format!("{name}_{}", i.text)));
            }
        }
        if let ([i], Some((v, body))) = (list.as_slice(), self.t.lists.get(name).cloned()) {
            self.note(name);
            let e = placed(&body, &[(&v, i.text.clone())]).ok_or("右辺を読めません")?;
            return Ok(Some(format!("({})", self.emit(&e, depth + 1)?)));
        }
        let [i, j] = list.as_slice() else { return Ok(None) };
        let (row, col) = (self.emit(&i.text, depth + 1)?, self.emit(&j.text, depth + 1)?);
        let (row, col) = (row.trim(), col.trim());
        // 引数の行列 M の成分 M_{11}・m_{1σ(1)}
        let upper = name.to_uppercase();
        if let Some(m) = self.formal.iter().find(|p| *p == name || **p == upper && !self.t.heads.contains(name) && !self.sheet.params.contains_key(name)) {
            return Ok(Some(if i.hat && j.hat { format!("@minor({m},{row},{col})") } else { format!("{m}_({row},{col})") }));
        }
        let slider = self.sheet.params.contains_key(name);
        if i.hat != j.hat {
            return Err(format!("小行列は {0}_{{\\hat i\\hat j}} のように、除く行と列の両方に ^ を付けてください", crate::expand::pretty_name(name)));
        }
        // スライダー a と行列 A があるときの a_{ij} は、A の成分（数の a に番号は付かない）
        if let Some(m) = self.t.matrix(name, true).filter(|m| !slider || m != name) {
            // A=(a_{ij}) の a_{ij} は、A を決める材料。A の成分と読むと、自分自身に戻る
            if m != name && self.own.as_deref() == Some(m.as_str()) {
                return Err(format!("{m} の成分 {name}_{{ij}} が決まっていません（{name}_{{ij}} = i + j のような行を足してください）"));
            }
            self.note(&m);
            let written = crate::views::written(&m);
            if i.hat {
                return Ok(Some(format!("@minor({written},{row},{col})")));
            }
            // 書いた番号が範囲の外なら、ここで言う
            if let (Ok(r), Ok(c)) = (row.parse::<usize>(), col.parse::<usize>()) {
                let (rows, cols) = self.t.sizes[&m];
                if r == 0 || c == 0 || r > rows || c > cols {
                    return Err(format!("{} は {rows}×{cols} の行列なので、({r}, {c}) 成分はありません", crate::expand::pretty_name(&m)));
                }
            }
            let written = if m == "psi" { "{psi}".into() } else { written };
            return Ok(Some(format!("{written}_({row},{col})")));
        }
        if let Some(r) = self.t.rules.get(name).cloned().filter(|_| !slider && !i.hat) {
            self.note(name);
            let e = placed(&r.body, &[(&r.letters[0], row.into()), (&r.letters[1], col.into())]).ok_or("右辺を読めません")?;
            return Ok(Some(format!("({})", self.emit(&e, depth + 1)?)));
        }
        if name == "M" && !slider && !i.hat && !self.t.heads.contains("M") {
            let Some(m) = self.only.clone() else { return Ok(None) };
            self.note(&m);
            let minor = format!("@minor({},{row},{col})", crate::views::written(&m));
            let before = |d: usize| at.checked_sub(d).and_then(|k| s.tok(k));
            let is = |t: Option<&Tok>, n: &str| matches!(t, Some(Tok::Op(o)) if o == n);
            let whole = is(before(1), "det") || before(1) == Some(&Tok::LParen) && is(before(2), "det") || before(1) == Some(&Tok::LParen) && before(2) == Some(&Tok::Func(crate::functions::Func::Abs));
            let shown = crate::expand::pretty_name(&m);
            let note = format!("M_ij は、{shown} の i 行と j 列を除いた小行列{}と読みました", if whole { "" } else { "式" });
            if !self.notes.contains(&note) {
                self.notes.push(note);
            }
            return Ok(Some(if !whole { format!("@det({minor})") } else if before(1) == Some(&Tok::LParen) { minor } else { format!("({minor})") }));
        }
        Ok(None)
    }

    /// 範囲の書いていない `@sumset(j; ⊤)`・`@sumset((i,j,k); ⊤)`: 番号を使う行列の大きさから
    fn ranged(&self, s: &Scan, k: usize) -> Option<(String, usize)> {
        let Tok::Op(o) = s.tok(k)? else { return None };
        if !matches!(o.as_str(), "sumset" | "prodset") || s.tok(k + 1) != Some(&Tok::LParen) {
            return None;
        }
        let end = s.close(k + 1)?;
        if s.tok(end - 1) != Some(&Tok::Sym('⊤')) || s.tok(end - 2) != Some(&Tok::Semi) {
            return None;
        }
        let letters: Vec<String> = (k + 2..end - 2).filter_map(|j| letter(s.tok(j))).collect();
        let sizes: Vec<usize> = letters.iter().map(|v| self.t.extent(v, s, end, s.len_tokens())).collect::<Option<_>>()?;
        let head = if let [v] = letters.as_slice() { v.clone() } else { format!("({})", letters.join(",")) };
        let conditions: Vec<String> = letters.iter().zip(sizes).map(|(v, n)| format!("1<={v}<={n}")).collect();
        Some((format!("@{o}({head}; {}) ", conditions.join(",")), end + 1))
    }
}

/// $\varepsilon_{ijk\dots}$: 番号の並びが偶置換なら 1、奇置換なら −1、重なりがあれば 0。番号の差の符号の積
fn levi(list: &[Index]) -> String {
    let numbers: Option<Vec<i64>> = list.iter().map(|i| i.text.parse().ok()).collect();
    if let Some(v) = numbers {
        let sign: i64 = (0..v.len()).flat_map(|b| (0..b).map(move |a| (a, b))).map(|(a, b)| (v[b] - v[a]).signum()).product();
        return format!("({sign})");
    }
    let parts: Vec<String> = (0..list.len()).flat_map(|b| (0..b).map(move |a| (a, b))).map(|(a, b)| format!("sign(({})-({}))", list[b].text, list[a].text)).collect();
    format!("({})", parts.join("*"))
}
