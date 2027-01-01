//! 複素の形式 $dz=dx+i\,dy$・$d\bar z=dx-i\,dy$ と、$\partial$・$\bar\partial$（文書 39 の WF6）。
//!
//! 計算はどれも実の座標の形式でする。複素数の文字は、行を読む前に実の座標の式へ開く（[`Book::opened`]）:
//!
//! - $z\to x+iy$、$w\to u+iv$、$\zeta\to\xi+i\eta$、$z_k\to x_k+iy_k$、$w_k\to u_k+iv_k$。`z=x+iy` の形の行があれば、その行の右辺
//! - $z$ が複素数か第 3 の座標かは、行と、行が使う名前の行の中身で決める（[`Signs`]）: $\bar z$・$\operatorname{Re}z$・$\partial$・$\bar\partial$ があるか、
//!   `z=x+iy` の行があれば複素数。$i$ だけなら、同じ辺に $x,y$ が無いとき。どれも無ければ今までどおり実の座標
//! - $\partial,\bar\partial$ は、演算の名前 [`HOLO`]・[`ANTI`] に替えて、`d` と同じ所（[`super::read`]）で読む。
//!   $\partial\alpha=\sum_k dz_k\wedge\frac12(\partial_{x_k}-i\partial_{y_k})\alpha$、$\bar\partial\alpha=\sum_k d\bar z_k\wedge\frac12(\partial_{x_k}+i\partial_{y_k})\alpha$
//!   （$dz_k,d\bar z_k$ の係数は数なので、座標 $dx,dy$ の係数だけを微分すればよい）
//! - 係数を実部と虚部に分けるのは [`parts`]、$z,\bar z$ の式に戻すのは [`turned`]。$\wedge$ と基底の取り替えの符号は [`Form`]（芯は `fieldnum::exterior`）
//!
//! 等式は、係数の差の実部と虚部がどちらも式のまま 0 のときだけ真（[`Book::real_and_imaginary`]）。

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use super::algebra::{Coord, Form};
use super::operate::engine_text;
use super::read::{glue, Book, Text, DEEP};
use crate::exact::assume::Assumptions;
use crate::exact::diff::{diff, subst_checked};
use crate::exact::term::{add, call, div, has_i, mul, neg, pow, sub, Atom, Term};
use crate::exact::vanish;
use crate::functions::Func;
use crate::parser::{Constant, Tok};

/// 演算 $\partial$・$\bar\partial$ の、開いた文の中の名前
pub(super) const HOLO: &str = "dolb";
pub(super) const ANTI: &str = "dolbbar";

/// 複素数の文字と、その実部・虚部の文字
const STEMS: [(&str, &str, &str); 3] = [("z", "x", "y"), ("w", "u", "v"), ("zeta", "xi", "eta")];

const BAR: &str = "bar_";

fn imaginary() -> Term {
    Term::Atom(Atom::I)
}

/// 文字 `z1` の実部・虚部の文字（`x1`, `y1`）
fn usual(letter: &str) -> Option<(String, String)> {
    let (stem, number) = letter.split_at(letter.trim_end_matches(|c: char| c.is_ascii_digit()).len());
    STEMS.iter().find(|s| s.0 == stem).map(|s| (format!("{}{number}", s.1), format!("{}{number}", s.2)))
}

/// 開いた行の記録
#[derive(Debug, Clone, Default)]
pub(super) struct Plane {
    /// 複素数と読んだ文字と、入れた式
    letters: BTreeMap<String, String>,
    /// 行で決めた実部・虚部の組 `z=s+it`
    pairs: Vec<(Coord, Coord)>,
    /// 複素の形式と読んだか
    pub open: bool,
    /// 行に $z$・$\bar z$・$\partial$ を書いているか（答えを $dz,d\bar z$ で見せる）
    written: bool,
    /// `i` があっても、x, y と並ぶので第 3 の座標と読んだ文字
    third: BTreeSet<String>,
    /// `|z|` があっても、複素数と決めるしるしが無いので、実の座標と読んだ文字
    size: BTreeSet<String>,
    /// 平面の範囲の上の積分の中身なので、z は複素数
    given: bool,
    /// 名前の行ごとの、右辺のしるし（1 度だけ調べる。漸化式 D(i,j)=D(i-1,j)+… のように自分に戻る行でも、枝分かれしない）
    known: BTreeMap<String, Signs>,
    /// 読めなかった理由
    trouble: Option<String>,
}

/// 曲がった座標で書いた複素数の文字（[`Book::curved`]）
struct Frame {
    of: [Coord; 2],
    /// $\partial z/\partial a$・$\partial z/\partial b$
    z: [String; 2],
    /// $\partial\bar z/\partial a$・$\partial\bar z/\partial b$
    bar: [String; 2],
}

/// 複素数の文字かを決める、文の中のしるし
#[derive(Debug, Clone, Default)]
struct Signs {
    /// 複素数の文字の候補
    letters: BTreeSet<String>,
    /// $\bar z$・$\partial$・`z=x+iy` の行がある
    sure: bool,
    i: bool,
    /// $|z|$ がある
    size: bool,
    /// 書いてある実の座標
    real: BTreeSet<String>,
}

impl Signs {
    fn join(&mut self, other: Signs) {
        self.letters.extend(other.letters);
        self.real.extend(other.real);
        self.sure |= other.sure;
        self.i |= other.i;
        self.size |= other.size;
    }

    /// 複素数の文字と、その実部・虚部の文字が並んでいるか
    fn beside(&self) -> bool {
        self.letters.iter().filter_map(|v| usual(v)).any(|(x, y)| self.real.contains(&x) || self.real.contains(&y))
    }
}

/// 字句 k から $\partial$（false）・$\bar\partial$（true）が始まるなら、その種類と、記号の終わり
fn symbol(t: &Text, k: usize) -> Option<(bool, usize)> {
    match t.tok(k)? {
        Tok::Sym('∂') => Some((false, k + 1)),
        Tok::Op(o) if o == "cl" && t.tok(k + 1) == Some(&Tok::LParen) && t.tok(k + 2) == Some(&Tok::Sym('∂')) && t.tok(k + 3) == Some(&Tok::RParen) => Some((true, k + 4)),
        _ => None,
    }
}

/// 行のどこかに $\bar\partial$ があるか
fn with_bar(t: &Text) -> bool {
    (0..t.toks.len()).any(|k| symbol(t, k).is_some_and(|s| s.0))
}

/// 記号の後ろの回数 `^(2)` と、その終わり
fn repeated(t: &Text, k: usize) -> (usize, usize) {
    if t.tok(k) != Some(&Tok::Caret) {
        return (1, k);
    }
    let end = if t.tok(k + 1) == Some(&Tok::LParen) { t.close(k + 1).map_or(k, |e| e + 1) } else { k + 2 };
    match t.slice(k + 1, end).trim_matches(['(', ')', ' ']).parse() {
        Ok(n) if (1..=8).contains(&n) => (n, end),
        _ => (1, k),
    }
}

/// `@diff(z)`・`@diff({bar_z},2)` の文字・回数・終わり
fn derivation(t: &Text, k: usize) -> Option<(String, usize, usize)> {
    if !matches!(t.tok(k), Some(Tok::Op(o)) if o == "diff") || t.tok(k + 1) != Some(&Tok::LParen) {
        return None;
    }
    let end = t.close(k + 1)?;
    let v = t.var(k + 2)?.to_string();
    let n = match (t.tok(k + 3)?, t.tok(k + 4)) {
        (Tok::RParen, _) => 1,
        (Tok::Comma, Some(Tok::Num(n))) if end == k + 5 && (1.0..=8.0).contains(n) => *n as usize,
        _ => return None,
    };
    Some((v, n, end + 1))
}

fn is_func(t: &Text, k: usize) -> bool {
    matches!(t.tok(k), Some(Tok::Func(_)))
}

impl Book<'_> {
    // ---- 複素数の文字か、実の座標か ----

    /// 複素数の文字の候補か
    pub(super) fn candidate(&self, v: &str) -> bool {
        usual(v).is_some() && !self.params.contains_key(v) && (self.sides(v).is_none() || self.plane_row(v).is_some())
    }

    /// 行 `z=x+iy` の右辺（虚数単位と、座標のある行だけ）
    fn plane_row(&self, v: &str) -> Option<String> {
        let (args, right) = self.sides(v).filter(|_| usual(v).is_some())?;
        let t = Text::read(right).filter(|_| args.is_empty())?;
        let moves = (0..t.toks.len()).any(|k| t.var(k).is_some_and(|w| w != v && self.sides(w).is_none() && !self.params.contains_key(w)));
        let own = (0..t.toks.len()).any(|k| t.var(k) == Some(v));
        (t.toks.iter().any(|t| t.tok == Tok::Const(Constant::I)) && moves && !own && t.toks.iter().all(|t| !matches!(t.tok, Tok::Rel(_) | Tok::Op(_)))).then(|| right.to_string())
    }

    /// 文字 `{bar_z1}` が $\bar z_1$ なら `z1`
    fn barred(&self, v: &str) -> Option<String> {
        let z = v.strip_prefix(BAR)?;
        (self.sides(v).is_none() && !self.params.contains_key(v) && self.candidate(z)).then(|| z.to_string())
    }

    fn signs(&self, t: &Text, a: usize, b: usize, depth: usize) -> Signs {
        let mut out = Signs::default();
        let mut k = a;
        while k < b {
            if let Some((bar, end)) = symbol(t, k) {
                let end = repeated(t, end).1;
                out.sure |= self.complex_operand(t, end, b, bar, depth);
                k = end;
                continue;
            }
            if let Some((v, _, end)) = derivation(t, k) {
                match self.barred(&v) {
                    Some(z) => {
                        out.sure = true;
                        out.letters.insert(z);
                    }
                    None if self.candidate(&v) => {
                        out.letters.insert(v);
                    }
                    None => {}
                }
                k = end;
                continue;
            }
            match &t.toks[k].tok {
                Tok::Const(Constant::I) => out.i = true,
                Tok::Func(Func::Abs) => out.size |= t.tok(k + 1) == Some(&Tok::LParen) && !self.signs(t, k + 2, t.close(k + 1).unwrap_or(k + 2).min(b), depth).letters.is_empty(),
                Tok::Func(Func::Conj | Func::Re | Func::Im | Func::Arg) if t.tok(k + 1) == Some(&Tok::LParen) => {
                    let end = t.close(k + 1).unwrap_or(k + 1).min(b);
                    let inner = self.signs(t, k + 1, end, depth);
                    out.sure |= !inner.letters.is_empty();
                    out.join(inner);
                    k = end;
                    continue;
                }
                Tok::Var(v) => {
                    if let Some(z) = self.barred(v) {
                        out.sure = true;
                        out.letters.insert(z);
                    } else if self.candidate(v) {
                        out.sure |= self.plane_row(v).is_some();
                        out.letters.insert(v.clone());
                    } else if let Some((args, right)) = self.sides(v).filter(|_| depth < DEEP) {
                        let known = self.plane.borrow().known.get(v).cloned();
                        let found = known.or_else(|| {
                            self.plane.borrow_mut().known.insert(v.clone(), Signs::default());
                            let r = Text::read(right)?;
                            let inner = self.signs(&r, 0, r.toks.len(), depth + 1);
                            self.plane.borrow_mut().known.insert(v.clone(), inner.clone());
                            Some(inner)
                        });
                        if let Some(mut inner) = found {
                            // 値を入れて呼んだ関数の引数の x, y は、行の座標でない
                            if t.tok(k + 1) == Some(&Tok::LParen) {
                                inner.real.retain(|x| !args.iter().any(|a| crate::views::unwritten(a) == *x));
                            }
                            if args.contains(&"i") {
                                inner.i = false;
                            }
                            out.join(inner);
                        }
                    } else if !self.params.contains_key(v) {
                        out.real.insert(v.clone());
                    }
                }
                _ => {}
            }
            k += 1;
        }
        out
    }

    /// 字句 k から始まるものが、$\partial$・$\bar\partial$ を働かせられる関数か形式か（集合の境界 $\partial D$ と見分ける）
    fn complex_operand(&self, t: &Text, k: usize, b: usize, bar: bool, depth: usize) -> bool {
        if k >= b || depth >= DEEP {
            return false;
        }
        if let Some((inner, end)) = symbol(t, k) {
            return self.complex_operand(t, repeated(t, end).1, b, bar || inner, depth + 1);
        }
        let inside = |from: usize, to: usize| {
            if (from..to).any(|j| t.var(j).is_some_and(|v| self.set_row(v))) {
                return false;
            }
            let set = (from..to).any(|j| matches!(t.toks[j].tok, Tok::Rel(_) | Tok::LMat | Tok::Str(_)) || matches!(t.toks[j].tok, Tok::Sym(c) if !matches!(c, '∧' | '∂')));
            let s = self.signs(t, from, to, depth + 1);
            let tuple = !t.outside(from, to, |j| t.toks[j].tok == Tok::Comma).is_empty();
            // x, y だけの式は、∂̄ のある行だけ（∂(x+1) は、集合の境界の書き間違いと見分けられない）
            // 行 z = re^{iθ} の r, θ だけの式は、∂ だけでも
            let turned = || STEMS.iter().any(|z| self.plane_row(z.0).is_some_and(|r| {
                let own = self.letters(&r, 0);
                !s.real.is_empty() && s.real.iter().all(|v| own.contains(&Coord::named(v)))
            }));
            !set && !tuple && (s.sure || !s.letters.is_empty() || bar && (s.i || s.real.iter().any(|v| self.coord(v).is_some())) || turned())
        };
        match &t.toks[k].tok {
            Tok::LParen => t.close(k).is_some_and(|e| e < b && inside(k + 1, e)),
            Tok::Func(_) => {
                let end = self.atom_end(t, k, b);
                if t.tok(k + 1) == Some(&Tok::LParen) && t.close(k + 1) == Some(end - 1) { inside(k + 2, end - 1) } else { inside(k + 1, end) }
            }
            Tok::Const(Constant::E) if t.tok(k + 1) == Some(&Tok::Caret) => inside(k + 1, self.atom_end(t, k, b)),
            Tok::Var(v) if v == "d" => self.complex_operand(t, k + 1, b, bar, depth + 1),
            Tok::Var(v) => {
                if self.candidate(v) || self.barred(v).is_some() {
                    return true;
                }
                match self.sides(v) {
                    Some((args, right)) => {
                        let args: Vec<String> = args.iter().map(|a| crate::views::unwritten(a)).collect();
                        let plane = |a: &String| usual(a).is_some() || self.coord(a).is_some();
                        let function = args.iter().all(plane) && (args.len() >= 2 || args.iter().any(|a| usual(a).is_some())) && self.map(v, 0).is_none_or(|m| m.comps.len() == 1);
                        !args.is_empty() && function || args.is_empty() && Text::read(right).is_some_and(|r| {
                            let s = self.signs(&r, 0, r.toks.len(), depth + 1);
                            !self.set_row(v) && (s.sure || !s.letters.is_empty() || s.real.iter().any(|v| self.coord(v).is_some()))
                        })
                    }
                    // 決めていない関数 f: $\bar\partial$ のある行だけ（$\partial f$ だけなら、劣微分などと見分けられない）
                    None => self.general(v) && (bar || with_bar(t)),
                }
            }
            _ => false,
        }
    }

    /// 行の $\partial$・$\bar\partial$ が、複素数の関数か形式に働いているか（$\partial\gamma$・$\partial M$ は鎖・集合の境界）
    pub(super) fn has_dolbeault(&self, t: &Text) -> bool {
        let n = t.toks.len();
        (0..n).any(|k| symbol(t, k).is_some_and(|(bar, end)| self.complex_operand(t, repeated(t, end).1, n, bar || with_bar(t), 0)))
    }

    /// 集合・組・行列を決めた名前か
    fn set_row(&self, v: &str) -> bool {
        self.sides(v).and_then(|(_, right)| Text::read(right)).is_some_and(|r| {
            r.toks.iter().any(|t| matches!(t.tok, Tok::Rel(_) | Tok::LMat | Tok::LBracket | Tok::Str(_)) || matches!(t.tok, Tok::Sym(c) if !matches!(c, '∧' | '∂'))) || r.split(0, r.toks.len(), &Tok::Comma).len() > 1 || self.map_row(&r)
        })
    }

    /// 組 `(1,2)` だけの右辺か
    fn map_row(&self, r: &Text) -> bool {
        let n = r.toks.len();
        r.tok(0) == Some(&Tok::LParen) && r.close(0) == Some(n - 1) && r.split(1, n - 1, &Tok::Comma).len() > 1
    }

    /// 決めていない関数の名前にする文字か
    fn general(&self, v: &str) -> bool {
        matches!(v, "f" | "g" | "h") && !self.params.contains_key(v) && self.sides(v).is_none()
    }

    // ---- 実の座標の文に開く ----

    /// 複素の形式の文を、実の座標の文に（複素の形式でなければ None）
    pub(super) fn opened(&self, text: &str) -> Option<String> {
        // 早い帰り道: しるしの字がどこにも無い
        let given = self.plane.borrow().given;
        let marked = |s: &str| given || s.contains("conj") || s.contains(BAR) || s.contains('∂') || s.contains('i') || s.contains("abs(z");
        if !(marked(text) || self.lines.iter().any(|l| l.contains('=') && marked(l))) || text.contains("@int") || text.contains("@lebint") {
            return None;
        }
        let t = Text::read(text)?;
        let n = t.toks.len();
        // z と、z を使う名前のどちらかが無ければ、当たらない
        if !(0..n).any(|k| t.var(k).is_some_and(|v| v == "d" || self.candidate(v) || v.starts_with(BAR) || self.sides(v).is_some()) || symbol(&t, k).is_some()) {
            return None;
        }
        // 集合の境界 ∂B のある行（i∈∂B）は、複素の形式の行でない
        let bar = with_bar(&t);
        let mut k = 0;
        while k < n {
            let Some((b, end)) = symbol(&t, k) else {
                k += 1;
                continue;
            };
            k = repeated(&t, end).1;
            if !self.complex_operand(&t, k, n, b || bar, 0) {
                return None;
            }
        }
        let mut sides = t.split(0, n, &Tok::Rel(crate::parser::Rel::Eq));
        sides.retain(|(a, b)| a < b);
        let each: Vec<Signs> = sides.iter().map(|(a, b)| self.signs(&t, *a, *b, 0)).collect();
        let mut all = Signs::default();
        each.iter().for_each(|s| all.join(s.clone()));
        let own = all.letters.iter().any(|v| self.plane_row(v).is_some());
        all.sure |= self.plane.borrow().given && !all.letters.is_empty();
        if !all.sure && (!all.i || all.letters.is_empty()) {
            if all.size && !each.iter().any(Signs::beside) {
                self.plane.borrow_mut().size.extend(all.letters);
            }
            return None;
        }
        if !all.sure && each.iter().any(Signs::beside) {
            self.plane.borrow_mut().third.extend(all.letters);
            return None;
        }
        // ∂̄(r²) のように、z を書いていない行でも、r, θ が行 z = re^{iθ} の座標なら、その z で
        if (0..n).any(|k| symbol(&t, k).is_some()) {
            for z in STEMS.iter().map(|s| s.0) {
                if let Some(right) = self.plane_row(z).filter(|r| self.pair(r).is_none()) {
                    if self.letters(&right, 0).iter().any(|c| all.real.contains(&c.name())) {
                        all.letters.insert(z.to_string());
                    }
                }
            }
        }
        let mut plane = Plane { open: true, written: own || !all.letters.is_empty() || all.sure, ..Default::default() };
        for v in &all.letters {
            let text = match self.plane_row(v) {
                Some(right) => {
                    plane.pairs.extend(self.pair(&right));
                    right
                }
                None => {
                    let (x, y) = usual(v)?;
                    if let Some(s) = [&x, &y].into_iter().find(|s| self.params.contains_key(*s)) {
                        let (z, s) = (crate::expand::screen_name(v), crate::expand::screen_name(s));
                        plane.trouble = Some(format!("{z} の実部・虚部の文字 {s} が、スライダーの名前と重なっています。{s} の名前を変えてください"));
                    }
                    [&x, &y].into_iter().for_each(|s| self.declare(s));
                    format!("{}+i {}", crate::views::written(&x), crate::views::written(&y))
                }
            };
            plane.letters.insert(v.clone(), text);
        }
        // 1 つの行の片側ずつを読んでも、決めたことは残す
        {
            let mut now = self.plane.borrow_mut();
            now.letters.extend(plane.letters);
            now.pairs.extend(plane.pairs);
            now.open = true;
            now.written |= plane.written;
            now.trouble = plane.trouble.or(now.trouble.take());
        }
        let mut coords: Vec<String> = Vec::new();
        for v in &all.letters {
            coords.extend(usual(v).map(|(x, y)| [x, y]).into_iter().flatten());
        }
        if coords.is_empty() {
            coords = vec!["x".into(), "y".into()];
        }
        match self.write(&t, 0, n, &BTreeMap::new(), &coords, 0) {
            Ok(s) => Some(s),
            Err(e) => {
                self.plane.borrow_mut().trouble = Some(e);
                None
            }
        }
    }

    /// 開くときに読めなかった理由
    pub(super) fn trouble(&self) -> Result<(), String> {
        self.plane.borrow().trouble.clone().map_or(Ok(()), Err)
    }

    /// `x+iy`・`s+t i` の形の式の、実部と虚部の座標
    fn pair(&self, right: &str) -> Option<(Coord, Coord)> {
        let t = Text::read(right)?;
        let mut names: Vec<String> = (0..t.toks.len()).filter_map(|k| t.var(k)).filter(|v| self.sides(v).is_none() && !self.params.contains_key(*v)).map(String::from).collect();
        names.sort();
        names.dedup();
        names.iter().for_each(|v| self.declare(v));
        let (term, a) = self.term(right).ok()?;
        let (re, im) = parts(&term, self)?;
        match (vanish::simple(&re, &a), vanish::simple(&im, &a)) {
            (Term::Sym(x), Term::Sym(y)) if x != y && names.len() == 2 => Some((Coord::named(&x), Coord::named(&y))),
            _ => None,
        }
    }

    /// 字句 a..b を、複素数の文字を `env`（関数の引数）か [`Plane::letters`] の式に替えて書く。`coords` は、決めていない関数の引数
    fn write(&self, t: &Text, a: usize, b: usize, env: &BTreeMap<String, String>, coords: &[String], depth: usize) -> Result<String, String> {
        if depth >= DEEP {
            return Err("定義が、自分自身を使っています".into());
        }
        let go = |a: usize, b: usize| self.write(t, a, b, env, coords, depth + 1);
        let mut out = String::new();
        let mut k = a;
        while k < b {
            // ∂・∂̄
            if let Some((bar, end)) = symbol(t, k) {
                let (n, end) = repeated(t, end);
                if self.complex_operand(t, end, b, bar || with_bar(t), 0) {
                    (0..n).for_each(|_| glue(&mut out, &format!("{{{}}}", if bar { ANTI } else { HOLO })));
                    k = end;
                    if symbol(t, k).is_none() && t.var(k) != Some("d") {
                        let to = self.atom_end(t, k, b);
                        glue(&mut out, &format!("({})", go(k, to)?));
                        k = to;
                    }
                    continue;
                }
                return Err("∂・∂̄ の右には、複素数の関数か微分形式を書いてください（例: ∂̄(z z̄)）".into());
            }
            // ∂f/∂z・∂f/∂z̄・∂f/∂x
            if let Some((v, n, end)) = derivation(t, k) {
                let bar = self.barred(&v);
                let z = bar.clone().or_else(|| Some(v.clone()).filter(|v| self.plane.borrow().letters.contains_key(v)));
                // 続けて書いた微分は、右から順に
                let to = self.derived_end(t, end, b);
                if to == end {
                    return Err("微分する関数を、∂/∂z の右に書いてください".into());
                }
                let first = self.atom_end(t, end, b);
                if z.is_some() && to > first && derivation(t, end).is_none() {
                    return Err("∂/∂z の後ろに式が並んでいて、どこまで微分するかが決まりません。∂/∂z(…) のように、微分する式を括弧でくくってください".into());
                }
                let mut f = go(end, to)?;
                for _ in 0..n {
                    f = match &z {
                        Some(z) => self.wirtinger(&f, z, bar.is_some())?,
                        None => {
                            let c = self.coord(&v).ok_or_else(|| format!("{} で微分できません", crate::expand::screen_name(&v)))?;
                            self.slopes(&f)?.into_iter().find(|s| s.0 == c).map_or_else(|| "0".to_string(), |s| s.1)
                        }
                    };
                }
                glue(&mut out, &format!("({f})"));
                k = to;
                continue;
            }
            // Δf: 座標ごとの 2 階の微分の和
            if matches!(t.tok(k), Some(Tok::Op(o)) if o == "lap") {
                let to = self.derived_end(t, k + 1, b);
                let f = go(k + 1, to)?;
                let mut sum = Vec::new();
                for (c, s) in self.slopes(&f)? {
                    sum.extend(self.slopes(&s)?.into_iter().filter(|p| p.0 == c).map(|p| format!("({})", p.1)));
                }
                glue(&mut out, &if sum.is_empty() { "(0)".to_string() } else { format!("({})", sum.join("+")) });
                k = to;
                continue;
            }
            if let Some(Tok::Op(o)) = t.tok(k).filter(|o| matches!(o, Tok::Op(o) if matches!(o.as_str(), "grad" | "div" | "rot" | "curl" | "pdiff" | "ddir" | "bdiff" | "fdiff" | "cdiff"))) {
                return Err(format!("複素数の文字のある形式の行では、{} はまだ計算できません（∂/∂x・∂/∂z・∂・∂̄・Δ で書いてください）", if o == "grad" { "∇" } else { o }));
            }
            // d|z|²・d log z: 関数の値に掛かる
            if t.var(k) == Some("d") && is_func(t, k + 1) && k + 1 < b {
                let to = self.atom_end(t, k + 1, b);
                glue(&mut out, &format!("d ({})", go(k + 1, to)?));
                k = to;
                continue;
            }
            let Some(v) = t.var(k) else {
                glue(&mut out, &t.slice(k, k + 1));
                k += 1;
                continue;
            };
            if let Some(e) = env.get(v) {
                glue(&mut out, &format!("({e})"));
                k += 1;
                continue;
            }
            if let Some(z) = self.barred(v) {
                let z = env.get(&z).cloned().or_else(|| self.plane.borrow().letters.get(&z).cloned()).unwrap_or(z);
                glue(&mut out, &format!("(conj({z}))"));
                k += 1;
                continue;
            }
            if let Some(e) = self.plane.borrow().letters.get(v) {
                glue(&mut out, &format!("({e})"));
                k += 1;
                continue;
            }
            let called = t.tok(k + 1) == Some(&Tok::LParen) && k + 1 < b;
            if self.general(v) {
                // f(z)・f(z, z̄)・f は、実の座標の関数
                let end = if called { t.close(k + 1).filter(|e| *e < b) } else { Some(k) }.ok_or("括弧が閉じていません")?;
                let known = |v: &str| self.candidate(v) || self.barred(v).is_some() || v == "conj" || coords.iter().any(|c| c == v);
                if called && !(k + 2..end).all(|j| t.tok(j) == Some(&Tok::Comma) || t.var(j).is_some_and(known)) {
                    glue(&mut out, &t.slice(k, k + 1));
                    k += 1;
                    continue;
                }
                glue(&mut out, &format!("{v}({})", coords.iter().map(|c| crate::views::written(c)).collect::<Vec<_>>().join(",")));
                k = end + 1;
                continue;
            }
            // 複素数の文字を使う名前の行は、右辺を開く
            if let Some((args, right)) = self.sides(v).filter(|(args, right)| {
                args.iter().any(|a| usual(&crate::views::unwritten(a)).is_some_and(|_| !self.params.contains_key(*a))) || Text::read(right).is_some_and(|r| {
                    let s = self.signs(&r, 0, r.toks.len(), 0);
                    s.sure || !s.letters.is_empty()
                })
            }) {
                if self.circular(v) {
                    let shown = crate::expand::screen_name(v);
                    return Err(format!("{shown} の定義が {shown} 自身を使っています"));
                }
                let primes = (k + 1..b).take_while(|j| t.toks[*j].tok == Tok::Prime).count();
                let mut end = k + 1 + primes;
                let mut inner: BTreeMap<String, String> = BTreeMap::new();
                if args.is_empty() {
                    if primes > 0 {
                        return Err(format!("{}′ の微分の文字が決まりません", crate::expand::screen_name(v)));
                    }
                } else if t.tok(end) == Some(&Tok::LParen) && end < b {
                    let close = t.close(end).filter(|e| *e < b).ok_or("括弧が閉じていません")?;
                    let given = t.split(end + 1, close, &Tok::Comma);
                    if given.len() != args.len() {
                        return Err(format!("{} の引数は {} 個です", crate::expand::screen_name(v), args.len()));
                    }
                    for (a, (p, q)) in args.iter().zip(given) {
                        inner.insert(crate::views::unwritten(a), go(p, q)?);
                    }
                    end = close + 1;
                } else {
                    for a in &args {
                        let name = crate::views::unwritten(a);
                        if let Some((x, y)) = usual(&name) {
                            let own = self.plane.borrow().letters.get(&name).cloned();
                            [&x, &y].into_iter().for_each(|s| self.declare(s));
                            inner.insert(name, own.unwrap_or_else(|| format!("{}+i {}", crate::views::written(&x), crate::views::written(&y))));
                        }
                    }
                }
                let right = if primes > 0 { self.primed(v, &args, right, primes)? } else { right.to_string() };
                let r = Text::read(&right).ok_or_else(|| format!("{} の行を読めません", crate::expand::screen_name(v)))?;
                glue(&mut out, &format!("({})", self.write(&r, 0, r.toks.len(), &inner, coords, depth + 1)?));
                k = end;
                continue;
            }
            glue(&mut out, &t.slice(k, k + 1));
            k += 1;
        }
        Ok(out.trim().to_string())
    }

    /// 正則な関数の微分 $f'(z)$ の右辺
    fn primed(&self, name: &str, args: &[&str], right: &str, n: usize) -> Result<String, String> {
        let shown = crate::expand::screen_name(name);
        let [a] = args else { return Err(format!("{shown}′ は、1 変数の関数だけです")) };
        let a = crate::views::unwritten(a);
        let (mut t, assume) = self.term(right)?;
        if conjugated(&t) {
            return Err(format!("{shown} は z̄・|z| を含むので、{shown}′(z) が決まりません（∂{shown}/∂z・∂{shown}/∂z̄ を使ってください）"));
        }
        for _ in 0..n {
            t = diff(&t, &a).map_err(|_| format!("{shown}′ を式のまま計算できません"))?;
        }
        engine_text(&vanish::simple(&t, &assume)).ok_or_else(|| format!("{shown}′ の式を書けません"))
    }

    /// 字句 k から始まる 1 つのもの（名前・呼び出し・括弧・関数の値。後ろの指数まで）の終わり
    fn atom_end(&self, t: &Text, k: usize, b: usize) -> usize {
        let closed = |k: usize| t.close(k).filter(|e| *e < b).map_or(b, |e| e + 1);
        let mut end = match t.tok(k) {
            Some(Tok::LParen) => closed(k),
            Some(Tok::Func(_)) => {
                let mut j = k + 1;
                if t.tok(j) == Some(&Tok::Caret) {
                    j = if t.tok(j + 1) == Some(&Tok::LParen) { closed(j + 1) } else { j + 2 };
                }
                if t.tok(j) == Some(&Tok::LParen) && j < b { closed(j) } else { (j + 1).min(b) }
            }
            Some(Tok::Var(v)) => {
                let j = (k + 1..b).find(|j| t.toks[*j].tok != Tok::Prime).unwrap_or(b);
                let function = self.general(v) || self.sides(v).is_some_and(|s| !s.0.is_empty());
                if function && t.tok(j) == Some(&Tok::LParen) && j < b { closed(j) } else { j }
            }
            _ => (k + 1).min(b),
        };
        if t.tok(end) == Some(&Tok::Caret) && end < b {
            end = if t.tok(end + 1) == Some(&Tok::LParen) { closed(end + 1) } else { (end + 2).min(b) };
        }
        end
    }

    /// `@diff(…)` の掛かる式の終わり: 積の終わりか、形式の始まり（`dz`・∧）の手前
    fn derived_end(&self, t: &Text, k: usize, b: usize) -> usize {
        let mut j = k;
        while j < b {
            match &t.toks[j].tok {
                Tok::Plus | Tok::Minus if j > k => return j,
                Tok::Rel(_) | Tok::Comma | Tok::RParen | Tok::Sym(_) => return j,
                Tok::Var(v) if v == "d" && self.sides("d").is_none() && !self.params.contains_key("d") && j > k => return j,
                Tok::LParen | Tok::LMat | Tok::LBracket => j = t.close(j).map_or(b, |e| e + 1),
                _ => j += 1,
            }
        }
        b
    }

    // ---- 微分 ----

    /// 係数の文の、座標ごとの偏微分（0 のものは除く）。$\bar{\ }$・$|\ |$・Re・Im があっても計算する
    fn slopes(&self, c: &str) -> Result<Vec<(Coord, String)>, String> {
        self.survey(c);
        if let Some(s) = self.jet_slopes(c)? {
            return Ok(s);
        }
        let (t, a) = self.term(c).map_err(|e| format!("式 {c} を式のまま計算できません（{e}）"))?;
        let mut out = Vec::new();
        for k in self.letters(c, 0) {
            let d = vanish::simple(&slope(&t, &k.name())?, &a);
            if !d.is_zero() {
                out.push((k, engine_text(&d).ok_or("偏微分の式を書けません")?));
            }
        }
        Ok(out)
    }

    /// 係数に $\bar{\ }$・$|\ |$ などと $i$ が一緒にあるとき（今までの `@diff` では微分できない）の偏微分
    pub(super) fn complex_slopes(&self, c: &str) -> Result<Option<Vec<(Coord, String)>>, String> {
        let (mut i, mut other) = (false, false);
        self.kinds(c, &mut BTreeSet::new(), &mut i, &mut other);
        if i && other { self.slopes(c).map(Some) } else { Ok(None) }
    }

    /// 文と、文が使う名前の行に、$i$・正則でない関数があるか
    fn kinds(&self, c: &str, seen: &mut BTreeSet<String>, i: &mut bool, other: &mut bool) {
        let Some(t) = Text::read(c) else { return };
        for x in &t.toks {
            match &x.tok {
                Tok::Const(Constant::I) => *i = true,
                Tok::Func(Func::Conj | Func::Abs | Func::Re | Func::Im | Func::Arg) => *other = true,
                Tok::Var(v) => {
                    if let Some((_, right)) = self.sides(v).filter(|_| seen.insert(v.clone())) {
                        self.kinds(right, seen, i, other);
                    }
                }
                _ => {}
            }
        }
    }

    /// $\frac{\partial f}{\partial z}$（`bar` なら $\frac{\partial f}{\partial\bar z}$）の文
    fn wirtinger(&self, f: &str, z: &str, bar: bool) -> Result<String, String> {
        let (x, y) = self.axes_of(z)?;
        let all = self.slopes(f)?;
        let of = |c: &Coord| all.iter().find(|s| s.0 == *c).map_or("0", |s| s.1.as_str());
        Ok(format!("1/2*(({}){}i*({}))", of(&x), if bar { "+" } else { "-" }, of(&y)))
    }

    /// 複素数の文字の、実部・虚部の座標
    fn axes_of(&self, z: &str) -> Result<(Coord, Coord), String> {
        match self.plane_row(z) {
            Some(right) => self.pair(&right).ok_or_else(|| format!("∂・∂̄ は、{0} = x + iy の形の行（実部と虚部が座標 1 つずつ）で計算します", crate::expand::screen_name(z))),
            None => usual(z).map(|(x, y)| (Coord::named(&x), Coord::named(&y))).ok_or_else(|| "複素数の文字を読めません".into()),
        }
    }

    /// 座標の、実部・虚部の組
    fn partner(&self, c: &Coord) -> Option<(Coord, Coord)> {
        let own = self.plane.borrow().pairs.iter().find(|p| p.0 == *c || p.1 == *c).cloned();
        own.or_else(|| {
            let name = c.name();
            let (stem, number) = name.split_at(name.trim_end_matches(|c: char| c.is_ascii_digit()).len());
            let s = STEMS.iter().find(|s| s.1 == stem || s.2 == stem)?;
            Some((Coord::named(&format!("{}{number}", s.1)), Coord::named(&format!("{}{number}", s.2))))
        })
    }

    /// 座標 `used` を含む、複素数ごとの実部・虚部の並び（複素の形式の行だけ）
    pub(super) fn paired(&self, used: &BTreeSet<Coord>) -> Option<Vec<Coord>> {
        if !self.plane.borrow().open && !self.plane.borrow().given {
            return None;
        }
        let mut pairs: BTreeSet<(Coord, Coord)> = BTreeSet::new();
        for c in used {
            pairs.insert(self.partner(c)?);
        }
        Some(pairs.into_iter().flat_map(|(x, y)| [x, y]).collect())
    }

    /// 形式に出る座標の、実部・虚部の組すべて
    fn planes(&self, f: &Form) -> Result<Vec<(Coord, Coord)>, String> {
        let mut out: Vec<(Coord, Coord)> = Vec::new();
        for c in self.used(f) {
            let p = self.partner(&c).ok_or_else(|| format!("座標 {} は、どの複素数の実部・虚部か決まりません（z = x + iy の形の行を足してください）", crate::expand::screen_name(&c.name())))?;
            if !out.contains(&p) {
                out.push(p);
            }
        }
        Ok(out)
    }

    /// 行 $z=re^{i\theta}$ のように、実部と虚部が座標 1 つずつでない複素数の文字: 2 つの座標と、$z,\bar z$ のそれぞれでの偏微分の文
    fn curved(&self) -> Result<Vec<Frame>, String> {
        let letters: Vec<String> = self.plane.borrow().letters.keys().cloned().collect();
        let mut out = Vec::new();
        for z in letters {
            let Some(right) = self.plane_row(&z).filter(|r| self.pair(r).is_none()) else { continue };
            let own: Vec<Coord> = self.letters(&right, 0).into_iter().collect();
            let [a, b] = &own[..] else { continue };
            // e^{iθ} は cos θ + i sin θ に開いて、係数を θ の sin・cos の式にそろえる
            let right = self.two_parts(&right).map_or(right.clone(), |(x, y)| format!("({x})+i*({y})"));
            let slopes = |text: &str| -> Result<[String; 2], String> {
                let all = self.slopes(text)?;
                let of = |c: &Coord| all.iter().find(|s| s.0 == *c).map_or("0".to_string(), |s| s.1.clone());
                Ok([of(a), of(b)])
            };
            out.push(Frame { of: [a.clone(), b.clone()], z: slopes(&right)?, bar: slopes(&format!("conj({right})"))? });
        }
        Ok(out)
    }

    /// 曲がった座標のある $\partial\alpha$・$\bar\partial\alpha$: $dr,d\theta$ を $dz,d\bar z$ に直してから係数を微分し、$dr,d\theta$ に戻す
    fn dolbeault_curved(&self, f: &Form, bar: bool, frames: &[Frame]) -> Result<Form, String> {
        let mark = |k: usize| [Coord::named(&format!("holo{k}")), Coord::named(&format!("anti{k}"))];
        let frame = |c: &Coord| frames.iter().position(|p| p.of.contains(c));
        // dr = (z̄_θ dz − z_θ dz̄)/D、dθ = (−z̄_r dz + z_r dz̄)/D、D = z_r z̄_θ − z_θ z̄_r
        let det = |p: &Frame| format!("(({})*({})-({})*({}))", p.z[0], p.bar[1], p.z[1], p.bar[0]);
        let mut to: BTreeMap<Coord, BTreeMap<Coord, String>> = BTreeMap::new();
        let mut from: BTreeMap<Coord, BTreeMap<Coord, String>> = BTreeMap::new();
        for (k, p) in frames.iter().enumerate() {
            let ([z, w], d) = (mark(k), det(p));
            to.insert(p.of[0].clone(), BTreeMap::from([(z.clone(), format!("({})/{d}", p.bar[1])), (w.clone(), format!("-({})/{d}", p.z[1]))]));
            to.insert(p.of[1].clone(), BTreeMap::from([(z.clone(), format!("-({})/{d}", p.bar[0])), (w.clone(), format!("({})/{d}", p.z[0]))]));
            for (c, s) in [(z, &p.z), (w, &p.bar)] {
                from.insert(c, BTreeMap::from([(p.of[0].clone(), s[0].clone()), (p.of[1].clone(), s[1].clone())]));
            }
        }
        let own = f.coords();
        let plain: BTreeSet<Coord> = own.iter().filter(|c| frame(c).is_none()).cloned().collect();
        let marks: BTreeSet<Coord> = (0..frames.len()).flat_map(mark).collect();
        let same = |c: &Coord| (c.clone(), BTreeMap::from([(c.clone(), "1".to_string())]));
        to.extend(plain.iter().map(same));
        let basis = |more: &BTreeSet<Coord>| plain.iter().chain(more).cloned().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        let moved = self.tidy(f.pulled(&to, &basis(&marks))?);
        let mut out = Form { degree: f.degree + 1, mixed: f.mixed, ..Default::default() };
        for (key, c) in &moved.terms {
            let slopes = self.slopes(c)?;
            let of = |c: &Coord| slopes.iter().find(|s| s.0 == *c).map_or("0", |s| s.1.as_str());
            for (k, p) in frames.iter().enumerate() {
                let (a, b) = (of(&p.of[0]), of(&p.of[1]));
                let [z, w] = mark(k);
                let (value, by) = if bar { (format!("(({b})*({})-({a})*({}))/{}", p.z[0], p.z[1], det(p)), w) } else { (format!("(({a})*({})-({b})*({}))/{}", p.bar[1], p.bar[0], det(p)), z) };
                let mut one = Form { degree: f.degree, mixed: f.mixed, ..Default::default() };
                one.put(key.clone(), value);
                out = out.plus(Form::single(by).wedge(&one)?)?;
            }
            // ふつうの組 z₂ = x₂ + iy₂ の分
            let rest: BTreeSet<Coord> = slopes.iter().map(|s| s.0.clone()).filter(|c| frame(c).is_none()).collect();
            let all = Form { degree: 1, terms: rest.into_iter().map(|c| (vec![c], "1".to_string())).collect_tree(), ..Default::default() };
            for (x, y) in self.planes(&all)? {
                let mut one = Form { degree: f.degree, mixed: f.mixed, ..Default::default() };
                one.put(key.clone(), format!("1/2*(({}){}i*({}))", of(&x), if bar { "+" } else { "-" }, of(&y)));
                let mut dz = Form::single(x);
                dz.put(vec![y], if bar { "-i".into() } else { "i".into() });
                out = out.plus(dz.wedge(&one)?)?;
            }
        }
        let left: BTreeSet<Coord> = out.coords();
        from.extend(left.iter().filter(|c| !marks.contains(c)).map(same));
        let names: BTreeSet<Coord> = left.iter().filter(|c| !marks.contains(c)).cloned().chain(frames.iter().flat_map(|p| p.of.clone())).collect();
        Ok(self.tidy(out.pulled(&from, &names.into_iter().collect::<Vec<_>>())?))
    }

    /// $\partial\alpha$（`bar` なら $\bar\partial\alpha$）
    pub(super) fn dolbeault(&self, f: &Form, bar: bool) -> Result<Form, String> {
        if f.tensor {
            return Err("⊗ でできた式に、∂・∂̄ は使えません（∧ で書いた微分形式に使ってください）".into());
        }
        let used = self.used(f);
        let frames: Vec<Frame> = self.curved()?.into_iter().filter(|p| p.of.iter().any(|c| used.contains(c))).collect();
        if !frames.is_empty() {
            return self.dolbeault_curved(f, bar, &frames);
        }
        // 決めていない関数の入った係数は、使う座標が文字に出ないので、偏微分から集める
        let mut slopes: Vec<(&Vec<Coord>, Vec<(Coord, String)>)> = Vec::new();
        for (key, c) in &f.terms {
            slopes.push((key, self.slopes(c)?));
        }
        let moving: BTreeSet<Coord> = slopes.iter().flat_map(|s| s.1.iter().map(|p| p.0.clone())).collect();
        let mut out = Form { degree: f.degree + 1, mixed: f.mixed, ..Default::default() };
        let all = Form { degree: 1, terms: moving.into_iter().map(|c| (vec![c], "1".to_string())).collect_tree(), ..Default::default() };
        for (x, y) in self.planes(&all)? {
            // ½(∂_x ∓ i∂_y)α
            let mut part = Form { degree: f.degree, mixed: f.mixed, ..Default::default() };
            for (key, s) in &slopes {
                let of = |c: &Coord| s.iter().find(|p| p.0 == *c).map(|p| p.1.as_str());
                let (a, b) = (of(&x), of(&y));
                if a.is_some() || b.is_some() {
                    part.put((*key).clone(), format!("1/2*(({}){}i*({}))", a.unwrap_or("0"), if bar { "+" } else { "-" }, b.unwrap_or("0")));
                }
            }
            let mut dz = Form::single(x);
            dz.put(vec![y], if bar { "-i".into() } else { "i".into() });
            out = out.plus(dz.wedge(&part)?)?;
        }
        Ok(out)
    }

    /// 形式の共役・実部・虚部（座標の $dx_k$ は実数なので、係数だけ）
    pub(super) fn part_of(&self, f: &Form, what: Func) -> Form {
        let name = match what {
            Func::Re => "Re",
            Func::Im => "Im",
            _ => "conj",
        };
        Form { terms: f.terms.iter().map(|(k, c)| (k.clone(), format!("{name}({c})"))).collect_tree(), ..f.clone() }
    }

    /// $\frac{\partial f}{\partial\bar z}$ のある、形式でない行（値だけなら右辺は None）。関数を決める行 `g(z)=…` は、関数の行のまま
    pub(crate) fn wirtinger_row(&self, text: &str) -> Option<(String, Option<String>)> {
        if !text.contains("@diff") {
            return None;
        }
        let t = Text::read(text)?;
        let n = t.toks.len();
        let by: Vec<String> = (0..n).filter_map(|k| derivation(&t, k)).map(|d| d.0).collect();
        // ∂f/∂z だけなら、z̄ などのしるしがあるか、∂f/∂x・∂f/∂y と並ぶとき（正則な f の微分の行は、今までの道）
        let bar = by.iter().any(|v| self.barred(v).is_some());
        let real = by.iter().any(|v| self.coord(v).is_some_and(|c| c.name() != "z" && c.name() != "w"));
        if !bar && !(by.iter().any(|v| self.candidate(v)) && (real || self.signs(&t, 0, n, 0).sure)) {
            return None;
        }
        let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)));
        let open = self.opened(text)?;
        let o = Text::read(&open)?;
        match cuts[..] {
            [] => Some((open, None)),
            [k] if t.toks[k].tok == Tok::Rel(crate::parser::Rel::Eq) && k > 0 && k + 1 < n => {
                let defines = t.var(0).and_then(|v| self.sides(v)).is_some_and(|(_, right)| right == t.slice(k + 1, n));
                let [cut] = o.outside(0, o.toks.len(), |k| matches!(o.toks[k].tok, Tok::Rel(_)))[..] else { return None };
                (!defines).then(|| (o.slice(0, cut), Some(o.slice(cut + 1, o.toks.len()))))
            }
            _ => None,
        }
    }

    // ---- 積分の範囲 ----

    /// 積分 $\oint_{\partial D}f\,dz$（`{d_z}` の印）と、$z$ で書いた範囲 $\{z:|z|\le2\}$ を、平面の範囲と `{form}` の印に（変わらなければ None）。
    /// 経路の道（[`crate::contour`]）が読める範囲 $|z|=r$・$\gamma(t)$ の `{d_z}` は、そのまま
    pub(super) fn planar(&self, head: &str, body: &str) -> Result<Option<(String, String)>, String> {
        let Some((region, marks)) = head.rsplit_once(';') else { return Ok(None) };
        let marks: Vec<&str> = marks.split(',').map(str::trim).collect();
        let letter = marks.iter().find_map(|m| m.strip_prefix("{d_")?.strip_suffix('}')).map(crate::views::unwritten).filter(|v| self.candidate(v));
        let form = marks.contains(&"{form}");
        if !form && letter.is_none() {
            return Ok(None);
        }
        let region = region.trim();
        // 点が複素数の組 (z₁, z₂) の範囲は、中身が複素数の形式のときだけ
        let several = |p: &str| self.complex_tuple(p, body);
        let single = |p: &str| Some(p.trim().trim_matches(['(', ')']).trim().to_string()).filter(|v| self.candidate(v));
        let parts: Vec<String> = crate::views::split_args(region).unwrap_or_default().into_iter().map(|a| a.text).collect();
        let next = match parts.as_slice() {
            // 等式で決めた複素平面の曲線の名前 C = {w ∈ ℂ | |w| = 1} の上の f dz は、複素積分の道が条件のまま読む（別の経路の文字が中身にあってもよい）
            [name] if !form && self.sides(&crate::views::unwritten(name)).is_some_and(|(_, right)| right.contains("∈ℂ)") && right.contains('=')) => return Ok(None),
            // 名前だけの範囲 C
            [name] => match self.plane_set(name, body, 0)? {
                Some((point, set, _)) if !form || self.sides(&crate::views::unwritten(name)).is_some() => member(&point, &set),
                _ => return Ok(None),
            },
            [point, conds @ ..] if single(point).is_some() => {
                if !form {
                    return Ok(None);
                }
                let v = single(point).unwrap_or_default();
                let (point, conds) = self.plane_conditions(&[v], conds)?;
                format!("{point},{}", conds.join(","))
            }
            [point, conds @ ..] if form && several(point).is_some() && !conds.iter().any(|c| c.contains('∈')) => {
                let (point, conds) = self.plane_conditions(&several(point).unwrap_or_default(), conds)?;
                format!("{point},{}", conds.join(","))
            }
            [point, cond] => {
                let plain = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
                let Some(set) = plain(cond).strip_prefix(&format!("{}∈", plain(point))).map(String::from) else { return Ok(None) };
                // 範囲が平面なら、中身の z は複素数（写像 γ(t) は、値が複素数のとき）
                let found = self.plane_set(&set, body, 0)?;
                let name = crate::views::unwritten(&set);
                let path = self.map(&name, 0).is_some_and(|m| matches!(&m.comps[..], [c] if m.args.len() == 1 && self.two_parts(c).is_some()));
                // 点を実の座標 (z, w) で書いた集合の上の dz∧dw は、実の形式
                let real = found.as_ref().is_some_and(|(p, _, changed)| !changed && Text::read(p).is_some_and(|t| (0..t.toks.len()).any(|k| t.var(k).is_some_and(|v| self.candidate(v)))));
                if found.is_some() && !real || path {
                    self.plane.borrow_mut().given = true;
                }
                match found {
                    Some((point, set, changed)) if changed || !form => member(&point, &set),
                    _ => return Ok(None),
                }
            }
            _ => return Ok(None),
        };
        let rev = if marks.contains(&"{rev}") { ",{rev}" } else { "" };
        let body = match letter.filter(|_| !form) {
            Some(v) => format!("({body}) d {}", crate::views::written(&v)),
            None => body.to_string(),
        };
        // z だけの被積分関数も、範囲が平面なので複素数
        self.plane.borrow_mut().given = true;
        Ok(Some((format!("{next}; {{form}}{rev}"), body)))
    }

    /// 平面の集合 `D`・`∂(D)`・`⦃z∣…⦄` の、点の文と、点を `(x,y)` で書いた集合の文。書き直したかも。平面の集合でなければ None
    fn plane_set(&self, set: &str, body: &str, depth: usize) -> Result<Option<(String, String, bool)>, String> {
        let set = set.trim();
        if depth >= DEEP {
            return Ok(None);
        }
        if let Some(inner) = set.strip_prefix('∂') {
            let inner = inner.trim().strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(inner);
            return Ok(self.plane_set(inner, body, depth + 1)?.map(|(p, s, c)| (p, format!("∂({s})"), c)));
        }
        if let Some(inner) = set.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')) {
            let Some(parts) = crate::views::split_outside(inner, '∣') else { return Ok(None) };
            let [point, conds] = &parts[..] else { return Ok(None) };
            let point = point.text.trim();
            let letters = if self.candidate(point) { Some(vec![point.to_string()]) } else { self.complex_tuple(point, body) };
            if let Some(letters) = letters {
                let conds: Vec<String> = crate::views::split_args(&conds.text).unwrap_or_default().into_iter().map(|c| c.text).collect();
                let (point, conds) = self.plane_conditions(&letters, &conds)?;
                return Ok(Some((point.clone(), format!("⦃{point}∣{}⦄", conds.join(",")), true)));
            }
            // 点を x + iy と書いた集合 ⦃x+iy∣0≤x≤1, 0≤y≤1⦄
            if let Some((a, b)) = rectangular(point) {
                let known = self.coord(a).is_some() && self.coord(b).is_some();
                let (x, y) = if known { (a, b) } else { ("x", "y") };
                let conds = match known {
                    true => conds.text.trim().to_string(),
                    false => {
                        let put = BTreeMap::from([(a.to_string(), x.to_string()), (b.to_string(), y.to_string())]);
                        let t = Text::read(&conds.text).ok_or("範囲の条件を読めません")?;
                        self.write(&t, 0, t.toks.len(), &put, &[], 0)?
                    }
                };
                return Ok(Some((format!("({x},{y})"), format!("⦃({x},{y})∣{conds}⦄"), true)));
            }
            let t = Text::read(point);
            let pair = t.is_some_and(|t| t.toks.len() == 5 && t.tok(0) == Some(&Tok::LParen) && t.tok(2) == Some(&Tok::Comma) && t.var(1).is_some_and(|v| self.coord(v).is_some()) && t.var(3).is_some_and(|v| self.coord(v).is_some()));
            return Ok(pair.then(|| (point.replace(' ', ""), set.to_string(), false)));
        }
        let name = crate::views::unwritten(set);
        let Some((args, right)) = self.sides(&name).filter(|_| crate::views::written(&name) == set) else { return Ok(None) };
        if !args.is_empty() {
            return Ok(None);
        }
        // 変わらない集合は、名前のまま
        Ok(self.plane_set(right, body, depth + 1)?.map(|(p, s, c)| if c { (p, s, c) } else { (p, set.to_string(), c) }))
    }

    /// 点 `(z_1,z_2)` が複素数の文字の組か。(z, w) は実の座標のことも多いので、中身 `body` が複素の形式のときだけ
    fn complex_tuple(&self, point: &str, body: &str) -> Option<Vec<String>> {
        let inner = point.trim().strip_prefix('(')?.strip_suffix(')')?;
        let letters: Vec<String> = crate::views::split_args(inner)?.into_iter().map(|a| crate::views::unwritten(a.text.trim())).collect();
        if letters.len() < 2 || !letters.iter().all(|v| self.candidate(v)) {
            return None;
        }
        let t = Text::read(body)?;
        let s = self.signs(&t, 0, t.toks.len(), 0);
        (s.sure || s.i && s.real.is_empty()).then_some(letters)
    }

    /// 複素数の文字 `letters` の条件を、実部・虚部の座標の条件に。$|w|\le r$ は $u^2+v^2\le r^2$。点の並び（向き）は $x_1,y_1,x_2,y_2$ の順
    fn plane_conditions(&self, letters: &[String], conds: &[String]) -> Result<(String, Vec<String>), String> {
        let mut put = BTreeMap::new();
        let mut point = Vec::new();
        for v in letters {
            let (x, y) = self.axes_of(v)?;
            [&x, &y].into_iter().for_each(|c| self.declare(&c.name()));
            put.insert(v.clone(), format!("{}+i {}", x.written(), y.written()));
            point.extend([x.written(), y.written()]);
        }
        let mut out = Vec::new();
        let whole = |c: &String| {
            let c: String = c.chars().filter(|c| !matches!(c, ' ' | '(' | ')')).collect();
            letters.iter().any(|v| c == format!("{v}∈ℂ")) || c.strip_prefix(&letters.join(",")).is_some_and(|r| r.starts_with("∈ℂ"))
        };
        for c in conds.iter().flat_map(|c| super::integral::conjuncts(c)).filter(|c| !whole(c)) {
            let c = &c;
            let t = Text::read(c).ok_or("範囲の条件を読めません")?;
            let n = t.toks.len();
            let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)));
            if cuts.is_empty() || t.toks.iter().any(|t| matches!(t.tok, Tok::Sym(_) | Tok::Op(_))) {
                return Err(format!("範囲の条件 {c} を、x, y の条件に直せません（|z| ≤ 2・Re z > 0 のように、大小で書いてください）"));
            }
            let mut sides = Vec::new();
            let mut from = 0;
            for cut in cuts.iter().copied().chain([n]) {
                let absolute = t.tok(from) == Some(&Tok::Func(Func::Abs)) && t.close(from + 1) == Some(cut - 1);
                let text = self.write(&t, from, cut, &put, &[], 0)?;
                let (term, a) = self.term(&text)?;
                let Some((re, im)) = self.real_and_imaginary(&term, &a) else { return Err(format!("範囲の条件 {c} を、x, y の条件に直せません")) };
                sides.push((absolute, re, im));
                from = cut + 1;
            }
            // 両辺が 0 以上の数か |w| なら、2 乗して比べる
            let number = |t: &Term| {
                let text = engine_text(t)?;
                crate::equation::eval_constant_with(&text, self.params).ok().map(|v| v.0)
            };
            let squared = sides.iter().any(|s| s.0) && sides.iter().all(|s| s.0 || number(&s.1).is_some_and(|v| v >= 0.0));
            if !squared && sides.iter().any(|s| !s.2.is_zero()) && cuts.iter().any(|k| t.toks[*k].tok != Tok::Rel(crate::parser::Rel::Eq)) {
                return Err(format!("範囲の条件 {c} の両辺は、実数にしてください"));
            }
            let side = |s: &(bool, Term, Term)| engine_text(&if squared { vanish::simple(&pow(s.1.clone(), Term::int(2)), &Assumptions::default()) } else { s.1.clone() }).ok_or_else(|| "範囲の条件の式を書けません".to_string());
            let mut text = side(&sides[0])?;
            for (k, s) in cuts.iter().zip(&sides[1..]) {
                text.push_str(&format!("{}{}", t.slice(*k, *k + 1), side(s)?));
            }
            out.push(text);
            if !squared && sides.iter().any(|s| !s.2.is_zero()) {
                let im = sides.iter().map(|s| engine_text(&s.2)).collect::<Option<Vec<_>>>().ok_or("範囲の条件の式を書けません")?;
                out.push(im.join("="));
            }
        }
        Ok((format!("({})", point.join(",")), out))
    }

    /// 複素数の経路 $\gamma(t)=2e^{it}$ の、実部と虚部の式（実数の式なら None）
    pub(super) fn two_parts(&self, c: &str) -> Option<(String, String)> {
        let (t, a) = self.term(c).ok().filter(|p| has_i(&p.0))?;
        let (re, im) = self.real_and_imaginary(&t, &a)?;
        Some((engine_text(&re)?, engine_text(&im)?))
    }

    // ---- 答え ----

    /// 複素の形式の行か
    pub(crate) fn is_complex(&self) -> bool {
        self.plane.borrow().open
    }

    /// 複素数か、第 3 の座標か、どちらに読んだかの説明
    pub(crate) fn reading(&self) -> Option<String> {
        let p = self.plane.borrow();
        let screen = crate::expand::screen_name;
        if p.open {
            let list: Vec<String> = p.letters.iter().map(|(v, e)| format!("{} = {}", screen(v), e.replace("{xi}", "ξ").replace("{eta}", "η").replace("i ", "i"))).collect();
            return (!list.is_empty()).then(|| format!("{} の複素数と読みました", list.join("、")));
        }
        if !p.size.is_empty() {
            let v = p.size.iter().map(|v| screen(v)).collect::<Vec<_>>().join(", ");
            return Some(format!("{v} は実の座標と読みました（複素数なら z = x + iy の行を足してください）"));
        }
        (!p.third.is_empty()).then(|| {
            let v = p.third.iter().map(|v| screen(v)).collect::<Vec<_>>().join(", ");
            format!("{v} は、x, y と並ぶ実の座標と読みました（複素数なら z = x + iy の行を足してください）")
        })
    }

    /// 係数を「実部 + i 虚部」にして、それぞれ簡約した式。実部・虚部に分けられなければ None
    pub(crate) fn real_and_imaginary(&self, t: &Term, a: &Assumptions) -> Option<(Term, Term)> {
        let (re, im) = parts(t, self)?;
        // cos²θ + sin²θ の残る式は、標準形のほうが短ければそちらに
        let short = |t: Term| super::normal::polynomial(&t).filter(|p| p.size() < t.size()).unwrap_or(t);
        Some((short(vanish::simple(&re, a)), short(vanish::simple(&im, a))))
    }

    /// $dx,dy$ の係数の形式を、$dz,d\bar z$ の形式に。複素数の文字の無い行なら None
    pub(crate) fn in_z(&self, f: &Form) -> Option<Vec<(Vec<Coord>, Term)>> {
        if !self.plane.borrow().written || f.tensor {
            return None;
        }
        let planes = self.planes(f).ok()?;
        let mut names: Vec<(Coord, Coord, String)> = Vec::new();
        for (x, y) in planes {
            let own = self.plane.borrow().letters.keys().find(|v| self.axes_of(v).ok().as_ref() == Some(&(x.clone(), y.clone()))).cloned();
            let z = own.or_else(|| {
                let name = x.name();
                let (stem, number) = name.split_at(name.trim_end_matches(|c: char| c.is_ascii_digit()).len());
                STEMS.iter().find(|s| s.1 == stem).map(|s| format!("{}{number}", s.0))
            })?;
            names.push((x, y, z));
        }
        // dx = (dz + dz̄)/2, dy = (dz − dz̄)/(2i)
        let mut slopes: BTreeMap<Coord, BTreeMap<Coord, String>> = BTreeMap::new();
        let mut basis: BTreeSet<Coord> = BTreeSet::new();
        for (x, y, z) in &names {
            let (z, bar) = (Coord::named(z), Coord::named(&format!("{BAR}{z}")));
            slopes.insert(x.clone(), BTreeMap::from([(z.clone(), "1/2".into()), (bar.clone(), "1/2".into())]));
            slopes.insert(y.clone(), BTreeMap::from([(z.clone(), "-i/2".into()), (bar.clone(), "i/2".into())]));
            basis.extend([z, bar]);
        }
        let moved = f.pulled(&slopes, &basis.into_iter().collect::<Vec<_>>()).ok()?;
        let put: Vec<(String, Term)> = names
            .iter()
            .flat_map(|(x, y, z)| {
                let (z, b, half) = (Term::Sym(z.clone()), Term::Sym(format!("{BAR}{z}")), Term::rat(1, 2));
                [(x.name(), mul(vec![half.clone(), add(vec![z.clone(), b.clone()])])), (y.name(), mul(vec![neg(half), imaginary(), sub(z, b)]))]
            })
            .collect();
        let lettered = !self.plane.borrow().letters.is_empty();
        let mut out = Vec::new();
        for (key, c) in &moved.terms {
            let (t, a) = self.term(c).ok()?;
            // z を書いていない行（f(x,y) の ∂f）の係数は、x, y のまま
            if !lettered {
                let (re, im) = self.real_and_imaginary(&t, &a)?;
                let t = add(vec![re, mul(vec![imaginary(), im])]);
                if !t.is_zero() {
                    out.push((key.clone(), t));
                }
                continue;
            }
            let mut t = turned(&t, self, false)?;
            for (v, e) in &put {
                t = subst_checked(&t, v, e).ok()?;
            }
            let t = vanish::simple(&t, &Assumptions::default());
            if !t.is_zero() {
                out.push((key.clone(), t));
            }
        }
        Some(out)
    }

    /// 複素の係数の形式の、実部と虚部の形式。係数がどれも実数なら None
    pub(super) fn halves(&self, f: &Form) -> Result<Option<(Form, Form)>, String> {
        let hint = |c: &String| Text::read(c).is_some_and(|t| t.toks.iter().any(|t| matches!(t.tok, Tok::Const(Constant::I) | Tok::Func(Func::Conj | Func::Re | Func::Im | Func::Arg)) || matches!(&t.tok, Tok::Var(v) if self.sides(v).is_some() || self.params.get(v).is_some_and(|c| c.im != 0.0))));
        if !f.terms.values().any(hint) {
            return Ok(None);
        }
        let (mut re, mut im) = (Form { terms: BTreeMap::new(), ..f.clone() }, Form { terms: BTreeMap::new(), ..f.clone() });
        let mut mixed = false;
        for (key, c) in &f.terms {
            let Ok((t, a)) = self.term(c) else { return Ok(None) };
            let Some((x, y)) = self.real_and_imaginary(&t, &a) else {
                if !has_i(&t) && !conjugated(&t) {
                    return Ok(None);
                }
                return Err("形式の係数を、実部と虚部に分けられません（√z や決めていない関数の入った形式は、まだ積分できません）".into());
            };
            mixed |= has_i(&t);
            for (out, v) in [(&mut re, x), (&mut im, y)] {
                if !v.is_zero() {
                    out.terms.insert(key.clone(), engine_text(&v).ok_or("形式の係数の式を書けません")?);
                }
            }
        }
        Ok((mixed || !im.terms.is_empty()).then_some((re, im)))
    }

    /// 実部と虚部の積分を、1 つの値の文に
    pub(super) fn by_halves(&self, region: &str, (re, im): (Form, Form), integral: impl Fn(&str, &str) -> Result<Option<String>, String>, rev: bool) -> Result<String, String> {
        let part = |f: &Form| -> Result<String, String> {
            if f.terms.is_empty() {
                return Ok("0".into());
            }
            let body: Vec<String> = f.terms.iter().map(|(key, c)| format!("({c}) {}", key.iter().map(|k| format!("d {}", k.written())).collect::<Vec<_>>().join("∧"))).collect();
            integral(&format!("{region}; {{form}}{}", if rev { ",{rev}" } else { "" }), &body.join("+"))?.ok_or_else(|| "積分の範囲を読めません".into())
        };
        let (a, b) = (part(&re)?, part(&im)?);
        Ok(match (a.as_str(), b.as_str()) {
            (_, "0") => a,
            ("0", _) => format!("(i*{b})"),
            _ => format!("({a}+i*{b})"),
        })
    }
}

/// 点と集合の範囲の文。`⦃(x,y)∣条件⦄` は、条件をそのまま並べる（等式の曲線は、名前か条件の形で読まれる）
fn member(point: &str, set: &str) -> String {
    let conds = set.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')).and_then(|s| s.split_once('∣'));
    match conds {
        Some((p, conds)) if p.replace(' ', "") == point => format!("{point},{conds}"),
        _ => format!("{point},{point}∈{set}"),
    }
}

/// 共役・絶対値など、正則でない関数を含むか
fn conjugated(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Conj | Func::Abs | Func::Re | Func::Im | Func::Arg, _) => true,
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(conjugated),
        Term::Pow(b, e) => conjugated(b) || conjugated(e),
    }
}

/// 実の座標 x での偏微分。正則でない関数は、$\overline{w}'=\overline{w'}$・$|w|'=\operatorname{Re}(\bar ww')/|w|$・$(\arg w)'=\operatorname{Im}(w'/w)$
pub(super) fn slope(t: &Term, x: &str) -> Result<Term, String> {
    let stop = |_| "この係数は、式のまま偏微分できません".to_string();
    if !conjugated(t) {
        return diff(t, x).map_err(stop);
    }
    // 正則でない部分を文字に置いて、連鎖律
    let mut found: Vec<Term> = Vec::new();
    let marked = marked(t, &mut found);
    let mut out = vec![diff(&marked, x).map_err(stop)?];
    for (k, w) in found.iter().enumerate() {
        let Term::Fn(f, args) = w else { continue };
        let [u] = args.as_slice() else { return Err(stop(crate::exact::Stop::TimeUp)) };
        let du = slope(u, x)?;
        let bar = |t: Term| Term::Fn(Func::Conj, vec![t]);
        let inner = match f {
            Func::Conj => bar(du),
            Func::Re => Term::Fn(Func::Re, vec![du]),
            Func::Im => Term::Fn(Func::Im, vec![du]),
            Func::Abs => div(Term::Fn(Func::Re, vec![mul(vec![bar(u.clone()), du])]), w.clone()),
            _ => Term::Fn(Func::Im, vec![div(du, u.clone())]),
        };
        out.push(mul(vec![diff(&marked, &hole(k)).map_err(stop)?, inner]));
    }
    let mut out = add(out);
    for (k, w) in found.iter().enumerate() {
        out = subst_checked(&out, &hole(k), w).map_err(|_| "この係数は、式のまま偏微分できません".to_string())?;
    }
    Ok(out)
}

fn hole(k: usize) -> String {
    format!("#c{k}")
}

fn marked(t: &Term, found: &mut Vec<Term>) -> Term {
    match t {
        Term::Fn(Func::Conj | Func::Abs | Func::Re | Func::Im | Func::Arg, _) => {
            let k = found.iter().position(|w| w == t).unwrap_or_else(|| {
                found.push(t.clone());
                found.len() - 1
            });
            Term::Sym(hole(k))
        }
        Term::Add(v) => add(v.iter().map(|t| marked(t, found)).collect()),
        Term::Mul(v) => mul(v.iter().map(|t| marked(t, found)).collect()),
        Term::Pow(b, e) => pow(marked(b, found), marked(e, found)),
        Term::Fn(f, v) => call(*f, v.iter().map(|t| marked(t, found)).collect()),
        _ => t.clone(),
    }
}

/// 複素数の積
fn product(a: &(Term, Term), b: &(Term, Term)) -> (Term, Term) {
    (sub(mul(vec![a.0.clone(), b.0.clone()]), mul(vec![a.1.clone(), b.1.clone()])), add(vec![mul(vec![a.0.clone(), b.1.clone()]), mul(vec![a.1.clone(), b.0.clone()])]))
}

fn norm(w: &(Term, Term)) -> Term {
    add(vec![pow(w.0.clone(), Term::int(2)), pow(w.1.clone(), Term::int(2))])
}

/// 実の座標の式の、実部と虚部。分けられない関数（$\sqrt z$・決めていない関数の共役）なら None
fn parts(t: &Term, book: &Book) -> Option<(Term, Term)> {
    let real = |t: Term| Some((t, Term::zero()));
    match t {
        Term::Atom(Atom::I) => Some((Term::zero(), Term::one())),
        Term::Num(_) | Term::Atom(_) => real(t.clone()),
        // 複素数のスライダー
        Term::Sym(v) if book.params.get(v).is_some_and(|c| c.im != 0.0) => Some((Term::Fn(Func::Re, vec![t.clone()]), Term::Fn(Func::Im, vec![t.clone()]))),
        Term::Sym(_) => real(t.clone()),
        Term::Add(v) => {
            let (re, im) = v.iter().map(|t| parts(t, book)).collect::<Option<Vec<_>>>()?.into_iter().unzip();
            Some((add(re), add(im)))
        }
        Term::Mul(v) => v.iter().try_fold((Term::one(), Term::zero()), |out, t| Some(product(&out, &parts(t, book)?))),
        Term::Pow(b, e) => {
            let (u, w) = (parts(b, book)?, parts(e, book)?);
            if **b == Term::Atom(Atom::E) {
                let size = pow((**b).clone(), w.0);
                return Some((mul(vec![size.clone(), call(Func::Cos, vec![w.1.clone()])]), mul(vec![size, call(Func::Sin, vec![w.1])])));
            }
            if u.1.is_zero() && w.1.is_zero() {
                return real(pow(u.0, w.0));
            }
            if u.1.is_zero() && crate::exact::term::is_positive_number(&u.0) {
                let ln = call(Func::Ln, vec![u.0.clone()]);
                return parts(&pow(Term::Atom(Atom::E), mul(vec![(**e).clone(), ln])), book);
            }
            let n: i64 = e.as_rat().filter(|q| *q.denominator() == crate::exact::num::Nat::ONE)?.numerator().try_into().ok()?;
            let base = if n < 0 {
                let size = norm(&u);
                (div(u.0, size.clone()), neg(div(u.1, size)))
            } else {
                u
            };
            (n.unsigned_abs() <= 24).then(|| (0..n.unsigned_abs()).fold((Term::one(), Term::zero()), |out, _| product(&out, &base)))
        }
        Term::Fn(f, args) => {
            let [a] = args.as_slice() else {
                let all = args.iter().map(|t| parts(t, book)).collect::<Option<Vec<_>>>()?;
                return if all.iter().all(|p| p.1.is_zero()) { real(call(*f, all.into_iter().map(|p| p.0).collect())) } else { None };
            };
            // 決めていない関数の共役・絶対値は、実数の値と決められない
            if matches!(f, Func::Conj | Func::Abs | Func::Re | Func::Im | Func::Arg) && unknown(a) {
                return None;
            }
            // 複素数のスライダーの Re・Im は、そのまま
            if let (Func::Re | Func::Im, Term::Sym(_)) = (f, a) {
                let p = parts(a, book)?;
                return real(if *f == Func::Re { p.0 } else { p.1 });
            }
            let (u, v) = parts(a, book)?;
            let fun = |f: Func, t: &Term| call(f, vec![t.clone()]);
            match f {
                Func::Conj => Some((u, neg(v))),
                Func::Re => real(u),
                Func::Im => real(v),
                Func::Abs if v.is_zero() => real(call(Func::Abs, vec![u])),
                Func::Abs => real(pow(norm(&(u, v)), Term::rat(1, 2))),
                _ if v.is_zero() => real(call(*f, vec![u])),
                Func::Arg => real(t.clone()),
                Func::Exp => parts(&pow(Term::Atom(Atom::E), a.clone()), book),
                Func::Ln => Some((mul(vec![Term::rat(1, 2), call(Func::Ln, vec![norm(&(u, v))])]), Term::Fn(Func::Arg, vec![a.clone()]))),
                Func::Sin => Some((mul(vec![fun(Func::Sin, &u), fun(Func::Cosh, &v)]), mul(vec![fun(Func::Cos, &u), fun(Func::Sinh, &v)]))),
                Func::Cos => Some((mul(vec![fun(Func::Cos, &u), fun(Func::Cosh, &v)]), neg(mul(vec![fun(Func::Sin, &u), fun(Func::Sinh, &v)])))),
                Func::Sinh => Some((mul(vec![fun(Func::Sinh, &u), fun(Func::Cos, &v)]), mul(vec![fun(Func::Cosh, &u), fun(Func::Sin, &v)]))),
                Func::Cosh => Some((mul(vec![fun(Func::Cosh, &u), fun(Func::Cos, &v)]), mul(vec![fun(Func::Sinh, &u), fun(Func::Sin, &v)]))),
                Func::Tan | Func::Tanh => {
                    let (s, c) = if *f == Func::Tan { (Func::Sin, Func::Cos) } else { (Func::Sinh, Func::Cosh) };
                    parts(&div(Term::Fn(s, vec![a.clone()]), Term::Fn(c, vec![a.clone()])), book)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn unknown(t: &Term) -> bool {
    let mut vars = Vec::new();
    crate::exact::solve::collect_syms(t, &mut vars);
    vars.iter().any(|v| super::unknown::is_jet(v))
}

/// 実の座標の式から、共役・絶対値・Re・Im を消した式（$|w|=\sqrt{w\bar w}$ など。`bar` なら、式全体の共役）。
/// 残るのは $i$ と座標の解析的な式なので、$x=\frac{z+\bar z}2$・$y=\frac{z-\bar z}{2i}$ を入れて $z,\bar z$ の式にできる
fn turned(t: &Term, book: &Book, bar: bool) -> Option<Term> {
    let go = |t: &Term| turned(t, book, bar);
    let all = |v: &[Term]| v.iter().map(go).collect::<Option<Vec<_>>>();
    match t {
        Term::Atom(Atom::I) => Some(if bar { neg(t.clone()) } else { t.clone() }),
        Term::Sym(v) if bar && book.params.get(v).is_some_and(|c| c.im != 0.0) => Some(Term::Fn(Func::Conj, vec![t.clone()])),
        Term::Sym(_) if bar && unknown(t) => None,
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => Some(t.clone()),
        Term::Add(v) => Some(add(all(v)?)),
        Term::Mul(v) => Some(mul(all(v)?)),
        // 分数のべき・対数の共役は、負の実軸の上でだけ違うが、実の式（|z| など）なら同じ
        Term::Pow(b, e) => {
            let whole = e.as_rat().is_some_and(|q| *q.denominator() == crate::exact::num::Nat::ONE) || **b == Term::Atom(Atom::E);
            (whole || !bar || parts(b, book).is_some_and(|p| p.1.is_zero())).then_some(())?;
            Some(pow(go(b)?, go(e)?))
        }
        Term::Fn(f, v) => {
            let [a] = v.as_slice() else { return None };
            let both = || Some((turned(a, book, false)?, turned(a, book, true)?));
            match f {
                Func::Conj => turned(a, book, !bar),
                Func::Re => both().map(|(w, c)| mul(vec![Term::rat(1, 2), add(vec![w, c])])),
                Func::Im => both().map(|(w, c)| mul(vec![Term::rat(-1, 2), imaginary(), sub(w, c)])),
                Func::Abs => both().map(|(w, c)| pow(mul(vec![w, c]), Term::rat(1, 2))),
                Func::Arg => None,
                Func::Ln if bar && !parts(a, book).is_some_and(|p| p.1.is_zero()) => None,
                _ => Some(call(*f, vec![go(a)?])),
            }
        }
        _ => None,
    }
}

/// 説明の文・LaTeX の中の字に直した $\bar z$ の文字（ほかの文字は None）
pub(crate) fn bar_name(v: &str, latex: bool) -> Option<String> {
    let z = v.strip_prefix(BAR)?;
    let (stem, number) = z.split_at(z.trim_end_matches(|c: char| c.is_ascii_digit()).len());
    Some(match (latex, stem, number) {
        (true, s, "") => format!(r"\bar{{{}}}", crate::exact::boolean::name_latex(s)),
        (true, s, n) => format!(r"\bar{{{}}}_{{{n}}}", crate::exact::boolean::name_latex(s)),
        (false, s, "") => format!("{}\u{304}", crate::expand::screen_name(s)),
        (false, s, n) => format!("{}\u{304}_{n}", crate::expand::screen_name(s)),
    })
}

/// `x+iy`・`x+yi`・`x+i y` の 2 つの文字
fn rectangular(point: &str) -> Option<(&str, &str)> {
    let (a, rest) = point.trim().split_once('+')?;
    let rest = rest.trim();
    let b = rest.strip_prefix('i').or_else(|| rest.strip_suffix('i'))?.trim();
    let letter = |s: &str| s.len() == 1 && s != "i" && s.chars().all(|c| c.is_ascii_lowercase());
    let a = a.trim();
    (letter(a) && letter(b) && a != b).then_some((a, b))
}
