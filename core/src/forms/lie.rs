//! ベクトル場の演算（文書 39 の WF4）: リー微分 $\mathcal L_X\alpha=d(\iota_X\alpha)+\iota_X(d\alpha)$・$\mathcal L_Xf=X(f)$・$\mathcal L_XY=[X,Y]$、
//! 交換子、式から作るベクトル $(df)^\sharp$・$\nabla f$・$\operatorname{rot}X$ と、ベクトルの等式。
//!
//! - $[X,Y]^i=\sum_j(X^j\partial_jY^i-Y^j\partial_jX^i)$。区間 `[a,b]` と同じ字なので、両方がベクトル場のときだけ
//! - ⊗ の式（計量など）のリー微分は、積の規則のまま: 係数を X で微分し、$dx_i$ を 1 つずつ $dX^i$ に替えて足す
//! - $\nabla$・$\operatorname{rot}$ は、今ある演算の値（座標 x, y, z の、標準の計量）。ほかの座標の成分は、基底の決め方で違うので断る

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, BTreeSet};

use super::algebra::{Coord, Form};
use super::operate::{raised, Vector, raised_name};
use super::read::{Book, Text, DEEP};
use crate::exact::term::Term;
use crate::parser::{Rel, Tok};

/// ベクトル場: 座標の並びと成分（計算エンジンの文。整理したもの）
#[derive(Debug, Clone)]
pub(crate) struct Field {
    pub names: Vec<Coord>,
    pub comps: Vec<String>,
}

impl Field {
    /// 係数を成分に持つ 1 次の形（等式を、形式と同じ道で比べる）
    pub fn as_form(&self) -> Form {
        Form { degree: 1, terms: self.names.iter().zip(&self.comps).filter(|(_, c)| *c != "0").map(|(n, c)| (vec![n.clone()], c.clone())).collect_tree(), ..Default::default() }
    }

    pub fn tuple(&self) -> String {
        format!("({})", self.comps.join(","))
    }

    pub fn arguments(&self) -> String {
        format!("({})", self.names.iter().map(Coord::written).collect::<Vec<_>>().join(","))
    }
}

impl Vector {
    /// 引数の座標（座標でない名前なら、ふつうの並び）
    pub(super) fn names(&self, book: &Book) -> Vec<Coord> {
        let own = self.args.iter().flatten().map(|a| crate::views::unwritten(a)).collect::<Vec<_>>();
        if own.len() == self.comps.len() && own.iter().all(|a| book.coord(a).is_some()) {
            return own.iter().map(|a| Coord::named(a)).collect();
        }
        book.ambient_of(&BTreeSet::new(), self.comps.len()).unwrap_or_default()
    }
}

impl Book<'_> {
    /// 計算できなかった理由を覚える（`arrow` は、ベクトルでなければ None を返すだけなので）
    pub(super) fn failed<T>(&self, r: Result<T, String>) -> Option<T> {
        r.map_err(|e| *self.fault.borrow_mut() = Some(e)).ok()
    }

    pub(crate) fn fault(&self) -> Option<String> {
        self.fault.borrow().clone()
    }

    /// 成分を、座標の並び `names` のものに（引数の名前は、同じ番目の座標に替える）
    pub(super) fn along_names(&self, v: &Vector, names: &[Coord]) -> Result<BTreeMap<Coord, String>, String> {
        let put: BTreeMap<String, String> = v.args.iter().flatten().map(|a| crate::views::unwritten(a)).zip(names).filter(|(a, c)| *a != c.name()).map(|(a, c)| (a, c.written())).collect_tree();
        let comps = v.comps.iter().map(|c| if put.is_empty() { Ok(c.clone()) } else { self.substitute(c, &put) });
        names.iter().cloned().zip(comps).map(|(k, c)| Ok((k, c?))).collect()
    }

    // ---- リー微分 ----

    /// $\mathcal L_X\alpha$（関数・∧ の形式・⊗ の式）
    pub(super) fn lie(&self, x: &Vector, f: &Form) -> Result<Form, String> {
        let x = self.along(x, f)?;
        if f.tensor {
            return self.lie_tensor(&x, f);
        }
        let second = self.derivative(f)?.contracted(&x)?;
        if f.degree == 0 && !f.mixed {
            return Ok(self.tidy(Form { degree: 0, ..second }));
        }
        let first = self.derivative(&f.contracted(&x)?)?;
        let out = first.plus(second)?;
        Ok(self.tidy(Form { degree: f.degree, mixed: f.mixed, ..out }))
    }

    fn lie_tensor(&self, x: &BTreeMap<Coord, String>, f: &Form) -> Result<Form, String> {
        let mut out = Form { terms: BTreeMap::new(), ..f.clone() };
        // dX^i
        let slopes: BTreeMap<&Coord, Form> = x.iter().map(|(k, c)| Ok((k, self.derivative(&Form::scalar(c))?))).collect::<Result<_, String>>()?;
        for (key, c) in &f.terms {
            let moved = self.derivative(&Form::scalar(c))?.contracted(x)?;
            for c in moved.terms.values() {
                out.put(key.clone(), c.clone());
            }
            for (at, k) in key.iter().enumerate() {
                let Some(d) = slopes.get(k) else { continue };
                for (j, s) in &d.terms {
                    let mut key = key.clone();
                    key[at] = j[0].clone();
                    out.put(key, format!("({c})*({s})"));
                }
            }
        }
        Ok(self.tidy(out))
    }

    /// $[X,Y]=\mathcal L_XY$
    fn bracket(&self, x: &Vector, y: &Vector) -> Result<Vector, String> {
        if x.comps.len() != y.comps.len() {
            return Err(format!("[X, Y] の 2 つのベクトル場は、成分の数をそろえてください（{} 個と {} 個）", x.comps.len(), y.comps.len()));
        }
        let names = if x.args.is_some() { x.names(self) } else { y.names(self) };
        let (x, y) = (self.along_names(x, &names)?, self.along_names(y, &names)?);
        let slope = |by: &BTreeMap<Coord, String>, c: &str| -> Result<String, String> {
            let d = self.derivative(&Form::scalar(c))?.contracted(by)?;
            Ok(d.terms.into_values().next().unwrap_or_else(|| "0".into()))
        };
        let comps = names
            .iter()
            .map(|k| self.written_term(&self.term(&format!("({})-({})", slope(&x, &y[k])?, slope(&y, &x[k])?))?.0))
            .collect::<Result<_, String>>()?;
        Ok(Vector { comps, args: Some(names.iter().map(Coord::name).collect()), basis: false })
    }

    // ---- 式から作るベクトル ----

    /// 字句 k から始まる `[X,Y]`・`(…)^(♯)`・`{cal_L}_(X)Y`・`@grad f`・`@rot X` と、その終わり
    pub(super) fn made(&self, t: &Text, k: usize, b: usize, depth: usize) -> Option<(usize, Vector)> {
        if k >= b || depth >= DEEP {
            return None;
        }
        match t.tok(k)? {
            Tok::LBracket => {
                let end = t.close(k).filter(|e| *e < b && t.tok(*e) == Some(&Tok::RBracket))?;
                let [(a, c), (d, e)] = t.split(k + 1, end, &Tok::Comma)[..] else { return None };
                let (x, y) = (self.arrow(t, a, c, depth + 1)?, self.arrow(t, d, e, depth + 1)?);
                // 数だけの組 [a, b] は区間・箱
                (x.args.is_some() && y.args.is_some()).then_some(())?;
                return Some((end + 1, self.failed(self.bracket(&x, &y))?));
            }
            Tok::Op(o) if matches!(o.as_str(), "grad" | "rot" | "curl") => {
                let end = self.operand(t, k + 1, b)?;
                return Some((end, self.failed(self.nabla(t, k, end).transpose()?)?));
            }
            Tok::Var(v) if v == "cal_L" => {
                let (x, next) = self.lie_head(t, k)?;
                if next >= b || self.formal_in(t, next, b, depth) {
                    return None;
                }
                let y = self.arrow(t, next, b, depth + 1)?;
                return Some((b, self.failed(self.bracket(&x, &y))?));
            }
            _ => {}
        }
        if !(k + 1..b).any(|j| t.tok(j) == Some(&Tok::Sym('♯'))) {
            return None;
        }
        let end = self.primary(t, k, b, depth)?;
        let after = raised(t, end, '♯').filter(|e| *e <= b)?;
        let f = self.failed(self.sum(t, k, end, depth))?;
        Some((after, self.failed(self.sharp(&f, raised_name(t, end).as_deref()))?))
    }

    /// `{cal_L}_(X)` の X と、その終わり
    pub(super) fn lie_head(&self, t: &Text, k: usize) -> Option<(Vector, usize)> {
        if t.var(k) != Some("cal_L") || self.params.contains_key("cal_L") || self.sides("cal_L").is_some() || t.tok(k + 1) != Some(&Tok::Sub) {
            return None;
        }
        let close = t.close(k + 2)?;
        Some((self.arrow(t, k + 3, close, 0)?, close + 1))
    }

    /// 前に置く演算（∇ など）が掛かる 1 つのもの（名前・呼び出し・括弧）の終わり
    pub(super) fn operand(&self, t: &Text, k: usize, b: usize) -> Option<usize> {
        if k >= b {
            return None;
        }
        match t.tok(k)? {
            Tok::LParen => t.close(k).map(|e| e + 1),
            Tok::Var(v) if t.tok(k + 1) == Some(&Tok::LParen) && self.sides(v).is_some_and(|s| !s.0.is_empty()) => t.close(k + 1).map(|e| e + 1),
            Tok::Var(_) | Tok::Num(_) => Some(k + 1),
            _ => None,
        }
        .filter(|e| *e <= b)
    }

    /// 今ある演算 `@grad f`・`@rot X`（字句 k..end）の成分。平面の `@rot X`（数）なら None
    fn nabla(&self, t: &Text, k: usize, end: usize) -> Result<Option<Vector>, String> {
        self.square(t, k + 1, end)?;
        let Term::Tuple(items) = self.term(&self.coefficient(t, k, end))?.0 else { return Ok(None) };
        let solid = self.world.borrow().iter().any(|c| c.name() == "z") || items.get(2).is_some_and(|c| !c.is_zero());
        let n = if solid { 3 } else { 2 };
        let comps = items.iter().take(n).map(|c| self.written_term(c)).collect::<Result<Vec<_>, _>>()?;
        Ok(Some(Vector { comps, args: Some(["x", "y", "z"][..n].iter().map(|s| s.to_string()).collect()), basis: false }))
    }

    /// ∇・rot・div の相手が、座標 x, y, z の式か（ほかの座標なら、断る文）
    pub(super) fn square(&self, t: &Text, a: usize, b: usize) -> Result<(), String> {
        let letters = self.drifting(t, a, b);
        match letters.iter().find(|c| c.axis().is_none()) {
            Some(c) => Err(format!("∇ は座標 x, y, z の演算なので、{} の入った式には使えません。(df)^♯・⋆d⋆X^♭・(⋆dX^♭)^♯ と書いてください", crate::expand::screen_name(&c.name()))),
            None => Ok(()),
        }
    }

    /// 字句 a..b の式に出る座標（引数を書かない関数・ベクトル場の引数も）
    pub(super) fn drifting(&self, t: &Text, a: usize, b: usize) -> BTreeSet<Coord> {
        self.letters(&self.coefficient(t, a, b), 0)
    }

    // ---- ベクトルの行 ----

    /// 文がベクトルを作る式（♯・交換子・𝓛_X Y のあるもの）なら、その成分
    pub(crate) fn field(&self, text: &str) -> Option<Field> {
        if !self.makes_vectors(text) {
            return None;
        }
        self.gather(text);
        let t = Text::read(text)?;
        let n = t.toks.len();
        self.vector_field(&t, 0, n)
    }

    fn vector_field(&self, t: &Text, a: usize, b: usize) -> Option<Field> {
        let v = self.arrow(t, a, b, 0)?;
        let names = v.names(self);
        let parts = self.failed(self.along_names(&v, &names))?;
        let comps = names.iter().map(|n| self.failed(self.term(&parts[n]).and_then(|c| self.written_term(&c.0)))).collect::<Option<_>>()?;
        Some(Field { names, comps })
    }

    /// ベクトルの等式の行 $\nabla f=(df)^\sharp$・$\mathcal L_XY=[X,Y]$ の両側（片方が 0 でもよい）
    pub(crate) fn fields(&self, text: &str) -> Option<(Field, Field)> {
        if !text.contains('=') || !self.makes_vectors(text) {
            return None;
        }
        self.gather(text);
        self.survey(text);
        let t = Text::read(text)?;
        let n = t.toks.len();
        let [cut] = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)))[..] else { return None };
        if t.toks[cut].tok != Tok::Rel(Rel::Eq) || cut == 0 || cut + 1 == n || cut == 1 && self.own(&t, cut) {
            return None;
        }
        let (l, r) = (t.slice(0, cut), t.slice(cut + 1, n));
        let (a, b) = (self.field(&l), self.field(&r));
        let zero = |other: &Field| Field { names: other.names.clone(), comps: vec!["0".into(); other.comps.len()] };
        match (a, b) {
            (Some(a), None) if r.trim() == "0" => Some((a.clone(), zero(&a))),
            (None, Some(b)) if l.trim() == "0" => Some((zero(&b), b)),
            (Some(a), None) => Some((a, self.vector_field(&t, cut + 1, n)?)),
            (None, Some(b)) => Some((self.vector_field(&t, 0, cut)?, b)),
            (a, b) => Some((a?, b?)),
        }
    }

    /// 1 つの名前だけの左辺が、この行で決めた名前か
    pub(super) fn own(&self, t: &Text, cut: usize) -> bool {
        let right = t.slice(cut + 1, t.toks.len());
        t.var(0).and_then(|v| self.sides(v)).is_none_or(|(args, r)| args.is_empty() && r == right)
    }

    /// [`Book::plainly`] が係数を書いた行に直しそうな行か（計算はしない）
    pub(super) fn makes(&self, line: &str) -> bool {
        let Some((_, right)) = line.split_once('=') else { return false };
        let right = unset(right.trim());
        // 区間・箱 [a,b] と同じ字の [X,Y] は、両方がベクトル場の名前か式のときだけ
        self.worked(right) || self.makes_vectors(right)
    }

    /// ♯・𝓛_X・交換子のある文か（数の並び `([0,6],[0,1,2])` は違う）
    fn makes_vectors(&self, text: &str) -> bool {
        text.contains('♯') || text.contains("cal_L") || self.bracketed(text, 0)
    }

    /// 交換子 `[X,Y]` のある文か（コンマの両側に、ベクトル場の名前がある）
    pub(super) fn bracketed(&self, text: &str, depth: usize) -> bool {
        let Some(t) = Text::read(text).filter(|_| text.contains('[') && depth < DEEP) else { return false };
        let field = |v: &str| match self.sides(v) {
            Some((args, _)) if !args.is_empty() => self.map(v, 0).is_some_and(|m| m.comps.len() > 1),
            Some((_, right)) => right.contains('♯') || right.contains("cal_L") || self.bracketed(unset(right), depth + 1),
            None => false,
        };
        (0..t.toks.len()).any(|k| {
            let Some(end) = t.close(k).filter(|_| t.tok(k) == Some(&Tok::LBracket)) else { return false };
            let parts = t.split(k + 1, end, &Tok::Comma);
            parts.len() == 2 && parts.iter().all(|(a, b)| (*a..*b).any(|j| t.var(j).is_some_and(field)))
        })
    }

    /// 名前・縦の座標を、関数かベクトル場の値で決めた行 `h=⋆d⋆X^(♭)`・`Z=[X,Y]`・`z={cal_L}_(X)f`・`h(x,y)=…` を、係数を書いた行に
    pub(super) fn plainly(&self, source: &str) -> Result<Option<String>, String> {
        let Some((left, right)) = source.split_once('=') else { return Ok(None) };
        let (left, right) = (left.trim(), unset(right.trim()));
        if right.contains('=') || !self.hinted(right) {
            return Ok(None);
        }
        let Some(t) = Text::read(left) else { return Ok(None) };
        let name = match t.var(0) {
            Some(v) if v != "d" && !self.params.contains_key(v) => v.to_string(),
            _ => return Ok(None),
        };
        // 関数の左辺 h(x,y)
        let called = t.tok(1) == Some(&Tok::LParen) && t.close(1) == Some(t.toks.len() - 1);
        if t.toks.len() != 1 && !called {
            return Ok(None);
        }
        let axis = !called && matches!(name.as_str(), "x" | "y" | "z" | "w");
        // ほかの行が決めた名前との等式は、真偽の行（自分の行は、一覧ではもう書き直した文かもしれない）
        let own = |new: &str| axis || self.lines.iter().any(|l| l.trim() == new) || self.sides(&name).is_none_or(|(_, r)| r == source.split_once('=').map_or("", |s| s.1.trim()));
        self.gather(source);
        self.survey(right);
        if let Some(f) = self.field(right).filter(|_| !axis) {
            let left = if called { left.to_string() } else { format!("{left}{}", f.arguments()) };
            return Ok(Some(format!("{left}={}", f.tuple())).filter(|t| own(t)));
        }
        if !self.is_form(right) {
            return match self.fault() {
                Some(e) if self.worked(right) => Err(e),
                _ => Ok(None),
            };
        }
        if !self.worked(right) {
            return Ok(None);
        }
        let f = match self.read(right) {
            Ok(f) if f.degree == 0 && !f.mixed => f,
            Ok(_) => return Ok(None),
            // 名前だけの左辺は、形式の行がこの誤りを言う
            Err(e) => return if called || axis { Err(e) } else { Ok(None) },
        };
        let c = f.terms.get(&Vec::new()).map_or("0", String::as_str);
        let letters = self.letters(c, 0);
        let head = if called || axis || letters.is_empty() {
            left.to_string()
        } else {
            let world: BTreeSet<Coord> = if letters.iter().all(|c| c.axis().is_some()) { [Coord::named("x"), Coord::named("y")].into_iter().chain(letters).collect() } else { letters };
            format!("{left}({})", world.iter().map(Coord::written).collect::<Vec<_>>().join(","))
        };
        let text = format!("{head}={c}");
        if !own(&text) {
            return Ok(None);
        }
        self.say("0 次の微分形式（関数）".into());
        Ok(Some(text))
    }
}

/// 画面が集合の印を付けた `⦃x∣x∈([X,Y])⦄` の中身（区間の形のときだけ）
pub(super) fn unset(right: &str) -> &str {
    right.strip_prefix("⦃x∣x∈(").and_then(|s| s.strip_suffix(")⦄")).filter(|s| s.starts_with('[')).unwrap_or(right)
}
