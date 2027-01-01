//! 決めていない係数の関数 $\omega=P(x,y)\,dx+Q(x,y)\,dy$（文書 39 の WF2）。
//!
//! 決めていない $P(x,y)$ とその偏微分 $P_x$・$P_{xy}$ を、別々の文字（[`jet`]）に置いて、記号のまま比べる。偏微分の順は入れ替えてよい
//! （なめらかと仮定し、行の下に書く）。係数の差が文字のまま 0 なら真。残れば「一般には成り立たない」と言い、成り立たない関数の例を 1 つ探す。

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::algebra::Coord;
use super::read::{glue, Book, Text, DEEP};
use crate::exact::diff::{diff, subst_checked};
use crate::exact::term::{add, mul, Term};
use crate::parser::Tok;

const HEAD: &str = "jet_";

/// 関数 P の、`by` で偏微分した値の文字（`jet_P_x_y`。`by` は座標の順）
fn jet(name: &str, by: &[Coord]) -> String {
    let mut by = by.to_vec();
    by.sort();
    std::iter::once(format!("{HEAD}{name}")).chain(by.iter().map(Coord::name)).collect::<Vec<_>>().join("_")
}

/// 文字が [`jet`] なら、関数の名前と、偏微分した座標
fn split(v: &str) -> Option<(&str, Vec<Coord>)> {
    let mut parts = v.strip_prefix(HEAD)?.split('_');
    Some((parts.next()?, parts.map(Coord::named).collect()))
}

/// 画面の書き方 `P`・`P_xy`
pub(crate) fn shown(v: &str) -> Option<String> {
    let (name, by) = split(v)?;
    let by: String = by.iter().map(Coord::name).collect();
    Some(if by.is_empty() { name.to_string() } else { format!("{name}_{by}") })
}

pub(super) fn is_jet(v: &str) -> bool {
    v.starts_with(HEAD)
}

impl Book<'_> {
    /// 決めていない関数の名前と引数を、文と、文が使う名前の行から集める。`P(x,y)` と書いたものと、形式の係数に置いた大文字 1 つ（引数は、行の座標の全部）
    pub(super) fn survey(&self, text: &str) {
        let mut seen: Vec<String> = Vec::new();
        let mut todo = vec![text.to_string()];
        let mut bare: Vec<String> = Vec::new();
        let mut coords: Vec<Coord> = Vec::new();
        // 確率微分方程式 dX_t = −X_t dt + dW_t の X・W のように、d の付く名前は、係数の関数でない
        let mut moved: Vec<String> = Vec::new();
        while let Some(s) = todo.pop() {
            let Some(t) = Text::read(&s).filter(|_| seen.len() < 8 * DEEP) else { continue };
            for k in 0..t.toks.len() {
                let Some(v) = t.var(k) else { continue };
                if t.var(k.wrapping_sub(1)) == Some("d") {
                    coords.extend(self.coord(v));
                    moved.push(v.to_string());
                }
                // Δ_H の H は、関数でなく記号の名前
                if v == "H" && k > 1 && matches!(t.tok(k - 2), Some(Tok::Op(o)) if o == "fdiff") {
                    continue;
                }
                if self.params.contains_key(v) || self.coord(v).is_some() || matches!(v, "d" | "e" | "i" | "T") || !v.starts_with(|c: char| c.is_ascii_alphabetic()) {
                    continue;
                }
                if let Some((_, right)) = self.sides(v) {
                    if !seen.iter().any(|n| n == v) {
                        seen.push(v.to_string());
                        todo.push(right.to_string());
                    }
                    continue;
                }
                let one = v.chars().count() == 1;
                let usual = one && (v.starts_with(|c: char| c.is_uppercase()) || matches!(v, "f" | "g" | "h")) || matches!(v, "phi" | "psi");
                // f(x)・f'(x)
                let open = (k + 1..t.toks.len()).find(|j| t.tok(*j) != Some(&Tok::Prime)).unwrap_or(k + 1);
                if t.tok(open) == Some(&Tok::LParen) {
                    let Some(end) = t.close(open) else { continue };
                    let args: Option<Vec<Coord>> = t.split(open + 1, end, &Tok::Comma).into_iter().map(|(a, b)| self.coord(t.var(a).filter(|_| b == a + 1)?)).collect();
                    if let Some(args) = args.filter(|a| one && (usual || a.len() > 1)) {
                        self.unknown.borrow_mut().entry(v.to_string()).or_insert(args);
                    }
                } else if usual && v.starts_with(|c: char| c.is_uppercase()) && t.tok(k + 1) != Some(&Tok::Caret) {
                    bare.push(v.to_string());
                }
            }
        }
        coords.sort();
        coords.dedup();
        if !coords.is_empty() {
            for v in bare.into_iter().filter(|v| !moved.contains(v)) {
                self.unknown.borrow_mut().entry(v).or_insert_with(|| coords.clone());
            }
        }
    }

    pub(super) fn is_unknown(&self, name: &str) -> bool {
        self.unknown.borrow().contains_key(name)
    }

    /// 決めていない関数の名前（文に出たもの）
    pub(crate) fn unknowns(&self) -> Vec<String> {
        self.unknown.borrow().keys().cloned().collect()
    }

    /// 決めていない関数 `P(x,y)`・`P_(x)`・`@diff(x) P` を [`jet`] の文字に替えた文
    pub(super) fn jets(&self, text: &str) -> Result<Option<String>, String> {
        if self.unknown.borrow().is_empty() {
            return Ok(None);
        }
        let Some(t) = Text::read(text) else { return Ok(None) };
        let n = t.toks.len();
        let mut out = String::new();
        let mut changed = false;
        let mut k = 0;
        while k < n {
            // @diff(x) @diff(y) P
            let mut by: Vec<Coord> = Vec::new();
            let mut j = k;
            while matches!(t.tok(j), Some(Tok::Op(o)) if o == "diff") {
                let Some(end) = t.close(j + 1) else { break };
                let Some(c) = t.var(j + 2).and_then(|v| self.coord(v)) else { break };
                let times = if t.tok(j + 3) == Some(&Tok::Comma) { if let Some(Tok::Num(v)) = t.tok(j + 4) { *v as usize } else { break } } else { 1 };
                by.extend(std::iter::repeat_n(c, times));
                j = end + 1;
            }
            if let Some(name) = t.var(j).filter(|v| self.is_unknown(v)) {
                let mut end = j + 1;
                if t.tok(end) == Some(&Tok::Sub) && t.tok(end + 1) == Some(&Tok::LParen) {
                    let close = t.close(end + 1).ok_or("括弧が閉じていません")?;
                    let marks: Option<Vec<Coord>> = (end + 2..close).filter(|i| t.toks[*i].tok != Tok::Comma).map(|i| self.coord(t.var(i)?)).collect();
                    by.extend(marks.ok_or_else(|| format!("{name} の偏微分の文字を読めません"))?);
                    end = close + 1;
                }
                let args = self.unknown.borrow()[name].clone();
                // 1 変数の導関数 f'(x)・f''(x)
                while let (Some(Tok::Prime), [x]) = (t.tok(end), args.as_slice()) {
                    by.push(x.clone());
                    end += 1;
                }
                if t.tok(end) == Some(&Tok::LParen) && end < n {
                    let close = t.close(end).ok_or("括弧が閉じていません")?;
                    let given: Vec<Option<Coord>> = t.split(end + 1, close, &Tok::Comma).into_iter().map(|(a, b)| self.coord(t.var(a).filter(|_| b == a + 1)?)).collect();
                    if given.iter().flatten().eq(args.iter()) && given.len() == args.len() {
                        end = close + 1;
                    } else if given.len() == args.len() {
                        return Err(format!("{name} の式が決まっていないので、ほかの点での値 {} は計算できません", t.slice(j, close + 1)));
                    }
                }
                changed = true;
                if by.iter().any(|c| !args.contains(c)) {
                    glue(&mut out, "0");
                } else {
                    glue(&mut out, &format!("{{{}}}", jet(name, &by)));
                }
                k = end;
                continue;
            }
            if j > k && (j..n).any(|i| t.var(i).is_some_and(|v| self.is_unknown(v) || is_jet(v))) {
                return Err("決めていない関数の入った式の偏微分は、展開した形（P_x など）で書いてください".into());
            }
            glue(&mut out, &t.slice(k, k + 1));
            k += 1;
        }
        Ok(changed.then(|| out.trim().to_string()))
    }

    /// 決めていない関数の入った係数の、座標ごとの偏微分（連鎖律。入っていなければ None）
    pub(super) fn jet_slopes(&self, c: &str) -> Result<Option<Vec<(Coord, String)>>, String> {
        let text = self.jets(c)?.unwrap_or_else(|| c.to_string());
        if !text.contains(HEAD) {
            return Ok(None);
        }
        let (t, _) = self.term(&text)?;
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(&t, &mut vars);
        let unknown = self.unknown.borrow().clone();
        let mut coords = self.letters(&text, 0);
        vars.iter().filter_map(|v| split(v)).for_each(|(n, _)| coords.extend(unknown.get(n).into_iter().flatten().cloned()));
        let stop = |_| "決めていない関数の入った係数を、偏微分できません".to_string();
        let mut out = Vec::new();
        for k in coords {
            let mut parts = vec![diff(&t, &k.name()).map_err(stop)?];
            for v in &vars {
                let Some((name, by)) = split(v).filter(|(n, _)| unknown.get(*n).is_some_and(|a| a.contains(&k))) else { continue };
                parts.push(mul(vec![diff(&t, v).map_err(stop)?, Term::Sym(jet(name, &[by.as_slice(), std::slice::from_ref(&k)].concat()))]));
            }
            let slope = add(parts);
            if !slope.is_zero() {
                out.push((k, super::engine_text(&slope).ok_or("決めていない関数の偏微分を書けません")?));
            }
        }
        Ok(Some(out))
    }

    /// 係数の差 `t`（[`jet`] の入った式）が 0 にならない関数の例: 関数の式と、差
    pub(crate) fn counterexample(&self, t: &Term) -> Option<(String, Term)> {
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(t, &mut vars);
        let mut names: Vec<String> = Vec::new();
        for (n, _) in vars.iter().filter_map(|v| split(v)) {
            if !names.iter().any(|m| m == n) {
                names.push(n.to_string());
            }
        }
        let unknown = self.unknown.borrow();
        // 試す関数: 0・1・x・y・xy・x²・y²
        let tries = |n: &str| -> Vec<(String, Term)> {
            let args = &unknown[n];
            let sym = |c: &Coord| Term::Sym(c.name());
            let show = |c: &Coord| crate::expand::screen_name(&c.name());
            let mut out = vec![("0".to_string(), Term::zero()), ("1".to_string(), Term::int(1))];
            out.extend(args.iter().map(|c| (show(c), sym(c))));
            for (i, a) in args.iter().enumerate() {
                out.extend(args[i..].iter().map(|b| if a == b { (format!("{}²", show(a)), mul(vec![sym(a), sym(a)])) } else { (format!("{}{}", show(a), show(b)), mul(vec![sym(a), sym(b)])) }));
            }
            out
        };
        let lists: Vec<Vec<(String, Term)>> = names.iter().map(|n| tries(n)).collect();
        let total: usize = lists.iter().map(Vec::len).product();
        // 簡単な組（0 の多いもの）から
        let mut picks: Vec<Vec<usize>> = (0..total.min(4096)).map(|mut i| lists.iter().map(|l| { let k = i % l.len(); i /= l.len(); k }).collect()).collect();
        picks.sort_by_key(|p| (p.iter().filter(|k| **k > 0).count(), p.iter().sum::<usize>()));
        for pick in picks {
            let mut now = t.clone();
            for v in &vars {
                let Some((n, by)) = split(v) else { continue };
                let i = names.iter().position(|m| m == n)?;
                let mut f = lists[i][pick[i]].1.clone();
                for c in &by {
                    f = diff(&f, &c.name()).ok()?;
                }
                now = subst_checked(&now, v, &f).ok()?;
            }
            let now = crate::exact::vanish::simple(&now, &Default::default());
            if !now.is_zero() {
                let text = names.iter().zip(&pick).zip(&lists).map(|((n, k), l)| format!("{n} = {}", l[*k].0)).collect::<Vec<_>>().join("、");
                return Some((text, now));
            }
        }
        None
    }

    /// 決めていない関数の文字を、画面の書き方の文字に替えた式
    pub(crate) fn readable(t: &Term) -> Term {
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(t, &mut vars);
        let names: BTreeMap<String, String> = vars.into_iter().filter_map(|v| Some((v.clone(), shown(&v)?))).collect_tree();
        names.iter().fold(t.clone(), |t, (v, s)| subst_checked(&t, v, &Term::Sym(s.clone())).unwrap_or(t))
    }
}
