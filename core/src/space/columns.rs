//! 縦のベクトルで書いた写像 $\varphi\begin{pmatrix}x\\y\end{pmatrix}=2x-5y$ と、その値 $\varphi\begin{pmatrix}3\\1\end{pmatrix}$ を、
//! ふつうの書き方 $\varphi(x,y)=2x-5y$・$\varphi(3,1)$ に直す（文書 37 の LN5）。直した後は、どちらで書いても同じ道。
//!
//! 名前の後ろの縦のベクトルを引数と読むのは、その名前を「違う文字だけの縦のベクトル」で決めた行か、同じ数の引数の関数・写像の行が
//! あるときだけ。行列 A の $A\begin{pmatrix}x\\y\end{pmatrix}$ は、今までどおり積

use std::collections::BTreeMap;

use super::{definition, maps, named_text, tidy, words, Def};
use crate::eval::Params;
use crate::views::{matching, split_outside, written};

/// 名前の後ろに縦のベクトルがあるかもしれないか（字の並びだけ）
pub(super) fn maybe(line: &str) -> bool {
    line.contains('⟦') && line.contains(';')
}

/// 文 `⟦a;b⟧`（1 列）の成分
fn column(t: &str) -> Option<Vec<String>> {
    let t = t.trim();
    let cs: Vec<char> = t.chars().collect();
    if cs.first() != Some(&'⟦') || matching(&cs, 0) != Some(cs.len() - 1) {
        return None;
    }
    let inner: String = cs[1..cs.len() - 1].iter().collect();
    let rows = split_outside(&inner, ';')?;
    (rows.len() > 1 && rows.iter().all(|r| split_outside(&r.text, ',').is_some_and(|v| v.len() == 1))).then(|| rows.into_iter().map(|r| tidy(&r.text)).collect())
}

/// 縦のベクトルで決めた写像の行なら、名前と引数の数・ふつうの書き方の行
fn declared(line: &str) -> Option<(String, usize, String)> {
    let sides = split_outside(line, '=')?;
    let [left, right] = sides.as_slice() else { return None };
    let left = tidy(&left.text);
    let at = left.find('⟦')?;
    let name = named_text(&left[..at])?;
    let args = column(&left[at..])?;
    let letters: Vec<String> = args.iter().map(|a| named_text(a)).collect::<Option<_>>()?;
    let used = words(&right.text);
    let distinct = letters.iter().enumerate().all(|(k, n)| !letters[..k].contains(n) && *n != name);
    if !distinct || !letters.iter().any(|n| used.contains(n)) {
        return None;
    }
    let body = column(&right.text).map_or_else(|| tidy(&right.text), |v| format!("({})", v.join(",")));
    Some((name.clone(), args.len(), format!("{}({})={body}", written(&name), args.join(","))))
}

/// 一覧の文を、ふつうの書き方に。返すのは、行ごとの新しい文（変わらなければ None）
pub(super) struct Columns {
    /// 名前 → 引数の数
    maps: BTreeMap<String, usize>,
}

impl Columns {
    pub fn new<'a>(lines: impl Iterator<Item = &'a str> + Clone, params: &Params) -> Option<Columns> {
        if !lines.clone().any(maybe) {
            return None;
        }
        let mut maps = BTreeMap::new();
        let mut values = Vec::new();
        for l in lines.clone() {
            match definition(l) {
                Some((n, Def::Function(p, _))) => { maps.entry(n).or_insert(p.len()); }
                Some((n, Def::Value(_))) => values.push(n),
                None => {}
            }
            if let Some((n, d)) = maps::declaration(l) {
                maps.entry(n).or_insert(d.vars.len().max(1));
            }
        }
        for l in lines {
            // 行列 A を決めた行があれば、A⟦x;y⟧=… は方程式
            if let Some((n, k, _)) = declared(l).filter(|d| !values.contains(&d.0) && !params.contains_key(&d.0)) {
                maps.entry(n).or_insert(k);
            }
        }
        maps.retain(|n, _| !values.contains(n));
        (!maps.is_empty()).then_some(Columns { maps })
    }

    pub fn rewrite(&self, line: &str) -> Option<String> {
        if !maybe(line) {
            return None;
        }
        if let Some((_, _, t)) = declared(line).filter(|d| self.maps.contains_key(&d.0)) {
            return Some(t);
        }
        let mut out = tidy(line);
        let before = out.clone();
        for (name, size) in &self.maps {
            let w = written(name);
            let mut from = 0;
            while let Some(k) = out[from..].find(&w).map(|k| from + k) {
                let rest = &out[k + w.len()..];
                from = k + w.len();
                if out[..k].chars().last().is_some_and(|c| c == '{' || c == '@' || w.len() > 1 && c.is_alphanumeric()) {
                    continue;
                }
                let rest = rest.trim_start();
                // φ⟦3;1⟧ か φ(⟦3;1⟧)
                let cs: Vec<char> = rest.chars().collect();
                let Some(end) = matches!(cs.first(), Some('⟦' | '(')).then(|| matching(&cs, 0)).flatten() else { continue };
                let whole: String = cs[..=end].iter().collect();
                let inner = if cs[0] == '(' { cs[1..end].iter().collect() } else { whole.clone() };
                let Some(args) = column(&inner) else { continue };
                let new = if args.len() == *size { format!("({})", args.join(",")) } else if *size == 1 { format!("(⟦{}⟧)", args.join(";")) } else { continue };
                let tail: String = cs[end + 1..].iter().collect();
                out = format!("{}{new}{tail}", &out[..k + w.len()]);
            }
        }
        (out != before).then_some(out)
    }
}
