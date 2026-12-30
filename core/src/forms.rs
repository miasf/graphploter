//! 微分形式 $\omega=P\,dx+Q\,dy$・$f\,dx\wedge dy$ と、数のベクトルの $u\wedge v$（文書 36 の RG2・文書 39）。
//!
//! 係数は計算エンジンの文のまま持ち（[`Form`]）、読む・∧・外微分 d はどれも文の書き直しだけでする。値・図・真偽は、係数の式を今までの道に渡して出す:
//!
//! - [`algebra`]: 座標の並びと、∧・⊗・挿入・値の計算。[`read`]: 式の読み。[`operate`]: 点での値 $\omega_p(v)$・引き戻し $F^*$・$\iota_X$。
//!   [`lie`]: リー微分と交換子。[`metric`]: 計量・星・♭・♯・余微分。
//!   [`matrix`]: 成分が形式の行列。[`integral`]: 積分（範囲 × 形式か密度）。[`chains`]・[`shapes`]・[`sweep`]・[`stokes`]: 鎖と境界、ストークスの等式の行。[`index`]: 上の添字と ⋯。[`unknown`]: 決めていない係数の関数。
//!   [`picture`]: 図に渡す値（文書 39 の WF5）。
//!   [`closed`]・[`holes`]: 閉じた形式と完全な形式（$\omega=d\eta$ の $\eta$・穴を回る積分・$H^k_{\mathrm{dR}}$ の次元）。
//!   [`complex`]: 複素の形式 $dz,d\bar z$ と $\partial,\bar\partial$（読む前に実の座標の文へ開く）
//! - 積分 $\int_D d\omega$・$\oint_{\partial D}\omega$（`latex.ts` の印 `{form}` か、d の文字が形式の名前 `{d_omega}`）と、ベクトルを入れた値は、
//!   [`rewrite`] が今までの式に書き直す
//! - 形式の行は [`crate::views::forms`]（図と種類の文と、右下の式）、等式の行はそこの真偽
//! - `∧` は「かつ」と同じ字。形式と読むのは、`d` と座標（`dx`）・形式の名前のある式だけ（[`Book::is_form`]）。
//!   `d` というスライダー・定義があれば、`d x` は今までどおり積。両側が数のベクトルなら [`Book::vectors`]。どちらでもなければ今までの読み
//!
//! $dx_i\wedge dx_i=0$、$dx_j\wedge dx_i=-dx_i\wedge dx_j$ なので、項は座標の順に並べた組ごとに 1 つ（並べ替えの符号を係数に付ける）。

mod algebra;
mod chains;
pub(crate) mod closed;
mod complex;
pub(crate) mod contact;
mod grams;
mod holes;
mod index;
mod integral;
mod lie;
pub(crate) mod matrix;
mod metric;
pub(crate) mod normal;
mod operate;
pub(crate) mod picture;
mod potential;
pub(crate) mod read;
mod shapes;
mod stokes;
mod sweep;
mod unknown;
mod volume;

use std::cell::RefCell;

use crate::eval::Params;
use crate::parser::Tok;

pub(crate) use algebra::{Coord, Form};
pub(crate) use lie::Field;
pub(crate) use metric::{interval, Metric, LINE};
pub(crate) use complex::bar_name;
pub(crate) use operate::engine_text;
pub(crate) use potential::{coordinates, is_form, letter, potential, shown, single};
pub(crate) use read::{definition, owns, Book};
use read::{step, Text, DEEP};

// ---------------------------------------------------------------------------
// 積分とベクトルの ∧ の書き直し
// ---------------------------------------------------------------------------

/// 書き直しの要る印のある文か（形式の積分・∧・d の無い積分・外冪の次元）
fn marked(text: &str) -> bool {
    text.contains("@dim") && text.contains(['H', '/']) || ["@intset(", "∧", "{auto}", "@wedgepow", "@lebint("].iter().any(|w| text.contains(w))
}

/// 定義の行の、形式の積分・ベクトルの ∧ を書き直す（どれも変わらなければ None）
pub(crate) fn definitions(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    // 関数・ベクトル場を式で決める行 h=⋆d⋆X^(♭)・Z=[X,Y] は、先に、係数を書いた行に
    let made = plain_definitions(lines, params);
    let given: Vec<&str> = made.as_ref().map_or(lines.to_vec(), |v| v.iter().map(String::as_str).collect());
    rewritten(&given, params).or(made)
}

/// 係数の計算には、ほかの行の関数の値が要るので、まだ書き直していない行を除いた定義の表を入れて、上の行から 1 つずつ
fn plain_definitions(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    let wanted = |l: &str, all: &[&str]| l.contains('=') && Book::new(all.to_vec(), params).makes(l);
    let todo: Vec<usize> = (0..lines.len()).filter(|k| operate::hinted(lines[*k]) && wanted(lines[*k], lines)).collect();
    if todo.is_empty() {
        return None;
    }
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    let mut left = todo.clone();
    let mut changed = false;
    // 後ろの行の名前を使う行のために、変わらなくなるまで
    for _ in 0..todo.len() {
        let before = left.len();
        for k in left.clone() {
            let rest: Vec<&str> = out.iter().enumerate().filter(|(i, _)| !left.contains(i)).map(|(_, l)| l.as_str()).collect();
            let _defs = crate::expand::install(crate::expand::Defs::parse(&rest.join("\n"), params));
            let all: Vec<&str> = out.iter().map(String::as_str).collect();
            if let Ok(Some(new)) = Book::new(all, params).plainly(lines[k]) {
                out[k] = new;
                left.retain(|i| *i != k);
                changed = true;
            }
        }
        if left.is_empty() || left.len() == before {
            break;
        }
    }
    changed.then_some(out)
}

fn rewritten(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    let forms = lines.iter().any(|l| l.contains('d') && l.contains('='));
    let wanted = |l: &str| marked(l) || forms && l.contains(['(', '⟦']);
    if !lines.iter().any(|l| wanted(l)) {
        return None;
    }
    let mut changed = false;
    let out = lines
        .iter()
        .map(|l| match wanted(l).then(|| rewrite_with(l, lines, params)) {
            Some(Ok((Some(t), _))) => {
                changed = true;
                t
            }
            _ => l.to_string(),
        })
        .collect();
    changed.then_some(out)
}

thread_local! {
    /// 厳密値の道で読んでいる（[`rewrite_exact`]）
    static EXACT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn exactly() -> bool {
    EXACT.with(std::cell::Cell::get)
}

/// [`rewrite`] と同じ。値と図を今までの道で出す行 $\oint_{\partial D}x\,dy$ も、式で書ける値があれば、その値に
pub(crate) fn rewrite_exact(source: &str, params: &Params) -> Result<Option<String>, String> {
    let before = EXACT.with(|e| e.replace(true));
    let out = rewrite(source, params);
    EXACT.with(|e| e.set(before));
    out
}

/// これから読む行の、形式の積分・ベクトルの ∧ を書き直す（変わらなければ None）
pub(crate) fn rewrite(source: &str, params: &Params) -> Result<Option<String>, String> {
    if crate::antiderivatives::owns(source) {
        return Ok(None);
    }
    let defs = crate::expand::current_defs();
    // 行列値の形式のうち、値が 1 つの形式になる部分 tr(A∧B)・A_12（文書 39 の WF7）
    let opened = matrix::opened(source, &Book::new(defs.views.lines(), params), true);
    if let Some(text) = opened {
        note_names(source, &defs.views.lines(), params);
        return Ok(Some(rewrite(&text, params)?.unwrap_or(text)));
    }
    if let Some(why) = matrix::integrated(source, &Book::new(defs.views.lines(), params)) {
        return Err(why);
    }
    if !marked(source) && !source.contains(['(', '⟦']) && !operate::hinted(source) {
        return Ok(None);
    }
    // 答えの出るストークスの等式は、書き直さずに行の機能へ
    if chain_row(source, &defs.views.lines(), params)?.is_some() {
        return Ok(None);
    }
    let (out, said) = rewrite_with(source, &defs.views.lines(), params)?;
    if out.is_some() {
        said.iter().for_each(|s| crate::expand::add_note(s));
        // 使った形式・集合・ベクトルの行が変われば、計算し直す
        note_names(source, &defs.views.lines(), params);
    }
    Ok(out)
}

/// 文の ∧ の全部が、数のベクトルどうしの $u\wedge v$ で、値（平面で数・空間で 3 成分）になるか（文書 40 の D5）
pub(crate) fn numeric_wedge(source: &str, lines: &[&str], params: &Params) -> bool {
    // 4 次元からの |u∧v| を成分に直す道（[`grams`]）は数えない（大きさは [`crate::areas`] がグラムの行列式で読む）
    Book::new(lines.to_vec(), params).crossed(source).is_some_and(|t| !t.contains('∧'))
}

/// 文に出る名前（名前の行の右辺の中も）を、使ったと数える
pub(crate) fn note_names(text: &str, lines: &[&str], params: &Params) {
    let book = Book::new(lines.to_vec(), params);
    let mut seen: Vec<String> = Vec::new();
    let mut todo = vec![text.to_string()];
    while let Some(s) = todo.pop() {
        crate::views::note_sliders(&s, params);
        let Some(t) = Text::read(&s) else { continue };
        for k in 0..t.toks.len() {
            let Some(v) = t.var(k).map(|v| v.strip_prefix("d_").unwrap_or(v)) else { continue };
            if seen.iter().any(|n| n == v) {
                continue;
            }
            seen.push(v.to_string());
            if let Some((_, right)) = book.sides(v) {
                crate::expand::note_used(v);
                todo.push(right.to_string());
            }
        }
    }
}

/// 書き直した文と、行の下に書く約束（計量・向き・符号）
fn rewrite_with(source: &str, lines: &[&str], params: &Params) -> Result<(Option<String>, Vec<String>), String> {
    let book = Book::new(lines.to_vec(), params);
    // dim H^k_dR(M) は数（文書 39 の WF8）
    if let Some(text) = crate::views::closed_forms::counted(source, &book)? {
        let (more, said) = rewrite_with(&text, lines, params)?;
        return Ok((Some(more.unwrap_or(text)), said));
    }
    if operate::hinted(source) || source.contains("@lap") || source.contains('=') && lines.iter().any(|l| operate::hinted(l)) {
        // 関数・ベクトル場を決める行は、係数を書いた行に。ほかの行は、形式の行の道が読む
        if let Some(text) = book.plainly(source)? {
            return Ok((Some(text), book.said()));
        }
        if let Some(text) = book.laplacians(source)? {
            return Ok((Some(text), book.said()));
        }
        if book.settled_row(source) {
            return Ok((None, Vec::new()));
        }
        // ベクトルの式を計算できなかった理由
        if let Some(e) = book.fault().filter(|_| source.contains('♯') || book.bracketed(source, 0)) {
            return Err(e);
        }
    }
    // ω(v) = −y は、値を比べる等式（値の文に書き直すと、曲線の式に読まれる）
    if book.valued_row(source) {
        return Ok((None, Vec::new()));
    }
    book.gather(source);
    volume::lengthless(source, &book);
    let mut text: Option<String> = integral::exterior_dimension(source).or(book.indexed(source)?);
    fn now<'t>(t: &'t Option<String>, source: &'t str) -> &'t str {
        t.as_deref().unwrap_or(source)
    }
    text = book.filled(now(&text, source))?.or(text);
    if let Some(why) = integral::divergence(now(&text, source), params) {
        return Err(why);
    }
    text = book.applied(now(&text, source))?.or(text);
    text = book.integrals(now(&text, source))?.or(text);
    Ok((book.vectors(now(&text, source)).or(text), book.said()))
}

/// 決めた演算の無い ⋆ のうち、微分形式の星か（代数の道が、積に書き直さないように）
pub(crate) fn hodge(line: &str, lines: &[&str], params: &Params) -> bool {
    line.contains('⋆') && Book::new(lines.to_vec(), params).has_star(line)
}

/// ストークスの等式の行 $\int_{\partial M}\omega=\int_Md\omega$ と、鎖の等式の行 $\partial\partial M=0$ の答え（その形でなければ None）
pub(crate) fn chain_row(source: &str, lines: &[&str], params: &Params) -> Result<Option<stokes::Answer>, String> {
    if !source.contains('=') || !(source.contains('∂') || source.contains("@intset(")) {
        return Ok(None);
    }
    type Kept = (String, Result<Option<stokes::Answer>, String>);
    thread_local! { static LAST: RefCell<Option<Kept>> = const { RefCell::new(None) }; }
    // 書き直しの前（[`rewrite`]）と、行の機能（[`crate::views::forms`]）の 2 度呼ばれるので、直前の答えを覚えておく
    let mut values: Vec<String> = params.iter().map(|(n, v)| format!("{n}={v}")).collect();
    values.sort();
    let key = format!("{source}\x00{}\x00{}", lines.join("\x00"), values.join(","));
    let book = Book::new(lines.to_vec(), params);
    let out = LAST.with(|l| l.borrow().as_ref().filter(|k| k.0 == key).map(|k| k.1.clone())).unwrap_or_else(|| {
        let own = book.stokes(source).and_then(|a| if a.is_some() { Ok(a) } else { book.chain_equation(source) });
        LAST.with(|l| *l.borrow_mut() = Some((key, own.clone())));
        own
    })?;
    if out.is_some() {
        note_names(source, lines, params);
    }
    Ok(out)
}

/// 縁か鎖の上の積分の等式の行か
pub(crate) fn about_chains(source: &str, lines: &[&str], params: &Params) -> bool {
    Book::new(lines.to_vec(), params).owns_stokes(source)
}

/// 番号の書き方（上の添字・⋯）だけをそろえた行（変わらなければ None）
pub(crate) fn indexed(source: &str, params: &Params) -> Result<Option<String>, String> {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    if let Some(text) = matrix::opened(source, &Book::new(lines.clone(), params), true) {
        return Ok(Some(indexed(&text, params)?.unwrap_or(text)));
    }
    if !source.contains(['∧', '⊗', '^', '_']) || !source.contains('d') {
        return Ok(None);
    }
    Book::new(lines, params).indexed(source)
}

impl Book<'_> {
    /// ベクトルを入れた形式 `ω_(p)(v,w)` を、値の文に
    fn applied(&self, source: &str) -> Result<Option<String>, String> {
        if !source.contains(['(', '⟦']) || !self.worth(source) {
            return Ok(None);
        }
        let open = self.opened(source);
        let Some(t) = Text::read(open.as_deref().unwrap_or(source)) else { return Ok(None) };
        let n = t.toks.len();
        let mut out = String::new();
        let mut from = 0;
        let mut k = 0;
        while k < n {
            let Some(end) = self.applies(&t, k, n, 0) else {
                k += 1;
                continue;
            };
            out.extend(&t.chars[from..t.toks[k].pos]);
            out.push_str(&self.evaluation(&t, k, n, 0)?);
            from = t.toks.get(end).map_or(t.chars.len(), |x| x.pos);
            k = end;
        }
        out.extend(&t.chars[from..]);
        Ok((from > 0).then_some(out))
    }

    // ---- 数のベクトルの u∧v ----

    /// 数のベクトルどうしの `u∧v` を、外積 `(u)×(v)` に（平面なら符号つきの面積、空間なら 3 成分。無ければ None）
    pub(crate) fn vectors(&self, source: &str) -> Option<String> {
        // |a∧b|・⟨a∧b,c∧d⟩（4 次元から・3 本から。[`grams`]）
        if let Some(text) = self.grams(source) {
            return Some(self.vectors(&text).unwrap_or(text));
        }
        self.crossed(source)
    }

    /// 平面・空間の u∧v だけを直す（[`Book::vectors`] の後半）
    fn crossed(&self, source: &str) -> Option<String> {
        if !source.contains('∧') {
            return None;
        }
        let t = Text::read(source)?;
        let n = t.toks.len();
        let k = (0..n).find(|k| t.toks[*k].tok == Tok::Sym('∧') && self.sides_of(&t, *k).is_some())?;
        let (a, b) = self.sides_of(&t, k)?;
        // 両側の文（位置は文字の単位）
        let (l, r) = (t.slice(a, k), t.slice(k + 1, b));
        let head: String = t.chars[..t.toks[a].pos].iter().collect();
        let tail: String = t.toks.get(b).map_or(String::new(), |x| t.chars[x.pos..].iter().collect());
        let once = format!("{head}(({l})×({r})){tail}");
        Some(self.vectors(&once).unwrap_or(once))
    }

    /// 字句 k の ∧ の両側（積のまとまり）が、同じ数の成分のベクトルなら、その端
    fn sides_of(&self, t: &Text, k: usize) -> Option<(usize, usize)> {
        let stop = |x: &Tok| matches!(x, Tok::Plus | Tok::Minus | Tok::Comma | Tok::Rel(_) | Tok::Semi) || matches!(x, Tok::Sym(c) if *c != '∧');
        let mut a = k;
        let mut depth = 0;
        while a > 0 {
            let x = &t.toks[a - 1].tok;
            depth -= step(x);
            if depth < 0 || depth == 0 && (stop(x) || *x == Tok::Sym('∧')) && step(x) == 0 {
                break;
            }
            a -= 1;
        }
        let mut b = k + 1;
        depth = 0;
        while b < t.toks.len() {
            let x = &t.toks[b].tok;
            depth += step(x);
            if depth < 0 || depth == 0 && (stop(x) || *x == Tok::Sym('∧')) && step(x) == 0 {
                break;
            }
            b += 1;
        }
        let (l, r) = (self.components(t, a, k, 0)?, self.components(t, k + 1, b, 0)?);
        (l == r && (2..=3).contains(&l)).then_some((a, b))
    }

    /// 積のまとまり（字句 a..b）がベクトル 1 つと数の積なら、成分の数
    fn components(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<usize> {
        let mut found = None;
        let mut k = a;
        while k < b {
            let mut end = k + 1;
            let one = match t.tok(k)? {
                Tok::LParen => {
                    end = t.close(k).filter(|j| *j < b)? + 1;
                    let commas = t.outside(k + 1, end - 1, |j| t.toks[j].tok == Tok::Comma);
                    if commas.is_empty() {
                        // (u+v): どの項も同じ数の成分
                        let cuts = t.outside(k + 1, end - 1, |j| matches!(t.toks[j].tok, Tok::Plus | Tok::Minus));
                        let mut from = k + 1;
                        let mut dims = Vec::new();
                        for c in cuts.into_iter().chain([end - 1]) {
                            if from < c {
                                dims.push(self.components(t, from, c, depth + 1));
                            }
                            from = c + 1;
                        }
                        let first = dims.first().copied().flatten();
                        if dims.iter().any(|d| *d != first) {
                            return None;
                        }
                        first
                    } else {
                        Some(commas.len() + 1)
                    }
                }
                Tok::Var(v) if t.tok(k + 1) != Some(&Tok::LParen) && t.tok(k + 1) != Some(&Tok::Sub) && !self.params.contains_key(v) => self.vector(v, depth),
                Tok::Func(_) | Tok::Op(_) | Tok::Var(_) if matches!(t.tok(k + 1), Some(Tok::LParen | Tok::Sub)) => {
                    // 添字 A_(1,1) の番号の組は、ベクトルでない
                    let open = if t.tok(k + 1) == Some(&Tok::Sub) { k + 2 } else { k + 1 };
                    end = t.close(open).filter(|j| *j < b)? + 1;
                    None
                }
                Tok::Num(_) | Tok::Const(_) | Tok::Var(_) | Tok::Star | Tok::Slash => None,
                _ => return None,
            };
            if one.is_some() && found.is_some() {
                return None;
            }
            found = found.or(one);
            k = end;
        }
        found
    }

    /// 名前の行が決めたベクトルの成分の数（`u=(1,2)`・`w=2u`）
    fn vector(&self, name: &str, depth: usize) -> Option<usize> {
        let (args, right) = self.sides(name)?;
        if !args.is_empty() || depth >= DEEP {
            return None;
        }
        let t = Text::read(right)?;
        self.components(&t, 0, t.toks.len(), depth + 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str, lines: &[&str]) -> Form {
        Book::new(lines.to_vec(), &Params::new()).read(text).unwrap()
    }

    fn terms(text: &str, lines: &[&str]) -> Vec<(String, String)> {
        read(text, lines).terms.iter().map(|(k, c)| (k.iter().map(Coord::name).collect::<Vec<_>>().join(" "), c.clone())).collect()
    }

    fn is(got: Vec<(String, String)>, want: &[(&str, &str)]) {
        assert_eq!(got, want.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<Vec<_>>());
    }

    #[test]
    fn differentials_are_ordered_with_signs() {
        is(terms("dx∧dy", &[]), &[("x y", "1")]);
        is(terms("dy∧dx", &[]), &[("x y", "-(1)")]);
        is(terms("dx∧dx", &[]), &[]);
        is(terms("dx⊗dx", &[]), &[("x x", "1")]);
        is(terms("dx_2∧dx_1", &[]), &[("x1 x2", "-(1)")]);
        is(terms("dp∧dq", &[]), &[("q p", "-(1)")]);
    }

    #[test]
    fn a_form_needs_d_and_a_coordinate() {
        let params = Params::new();
        let book = Book::new(vec!["{omega}=x dy-y dx", "f(x,y)=x y", "a=3"], &params);
        for yes in ["x dy", "d {omega}", "2 {omega}", "d f", "d(x y)", "{omega}∧dx", "((x dy-y dx)/(x^(2)+y^(2)))", "sin x dx", "dq", "x_1 dx_2", "f(x,y) dx∧dy", "d(7)", "d(k x)"] {
            assert!(book.is_form(yes), "{yes}");
        }
        for no in ["x y", "x>0∧y>0", "a", "f(x,y)", "sin x", "@diff(x) y", "p∧q", "x=1∧y=2", "d(Δ)", "d(p,q)", "d b", "b d c", "dx((1,2))", "(dx∧dy)((1,0),(0,1))"] {
            assert!(!book.is_form(no), "{no}");
        }
        let mut params = Params::new();
        params.insert("d".into(), num_complex::Complex64::new(2.0, 0.0));
        assert!(!Book::new(vec![], &params).is_form("d x"));
    }

    #[test]
    fn a_differential_equation_is_not_an_identity_row() {
        let params = Params::new();
        let book = Book::new(vec!["{omega}=x dy-y dx"], &params);
        assert!(book.equation("2 x y dx+x^(2) dy=0").is_none());
        assert!(book.equation("d(d {omega})=0").is_some());
        assert!(book.equation("dx∧dx=0").is_some());
        assert!(book.equation("d {omega}=2 dx∧dy").is_some());
        assert!(book.equation("x=0").is_none());
    }
}
