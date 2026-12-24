//! 形式に働く演算（文書 39 の WF1・WF2）: 点での値 $\omega_p(v)$・引き戻し $F^*\alpha$・挿入 $\iota_X\alpha$。
//!
//! - 引き戻しは、係数の座標に写像の成分を**同時に**入れ、$dx_i$ を $dF_i=\sum_j\frac{\partial F_i}{\partial u_j}du_j$ に替えて ∧ を取る
//!   （小行列式。$F(u,v)=(v,u)$ でも文字が混ざらない）
//! - ベクトル・写像・範囲の「k 番目の成分」と座標の対応は、形式に出る文字から決める（[`Book::ambient`]）。決まらなければ断る
//! - 記号の見分けは、作用する相手で: `F^*` は、F が写像（引数のある行・合成 $G\circ F$）で右に式があるときだけ。行列 A の `A^*` は今までどおり

use std::collections::{BTreeMap, BTreeSet};

use super::algebra::{Coord, Form};
use super::read::{glue, Book, Text, DEEP};
use crate::exact::vanish;
use crate::parser::Tok;

/// 写像 `F(u,v)=(…)`
#[derive(Debug, Clone)]
pub(super) struct Map {
    pub args: Vec<String>,
    pub comps: Vec<String>,
    /// 行の終わりに書いた、引数の範囲の条件
    pub conds: Vec<String>,
}

/// ベクトル（成分の文）。ベクトル場 `X(x,y)=(…)` なら、引数の名前も
#[derive(Debug, Clone)]
pub(super) struct Vector {
    comps: Vec<String>,
    args: Option<Vec<String>>,
    /// 決めていない `e_2`（成分の数の決まらない基本ベクトル）
    basis: bool,
}

/// 形式の後ろに書いた点とベクトル
pub(super) struct Application {
    point: Option<Vector>,
    pub vectors: Option<Vec<Vector>>,
    pub end: usize,
}

/// 形式の左に書く演算
enum Operator {
    Pull(Map),
    Insert(Vector),
}

impl Book<'_> {
    // ---- 写像とベクトル ----

    /// 引数のある行 `F(u,v)=(…)` か、合成だけの行 `H=G∘F` の写像
    pub(super) fn map(&self, name: &str, depth: usize) -> Option<Map> {
        let (args, right) = self.sides(name).filter(|_| depth < DEEP)?;
        if args.is_empty() {
            let t = Text::read(right).filter(|t| t.toks.iter().any(|t| t.tok == Tok::Compose))?;
            return self.map_in(&t, 0, t.toks.len(), depth + 1);
        }
        let mut parts = crate::views::split_args(right)?.into_iter().map(|a| a.text);
        let first = parts.next()?;
        let conds: Vec<String> = parts.collect();
        let t = Text::read(&first)?;
        let n = t.toks.len();
        // 範囲を書いた写像の行 γ(t)=(cos t, sin t), 0 ≤ t ≤ π
        if first.contains("@cases(") && t.tok(0) == Some(&Tok::LParen) && t.close(0) == Some(n - 1) {
            let comps: Vec<String> = t.split(1, n - 1, &Tok::Comma).into_iter().map(|(a, b)| t.slice(a, b)).collect();
            let (comps, own) = super::chains::parted(&comps)?;
            return Some(Map { args: args.into_iter().map(String::from).collect(), comps, conds: [conds, own].concat() });
        }
        if t.toks.iter().any(|t| matches!(t.tok, Tok::LMat | Tok::LBracket | Tok::Rel(_) | Tok::Sym(_))) || conds.iter().any(|c| !c.contains(['<', '>', '≤', '≥', '∈'])) {
            return None;
        }
        let comps = match t.tok(0) {
            Some(Tok::LParen) if t.close(0) == Some(n - 1) => t.split(1, n - 1, &Tok::Comma).into_iter().map(|(a, b)| t.slice(a, b)).collect(),
            _ => vec![first],
        };
        comps.iter().all(|c| !c.is_empty()).then(|| Map { args: args.into_iter().map(String::from).collect(), comps, conds })
    }

    /// 字句 a..b の写像 `F`・`(G∘F)`
    fn map_in(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<Map> {
        if t.tok(a) == Some(&Tok::LParen) && t.close(a) == Some(b - 1) {
            return self.map_in(t, a + 1, b - 1, depth);
        }
        let mut parts = t.split(a, b, &Tok::Compose).into_iter().rev();
        let one = |(p, q): (usize, usize)| if q == p + 1 { self.map(t.var(p)?, depth) } else if t.tok(p) == Some(&Tok::LParen) { self.map_in(t, p, q, depth) } else { None };
        let mut inner = one(parts.next()?)?;
        for p in parts {
            let outer = one(p)?;
            if outer.args.len() != inner.comps.len() {
                return None;
            }
            let put: BTreeMap<String, String> = outer.args.iter().cloned().zip(inner.comps.iter().cloned()).collect();
            let comps = outer.comps.iter().map(|c| self.substitute(c, &put).ok()).collect::<Option<Vec<_>>>()?;
            inner = Map { comps, ..inner };
        }
        Some(inner)
    }

    /// 字句 a..b がベクトルなら、その成分。`(1,2)`・行で決めた名前・ベクトル場・`2v-w`・`(u+v)/2`
    fn arrow(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<Vector> {
        if a >= b || depth >= DEEP {
            return None;
        }
        let mut out: Option<Vector> = None;
        for (minus, p, q) in t.terms(a, b) {
            let mut v = self.multiple(t, p, q, depth)?;
            if minus {
                v.comps.iter_mut().for_each(|c| *c = format!("-({c})"));
            }
            out = Some(match out {
                None => v,
                Some(o) => {
                    if o.comps.len() != v.comps.len() || o.basis || v.basis || o.args.is_some() && v.args.is_some() && o.args != v.args {
                        return None;
                    }
                    Vector { comps: o.comps.iter().zip(&v.comps).map(|(a, b)| format!("({a})+({b})")).collect(), args: o.args.or(v.args), basis: false }
                }
            });
        }
        out
    }

    /// ベクトル 1 つと数の積
    fn multiple(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<Vector> {
        let mut found: Option<(usize, usize, Vector)> = None;
        let mut k = a;
        while k < b {
            let end = match t.tok(k)? {
                Tok::LParen => t.close(k).filter(|e| *e < b)? + 1,
                _ if matches!(t.tok(k + 1), Some(Tok::LParen)) && !matches!(t.tok(k)?, Tok::Star | Tok::Slash | Tok::Num(_)) => {
                    // 呼び出し X(1,2)・sin(x)。`a(…)` の a が数なら積
                    let call = matches!(t.tok(k)?, Tok::Func(_) | Tok::Op(_)) || t.var(k).is_some_and(|v| self.sides(v).is_some_and(|s| !s.0.is_empty()));
                    if call { t.close(k + 1).filter(|e| *e < b)? + 1 } else { k + 1 }
                }
                Tok::LMat => t.close(k).filter(|e| *e < b)? + 1,
                Tok::Rel(_) | Tok::Comma | Tok::Sym(_) | Tok::LBracket | Tok::RParen => return None,
                _ => k + 1,
            };
            let before = k.checked_sub(1).filter(|j| *j >= a).and_then(|j| t.tok(j));
            let factor = !matches!(before, Some(Tok::Caret | Tok::Slash | Tok::Func(_) | Tok::Sub));
            if let Some(v) = self.atom(t, k, end, depth).filter(|_| factor) {
                if found.is_some() || t.tok(end) == Some(&Tok::Caret) && end < b {
                    return None;
                }
                found = Some((k, end, v));
            }
            k = end;
        }
        let (p, q, mut v) = found?;
        let head = self.coefficient(t, a, p);
        let head = head.trim_end_matches(['*', ' ', '·']);
        let tail = self.coefficient(t, q, b);
        if head.is_empty() && tail.is_empty() {
            return Some(v);
        }
        for c in &mut v.comps {
            let left = if head.is_empty() { format!("({c})") } else { format!("({head})*({c})") };
            *c = match tail.trim_start().strip_prefix(['*', '·']) {
                Some(rest) => format!("{left}*{rest}"),
                None if tail.is_empty() || tail.starts_with('/') => format!("{left}{tail}"),
                None => format!("{left}*{tail}"),
            };
        }
        Some(v)
    }

    /// ベクトル 1 つ: 組・名前・ベクトル場とその点での値
    fn atom(&self, t: &Text, a: usize, b: usize, depth: usize) -> Option<Vector> {
        // 縦に書いたベクトル ⟦5;-2⟧（横の ⟦5,-2⟧ も）
        if t.tok(a) == Some(&Tok::LMat) {
            let rows = t.split(a + 1, b - 1, &Tok::Semi);
            let cells = if rows.len() > 1 { rows } else { t.split(a + 1, b - 1, &Tok::Comma) };
            let single = cells.len() > 1 && cells.iter().all(|(p, q)| p < q && t.outside(*p, *q, |k| t.toks[k].tok == Tok::Comma).is_empty());
            return single.then(|| Vector { comps: cells.iter().map(|(p, q)| self.coefficient(t, *p, *q)).collect(), args: None, basis: false });
        }
        if t.tok(a) == Some(&Tok::LParen) {
            let parts = t.split(a + 1, b - 1, &Tok::Comma);
            if parts.len() < 2 {
                return self.arrow(t, a + 1, b - 1, depth + 1);
            }
            // 成分が組なら、点の並び
            let comps: Vec<String> = parts.iter().map(|(p, q)| self.coefficient(t, *p, *q)).collect();
            let flat = parts.iter().all(|(p, q)| p < q && self.arrow(t, *p, *q, depth + 1).is_none());
            return flat.then_some(Vector { comps, args: None, basis: false });
        }
        let name = t.var(a)?;
        if self.params.contains_key(name) {
            return None;
        }
        let Some((args, right)) = self.sides(name) else {
            // 点の行 P(2,1) と、決めていない基本ベクトル e_1
            let head = format!("{}(", crate::views::written(name));
            let point = self.lines.iter().find_map(|l| l.trim().strip_prefix(head.as_str())?.strip_suffix(')').filter(|_| !l.contains('=')));
            if let Some(inner) = point {
                let comps: Vec<String> = crate::views::split_args(inner)?.into_iter().map(|a| a.text).collect();
                return (b == a + 1 && comps.len() > 1).then_some(Vector { comps, args: None, basis: false });
            }
            let k: usize = name.strip_prefix('e')?.parse().ok().filter(|k| (1..=32).contains(k))?;
            return (b == a + 1).then(|| Vector { comps: (1..=k).map(|j| if j == k { "1".into() } else { "0".into() }).collect(), args: None, basis: true });
        };
        if args.is_empty() {
            let r = Text::read(right).filter(|_| b == a + 1)?;
            return self.arrow(&r, 0, r.toks.len(), depth + 1);
        }
        let map = self.map(name, depth + 1).filter(|m| m.comps.len() > 1)?;
        if b == a + 1 {
            // ベクトル場の名前だけ（引数と成分の数が同じもの）
            return (map.args.len() == map.comps.len()).then_some(Vector { comps: map.comps, args: Some(map.args), basis: false });
        }
        let given = t.split(a + 2, b - 1, &Tok::Comma);
        if given.len() != map.args.len() {
            return None;
        }
        let put: BTreeMap<String, String> = map.args.iter().cloned().zip(given.iter().map(|(p, q)| self.coefficient(t, *p, *q))).collect();
        let comps = map.comps.iter().map(|c| self.substitute(c, &put).ok()).collect::<Option<_>>()?;
        Some(Vector { comps, args: None, basis: false })
    }

    /// 形式 `f` の座標の上の成分。ベクトル場の引数は、座標の名前に替える
    fn along(&self, v: &Vector, f: &Form) -> Result<BTreeMap<Coord, String>, String> {
        let n = v.comps.len();
        let names = if v.basis {
            (n..n + 8).find_map(|n| self.ambient(f, n).ok()).ok_or("基本ベクトルの成分と座標の対応が決まりません（成分を (1, 0) のように書いてください）")?
        } else {
            self.ambient(f, n)?
        };
        let put: BTreeMap<String, String> = v.args.iter().flatten().zip(&names).filter(|(a, c)| **a != c.name()).map(|(a, c)| (a.clone(), c.written())).collect();
        let comps = v.comps.iter().map(|c| if put.is_empty() { Ok(c.clone()) } else { self.substitute(c, &put) });
        names.iter().cloned().zip(comps).map(|(k, c)| Ok((k, c?))).collect()
    }

    // ---- 座標の対応 ----

    /// 形式に出る座標（組と係数の文字）
    pub(super) fn used(&self, f: &Form) -> BTreeSet<Coord> {
        let mut out = f.coords();
        f.terms.values().for_each(|c| out.extend(self.letters(c, 0)));
        out
    }

    /// n 個の成分に当たる座標の並び。形式に出る文字を全部含む、ふつうの並び（x, y, z, w・x_1, …, x_n・r, θ, z・q, p など）
    pub(super) fn ambient(&self, f: &Form, n: usize) -> Result<Vec<Coord>, String> {
        let used = self.used(f);
        let list = |names: &[&str]| names.iter().map(|n| Coord::named(n)).collect::<Vec<_>>();
        let numbered = |stem: &str, n: usize| (1..=n).map(|k| Coord::named(&format!("{stem}{k}"))).collect::<Vec<_>>();
        let mut families: Vec<Vec<Coord>> = Vec::new();
        if n <= 4 {
            families.push(list(&["x", "y", "z", "w"][..n]));
        }
        families.push(numbered("x", n));
        // 文字 1 種類の番号つき y_1, …, y_n
        if let Some((stem, _)) = used.first().and_then(Coord::numbered) {
            families.push(numbered(stem, n));
        }
        if n % 2 == 0 {
            families.push([numbered("q", n / 2), numbered("p", n / 2)].concat());
        }
        let common: &[&[&str]] = &[&["q", "p"], &["u", "v"], &["s", "t"], &["r", "theta"], &["u", "v", "w"], &["r", "theta", "z"], &["r", "theta", "phi"], &["r", "phi", "theta"], &["t", "x", "y", "z"], &["t"], &["r"], &["s"], &["u"], &["theta"]];
        families.extend(common.iter().filter(|c| c.len() == n).map(|c| list(c)));
        // 書いた文字がちょうど n 個（t, x など）。(x, z) のように、途中の座標が抜けた組は、写像の成分がどれに当たるか決まらない
        let skipped = used.iter().all(|c| matches!(c.name().as_str(), "x" | "y" | "z" | "w")) || used.iter().all(|c| c.numbered().is_some());
        if used.len() == n && !skipped {
            families.push(used.iter().cloned().collect());
        }
        families.into_iter().find(|names| used.iter().all(|c| names.contains(c))).ok_or_else(|| {
            let shown: Vec<String> = used.iter().map(|c| crate::expand::screen_name(&c.name())).collect();
            format!("{n} 個の成分と、形式の座標（{}）の対応が決まりません", shown.join(", "))
        })
    }

    /// 座標などの文字に、式を同時に入れた文
    pub(super) fn substitute(&self, text: &str, put: &BTreeMap<String, String>) -> Result<String, String> {
        self.replace(text, put, 0)
    }

    fn replace(&self, text: &str, put: &BTreeMap<String, String>, depth: usize) -> Result<String, String> {
        if depth >= DEEP {
            return Err("定義が、自分自身を使っています".into());
        }
        let t = Text::read(text).ok_or_else(|| format!("式 {text} を読めません"))?;
        // 導関数・積分などの命令があれば、束縛の文字と混ざらないように、式の木の上で入れる
        if t.toks.iter().any(|t| matches!(t.tok, Tok::Op(_) | Tok::Prime)) {
            return self.replace_term(text, put);
        }
        let mut out = String::new();
        for k in 0..t.toks.len() {
            let name = t.var(k);
            if let Some(new) = name.and_then(|v| put.get(v)).filter(|_| t.tok(k + 1) != Some(&Tok::LParen) || self.sides(name.unwrap_or_default()).is_none_or(|s| s.0.is_empty())) {
                glue(&mut out, &format!("({new})"));
                continue;
            }
            match name.filter(|_| t.tok(k + 1) != Some(&Tok::LParen)).and_then(|v| self.sides(v)) {
                // 引数を書かない関数の名前 f は f(x,y)
                Some((args, _)) if !args.is_empty() => {
                    let args: Vec<String> = args.iter().map(|a| put.get(&crate::views::unwritten(a)).cloned().unwrap_or_else(|| a.to_string())).collect();
                    glue(&mut out, &format!("{}({})", t.slice(k, k + 1), args.join(",")));
                }
                // 座標の入った名前 c=x^2+y^2 は、右辺を開く
                Some((_, right)) if Text::read(right).is_some_and(|r| (0..r.toks.len()).any(|j| r.var(j).is_some_and(|v| put.contains_key(v) || self.sides(v).is_some()))) => {
                    glue(&mut out, &format!("({})", self.replace(right, put, depth + 1)?));
                }
                _ => glue(&mut out, &t.slice(k, k + 1)),
            }
        }
        Ok(out.trim().to_string())
    }

    fn replace_term(&self, text: &str, put: &BTreeMap<String, String>) -> Result<String, String> {
        let (mut term, assume) = self.term(text)?;
        let marks: Vec<String> = (0..put.len()).map(|k| format!("#f{k}")).collect();
        let change = |t: &crate::exact::term::Term, v: &str, e: &crate::exact::term::Term| crate::exact::diff::subst_checked(t, v, e).map_err(|_| format!("式 {text} の {v} に式を入れられません"));
        for (v, m) in put.keys().zip(&marks) {
            term = change(&term, v, &crate::exact::term::Term::Sym(m.clone()))?;
        }
        for (e, m) in put.values().zip(&marks) {
            term = change(&term, m, &self.term(e)?.0)?;
        }
        engine_text(&vanish::simple(&term, &assume)).ok_or_else(|| format!("式 {text} に文字を入れた式を書けません"))
    }

    /// 係数の文を、座標と決めていない 1 文字を文字のまま残した式に
    pub(crate) fn term(&self, text: &str) -> Result<(crate::exact::term::Term, crate::exact::assume::Assumptions), String> {
        let jets = self.jets(text)?;
        let text = jets.as_deref().unwrap_or(text);
        let mut free: Vec<String> = Vec::new();
        self.free_names(text, 0, &mut free);
        let text = self.valued(text, &crate::expand::current_defs(), 0);
        vanish::term_with(&text, self.params, &free)
    }

    /// 数を決めただけの行 c=5 は、計算エンジンの定義の表に入らない（画面ではスライダーになる）ので、値の文に替える
    fn valued(&self, text: &str, defs: &crate::expand::Defs, depth: usize) -> String {
        let Some(t) = Text::read(text).filter(|_| depth < DEEP) else { return text.to_string() };
        let value = |k: usize| t.var(k).filter(|v| defs.get(v).is_none() && !self.params.contains_key(*v)).and_then(|v| self.sides(v)).filter(|(a, _)| a.is_empty()).map(|s| s.1);
        if !(0..t.toks.len()).any(|k| value(k).is_some()) {
            return text.to_string();
        }
        let mut out = String::new();
        for k in 0..t.toks.len() {
            match value(k) {
                Some(right) => glue(&mut out, &format!("({})", self.valued(right, defs, depth + 1))),
                None => glue(&mut out, &t.slice(k, k + 1)),
            }
        }
        out.trim().to_string()
    }

    /// 文に出る、決めていない名前（座標と、定数と見る文字）。名前の行の右辺の中も
    fn free_names(&self, text: &str, depth: usize, out: &mut Vec<String>) {
        let Some(t) = Text::read(text).filter(|_| depth < DEEP) else { return };
        for v in (0..t.toks.len()).filter_map(|k| t.var(k)) {
            match self.sides(v) {
                Some((args, right)) if args.is_empty() => self.free_names(right, depth + 1, out),
                Some(_) => {}
                None if self.params.contains_key(v) || out.iter().any(|o| o == v) => {}
                None => out.push(v.to_string()),
            }
        }
    }

    /// 決めていない、座標でもない文字（定数と読んだもの）
    pub(crate) fn constants(&self, text: &str) -> Vec<String> {
        let mut free = Vec::new();
        self.free_names(text, 0, &mut free);
        free.retain(|v| !super::unknown::is_jet(v) && !self.is_unknown(v) && v != "d" && v != "∗" && !v.starts_with("iota") && self.coord(v).is_none());
        free
    }

    /// 整理した係数（0 の項は除く）。式のまま計算できない係数は、文のまま
    fn tidy(&self, f: Form) -> Form {
        let mut out = Form { terms: BTreeMap::new(), ..f.clone() };
        for (key, c) in f.terms {
            match self.term(&c).ok().map(|(t, a)| vanish::simple(&t, &a)) {
                Some(t) if t.is_zero() => {}
                Some(t) => {
                    out.terms.insert(key, engine_text(&t).unwrap_or(c));
                }
                None => {
                    out.terms.insert(key, c);
                }
            }
        }
        out
    }

    // ---- 点とベクトルを入れる ----

    /// 字句 `at` から始まる、点 `_(p)` とベクトルの組 `(v,w)`
    pub(super) fn application(&self, t: &Text, at: usize, b: usize) -> Option<Application> {
        let mut end = at;
        let mut point = None;
        if t.tok(at) == Some(&Tok::Sub) && t.tok(at + 1) == Some(&Tok::LParen) {
            let close = t.close(at + 1).filter(|e| *e < b)?;
            let v = self.arrow(t, at + 2, close, 0).filter(|v| v.args.is_none());
            // 座標が 1 つの形式の点 ω_(3)
            point = Some(v.unwrap_or_else(|| Vector { comps: vec![self.coefficient(t, at + 2, close)], args: None, basis: false }));
            end = close + 1;
        }
        let vectors = (t.tok(end) == Some(&Tok::LParen) && end < b).then(|| {
            let close = t.close(end).filter(|e| *e < b)?;
            let vs = t.split(end + 1, close, &Tok::Comma).into_iter().map(|(p, q)| self.arrow(t, p, q, 0)).collect::<Option<Vec<_>>>()?;
            Some((vs, close + 1))
        });
        // dx⟦5;-2⟧: 括弧の無い縦のベクトル 1 本
        let column = || {
            let close = t.close(end).filter(|e| t.tok(end) == Some(&Tok::LMat) && *e < b)?;
            Some((vec![self.arrow(t, end, close + 1, 0)?], close + 1))
        };
        match vectors.flatten().or_else(column) {
            Some((vs, end)) => Some(Application { point, vectors: Some(vs), end }),
            None => point.is_some().then_some(Application { point, vectors: None, end }),
        }
    }

    /// ベクトルを入れた形式（[`Book::applies`] が見つけたもの）の値の文
    pub(super) fn evaluation(&self, t: &Text, k: usize, b: usize, depth: usize) -> Result<String, String> {
        let end = self.primary(t, k, b, depth).ok_or("微分形式の式を読めません")?;
        let app = self.application(t, end, b).ok_or("ベクトルを読めません")?;
        let f = self.sum(t, k, end, depth)?;
        let vectors = app.vectors.unwrap_or_default();
        // 成分と座標の対応は、点を入れる前の形式の文字で決める
        let mut parts = vectors.iter().map(|v| self.along(v, &f)).collect::<Result<Vec<_>, _>>()?;
        let mut f = f;
        if let Some(p) = &app.point {
            let put = self.place(p, &f)?;
            f = self.at(&f, &put)?;
            for v in &mut parts {
                for c in v.values_mut() {
                    *c = self.substitute(c, &put)?;
                }
            }
        }
        Ok(format!("({})", f.applied(&parts)?))
    }

    fn place(&self, p: &Vector, f: &Form) -> Result<BTreeMap<String, String>, String> {
        Ok(self.along(p, f)?.into_iter().map(|(k, c)| (k.name(), c)).collect())
    }

    fn at(&self, f: &Form, put: &BTreeMap<String, String>) -> Result<Form, String> {
        let terms = f.terms.iter().map(|(k, c)| Ok((k.clone(), self.substitute(c, put)?))).collect::<Result<_, String>>()?;
        Ok(Form { terms, ..f.clone() })
    }

    /// 形式の後ろの点 `ω_(p)` を係数に入れる（ベクトルを書いていないとき）
    pub(super) fn pointed(&self, t: &Text, end: usize, b: usize, f: Form) -> Result<(Form, usize), String> {
        match self.application(t, end, b) {
            Some(Application { point: Some(p), vectors: None, end }) => {
                let put = self.place(&p, &f)?;
                Ok((self.at(&f, &put)?, end))
            }
            _ => {
                // ω(0,3) は、点の組でなくベクトルの並びに見える
                if t.tok(end) == Some(&Tok::LParen) && t.close(end).is_some_and(|e| e < b && t.split(end + 1, e, &Tok::Comma).len() > 1) {
                    return Err("形式に入れるベクトルは、ω((0, 3)) のように、成分を括弧でくくって書いてください".into());
                }
                Ok((f, end))
            }
        }
    }

    // ---- 演算 ----

    /// 字句 k から演算 `F^(∗)`・`(G∘F)^(∗)`・`{iota}_(X)` が始まり、後ろに働く相手があれば、相手の始まり
    pub(super) fn operator_end(&self, t: &Text, k: usize, b: usize) -> Option<usize> {
        let next = match t.tok(k)? {
            Tok::Var(v) if v.starts_with("iota") && !self.params.contains_key(v) && self.sides(v).is_none() => {
                if v == "iota" {
                    if t.tok(k + 1) != Some(&Tok::Sub) || t.tok(k + 2) != Some(&Tok::LParen) {
                        return None;
                    }
                    t.close(k + 2)? + 1
                } else {
                    k + 1
                }
            }
            Tok::Var(_) => starred(t, k + 1)?,
            Tok::LParen => starred(t, t.close(k)? + 1)?,
            _ => return None,
        };
        let operand = next < b && !matches!(t.tok(next)?, Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::RParen | Tok::Comma | Tok::Rel(_) | Tok::Sym(_));
        (operand && self.operator(t, k, next).is_some()).then_some(next)
    }

    fn operator(&self, t: &Text, k: usize, next: usize) -> Option<Operator> {
        if let Some(v) = t.var(k).filter(|v| v.starts_with("iota")) {
            let x = match v.strip_prefix("iota_") {
                Some(name) => {
                    let r = Text::read(&crate::views::written(name))?;
                    self.arrow(&r, 0, r.toks.len(), 0)?
                }
                None => self.arrow(t, k + 3, next - 1, 0)?,
            };
            return Some(Operator::Insert(x));
        }
        let end = if t.tok(k) == Some(&Tok::LParen) { t.close(k)? + 1 } else { k + 1 };
        self.map_in(t, k, end, 0).map(Operator::Pull)
    }

    /// 字句 k から始まる演算を、右の積（字句 b まで）に働かせる
    pub(super) fn operate(&self, t: &Text, k: usize, b: usize, depth: usize) -> Result<Form, String> {
        let next = self.operator_end(t, k, b).ok_or("微分形式の演算を読めません")?;
        let f = self.product(t, next, b, depth)?;
        match self.operator(t, k, next).ok_or("微分形式の演算を読めません")? {
            Operator::Insert(x) => f.contracted(&self.along(&x, &f)?),
            Operator::Pull(m) => self.pulled(&f, &m),
        }
    }

    /// 引き戻し $F^*\alpha$。写像の成分と、α の座標の対応は [`Book::ambient`]
    pub(super) fn pulled(&self, f: &Form, m: &Map) -> Result<Form, String> {
        let target = self.ambient(f, m.comps.len()).map_err(|e| format!("引き戻しの相手の座標が決まりません（{e}）"))?;
        self.pulled_to(f, m, &target)
    }

    /// 写像の成分が、α の座標 `target` に順に当たる引き戻し
    pub(super) fn pulled_to(&self, f: &Form, m: &Map, target: &[Coord]) -> Result<Form, String> {
        if let Some(a) = m.args.iter().find(|a| self.params.contains_key(*a)) {
            return Err(format!("写像の引数 {a} と同じ名前のスライダーがあります。どちらかの名前を変えてください"));
        }
        m.args.iter().for_each(|a| self.declare(a));
        let put: BTreeMap<String, String> = target.iter().map(Coord::name).zip(m.comps.iter().cloned()).collect();
        let args: BTreeSet<Coord> = m.args.iter().map(|a| Coord::named(a)).collect();
        // dF_i。成分に出る文字のうち、写像の引数だけが動く
        let slopes: BTreeMap<Coord, Form> = target
            .iter()
            .zip(&m.comps)
            .map(|(k, c)| {
                let mut d = self.derivative(&Form::scalar(c))?;
                d.terms.retain(|key, _| args.contains(&key[0]));
                Ok((k.clone(), d))
            })
            .collect::<Result<_, String>>()?;
        let mut moved = Form { terms: BTreeMap::new(), ..f.clone() };
        for (key, c) in &f.terms {
            moved.terms.insert(key.clone(), self.substitute(c, &put)?);
        }
        if !f.tensor {
            let rows = slopes.into_iter().map(|(k, d)| (k, d.terms.into_iter().map(|(key, c)| (key[0].clone(), c)).collect())).collect();
            return Ok(self.tidy(moved.pulled(&rows, &args.into_iter().collect::<Vec<_>>())?));
        }
        let mut out = Form { terms: BTreeMap::new(), ..f.clone() };
        for (key, c) in &moved.terms {
            let part = key.iter().try_fold(Form::scalar(c), |part, k| part.tensored(&slopes[k]))?;
            part.terms.into_iter().for_each(|(k, c)| out.put(k, c));
        }
        Ok(self.tidy(out))
    }
}

/// 字句 `at` から `^(∗)`・`^∗`・`^(⋆)` が続くなら、その終わり
fn starred(t: &Text, at: usize) -> Option<usize> {
    let star = |k: usize| matches!(t.tok(k), Some(Tok::Sym('⋆') | Tok::Ast)) || t.var(k) == Some("∗");
    // `^(⋆)` は、代数の演算の無い式では、読む前に `^(*)` に替わる
    let star = |k: usize| star(k) || t.tok(at + 1) == Some(&Tok::LParen) && t.tok(k) == Some(&Tok::Star);
    match (t.tok(at)?, t.tok(at + 1)?) {
        (Tok::Caret, Tok::LParen) if star(at + 2) && t.tok(at + 3) == Some(&Tok::RParen) => Some(at + 4),
        (Tok::Caret, _) if star(at + 1) => Some(at + 2),
        _ => None,
    }
}

/// 式を、読み戻せる計算エンジンの文に（文字は `x_1`・`{alpha}` の書き方で）。書けない関数があれば None
pub(crate) fn engine_text(t: &crate::exact::term::Term) -> Option<String> {
    use crate::exact::term::Term;
    let mut vars = Vec::new();
    crate::exact::solve::collect_syms(t, &mut vars);
    let mut t = t.clone();
    for v in vars {
        let w = crate::views::written(&v);
        if w != v {
            t = crate::exact::diff::subst_checked(&t, &v, &Term::Sym(w)).ok()?;
        }
    }
    Some(crate::exact::latex::to_engine(&t)).filter(|s| !s.contains('?'))
}
