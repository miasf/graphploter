//! 微分形式の持ち方と、座標の並び・∧・⊗・点での値の計算（文書 39 の WF0・WF1）。
//!
//! - 座標は名前そのもの（[`Coord`]）。並び（向き）は、$x,y,z,w$・$r,s,t,u,v,\theta,\varphi$・$q,p$ の順、番号つき $x_1,x_2,\dots$ は番号の順、
//!   ほかの文字（自分で決めた写像の引数など）は、その後ろに英字の順
//! - 形式は「座標の組（小さい順）→ 係数の文」。$\otimes$ でできた 2 階以上の式（[`Form::tensor`]）だけは、組を並べ替えずに書いた順のまま持つ
//! - 次数の混じった形式は、長さの違う組を 1 つの表に持つだけ

use std::collections::{BTreeMap, BTreeSet};

/// 座標の並びの元になる文字（この順に並べる）
const STEMS: [&str; 13] = ["x", "y", "z", "w", "r", "s", "t", "u", "v", "theta", "phi", "q", "p"];
/// 文書 36 からある座標の文字の数。この文字は、名前の行があっても座標と読む
const OLD: usize = 11;

/// 座標 1 つ。大小は、向きを決める並びの順
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Coord {
    rank: usize,
    stem: String,
    number: Option<u64>,
}

impl Coord {
    /// どの式でも座標と読む文字（`x`・`x1`・`theta`・`q2`）
    pub(crate) fn standard(name: &str) -> Option<Coord> {
        let c = Coord::named(name);
        (c.rank < STEMS.len()).then_some(c)
    }

    /// 座標と決めた名前（写像の引数など）
    pub(crate) fn named(name: &str) -> Coord {
        let cut = name.len() - name.bytes().rev().take_while(u8::is_ascii_digit).count();
        let (stem, digits) = name.split_at(cut);
        let number = digits.parse().ok();
        let rank = STEMS.iter().position(|s| *s == stem).unwrap_or(STEMS.len());
        Coord { rank, stem: stem.into(), number }
    }

    pub(crate) fn name(&self) -> String {
        match self.number {
            Some(n) => format!("{}{n}", self.stem),
            None => self.stem.clone(),
        }
    }

    /// 計算エンジンの文での書き方（`x_1`・`theta`）
    pub(crate) fn written(&self) -> String {
        crate::views::written(&self.name())
    }

    /// 空間の座標 x, y, z の番号
    pub(crate) fn axis(&self) -> Option<usize> {
        (self.number.is_none() && self.rank < 3).then_some(self.rank)
    }

    pub(crate) fn numbered(&self) -> Option<(&str, u64)> {
        Some((&self.stem, self.number?))
    }
}

/// 名前の行があっても座標と読む文字か
pub(super) fn reserved(name: &str) -> bool {
    STEMS[..OLD].contains(&name)
}

/// 微分形式: 座標の組（小さい順）→ 係数（計算エンジンの文）。0 次は空の組
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Form {
    /// 次数。混じった形式ではいちばん高いもの（項の無い形式でも、書いた式の次数）
    pub degree: usize,
    /// $\otimes$ でできた式: 組は書いた順のまま（同じ座標が 2 度あってもよい）
    pub tensor: bool,
    /// 次数の違う項を足した式
    pub mixed: bool,
    pub terms: BTreeMap<Vec<Coord>, String>,
}

pub(super) fn times(a: &str, b: &str) -> String {
    match (a, b) {
        ("1", c) | (c, "1") => c.to_string(),
        _ => format!("({a})*({b})"),
    }
}

fn negative(c: &str) -> String {
    format!("-({c})")
}

/// 2 つの組をつなげて小さい順に並べた組と、入れ替えの回数が奇数か。同じ座標があれば None（$dx\wedge dx=0$）
pub(super) fn ordered(a: &[Coord], b: &[Coord]) -> Option<(Vec<Coord>, bool)> {
    let mut all = [a, b].concat();
    let mut odd = false;
    for i in 1..all.len() {
        let mut j = i;
        while j > 0 && all[j - 1] > all[j] {
            all.swap(j - 1, j);
            odd = !odd;
            j -= 1;
        }
    }
    all.windows(2).all(|w| w[0] != w[1]).then_some((all, odd))
}

/// 並べ替えの全部と、奇数回の入れ替えか
fn arrangements(items: &[Coord]) -> Vec<(Vec<Coord>, bool)> {
    if items.is_empty() {
        return vec![(Vec::new(), false)];
    }
    let mut out = Vec::new();
    for k in 0..items.len() {
        let mut rest = items.to_vec();
        let first = rest.remove(k);
        for (tail, odd) in arrangements(&rest) {
            out.push((std::iter::once(first.clone()).chain(tail).collect(), odd != (k % 2 == 1)));
        }
    }
    out
}

impl Form {
    pub(super) fn scalar(text: &str) -> Form {
        Form { terms: BTreeMap::from([(Vec::new(), text.to_string())]), ..Default::default() }
    }

    pub(super) fn single(k: Coord) -> Form {
        Form { degree: 1, terms: BTreeMap::from([(vec![k], "1".to_string())]), ..Default::default() }
    }

    pub(super) fn put(&mut self, key: Vec<Coord>, coef: String) {
        let new = match self.terms.remove(&key) {
            Some(old) => format!("{old}+({coef})"),
            None => coef,
        };
        self.terms.insert(key, new);
    }

    pub(super) fn scaled(&self, by: &str) -> Form {
        Form { terms: self.terms.iter().map(|(k, c)| (k.clone(), times(by, c))).collect(), ..self.clone() }
    }

    /// 0 と書いた式か（どの次数にも足せる）
    fn nothing(&self) -> bool {
        self.terms.values().all(|c| c.trim_matches(['(', ')', '-', ' ']) == "0")
    }

    /// 足し算。次数が違えば、混じった形式
    pub(super) fn plus(self, other: Form) -> Result<Form, String> {
        if self.degree != other.degree {
            if other.nothing() {
                return Ok(self);
            }
            if self.nothing() {
                return Ok(other);
            }
        }
        let (a, b) = match (self.tensor, other.tensor) {
            (true, false) => (self, other.as_tensor()?),
            (false, true) => (self.as_tensor()?, other),
            _ => (self, other),
        };
        let mut out = Form { degree: a.degree.max(b.degree), mixed: a.mixed || b.mixed || a.degree != b.degree, ..a };
        b.terms.into_iter().for_each(|(k, c)| out.put(k, c));
        Ok(out)
    }

    pub(crate) fn minus(self, other: Form) -> Result<Form, String> {
        self.plus(other.scaled("-1"))
    }

    pub(super) fn wedge(&self, other: &Form) -> Result<Form, String> {
        if self.tensor || other.tensor {
            return Err("⊗ でできた式は、∧ の因子に書けません（∧ は交代な形式どうしの積です）".into());
        }
        let mut out = Form { degree: self.degree + other.degree, mixed: self.mixed || other.mixed, ..Default::default() };
        for (a, f) in &self.terms {
            for (b, g) in &other.terms {
                if let Some((key, odd)) = ordered(a, b) {
                    let c = times(f, g);
                    out.put(key, if odd { negative(&c) } else { c });
                }
            }
        }
        Ok(out)
    }

    /// $\alpha\otimes\beta$（$dx\otimes dx\ne0$）
    pub(super) fn tensored(&self, other: &Form) -> Result<Form, String> {
        let (a, b) = (self.as_tensor()?, other.as_tensor()?);
        let mut out = Form { degree: a.degree + b.degree, tensor: true, mixed: a.mixed || b.mixed, ..Default::default() };
        for (k, f) in &a.terms {
            for (l, g) in &b.terms {
                out.put([k.as_slice(), l].concat(), times(f, g));
            }
        }
        Ok(out)
    }

    /// 交代な形式を ⊗ で書いた式: $dx\wedge dy=dx\otimes dy-dy\otimes dx$
    pub(super) fn as_tensor(&self) -> Result<Form, String> {
        if self.tensor {
            return Ok(self.clone());
        }
        if self.degree > 6 {
            return Err(format!("{} 次の形式は、⊗ に開くと項が多すぎます", self.degree));
        }
        let mut out = Form { tensor: true, terms: BTreeMap::new(), ..self.clone() };
        for (key, c) in &self.terms {
            for (k, odd) in arrangements(key) {
                out.put(k, if odd { negative(c) } else { c.clone() });
            }
        }
        Ok(out)
    }

    /// 組に出る座標
    pub(crate) fn coords(&self) -> BTreeSet<Coord> {
        self.terms.keys().flatten().cloned().collect()
    }

    /// 項の次数（小さい順）
    pub(crate) fn degrees(&self) -> Vec<usize> {
        self.terms.keys().map(Vec::len).collect::<BTreeSet<_>>().into_iter().collect()
    }

    /// 挿入 $\iota_X$: $\iota_X(dx_{i_1}\wedge\dots\wedge dx_{i_k})=\sum_j(-1)^{j-1}X_{i_j}\,dx_{i_1}\wedge\dots\widehat{dx_{i_j}}\dots$。`x` は座標ごとの X の成分（無い座標は 0）
    pub(super) fn contracted(&self, x: &BTreeMap<Coord, String>) -> Result<Form, String> {
        if self.tensor {
            return Err("ι_X は、∧ で書いた微分形式に使ってください（⊗ の式には、どの場所に入れるかが決まりません）".into());
        }
        let mut out = Form { degree: self.degree.saturating_sub(1), mixed: self.mixed, ..Default::default() };
        for (key, c) in &self.terms {
            for (j, k) in key.iter().enumerate() {
                let Some(v) = x.get(k) else { continue };
                let mut rest = key.clone();
                rest.remove(j);
                let c = times(c, v);
                out.put(rest, if j % 2 == 1 { negative(&c) } else { c });
            }
        }
        Ok(out)
    }

    /// ベクトルを入れた値の文。`vs` は、座標ごとの成分。交代な形式は小行列式、⊗ の式は成分の積
    pub(super) fn applied(&self, vs: &[BTreeMap<Coord, String>]) -> Result<String, String> {
        if self.mixed {
            return Err("次数の混じった形式には、ベクトルを入れられません（次数ごとに分けてください）".into());
        }
        if vs.len() != self.degree {
            return Err(format!("{} 次の形式には、ベクトルを {} 本入れてください（{} 本あります）", self.degree, self.degree, vs.len()));
        }
        let at = |v: &BTreeMap<Coord, String>, k: &Coord| v.get(k).cloned().unwrap_or_else(|| "0".into());
        let mut parts = Vec::new();
        for (key, c) in &self.terms {
            let value = if self.tensor {
                key.iter().zip(vs).map(|(k, v)| format!("({})", at(v, k))).collect::<Vec<_>>().join("*")
            } else {
                determinant(&key.iter().map(|k| vs.iter().map(|v| at(v, k)).collect()).collect::<Vec<_>>())
            };
            parts.push(times(c, if value.is_empty() { "1" } else { &value }));
        }
        Ok(if parts.is_empty() { "0".into() } else { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("+") })
    }
}

/// 成分の文の行列式（1 行目で展開）
pub(super) fn determinant(rows: &[Vec<String>]) -> String {
    match rows {
        [] => "1".into(),
        [r] => format!("({})", r[0]),
        [first, rest @ ..] => {
            let mut out = Vec::new();
            for (j, a) in first.iter().enumerate().filter(|(_, a)| a.as_str() != "0") {
                let minor: Vec<Vec<String>> = rest.iter().map(|r| r.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, c)| c.clone()).collect()).collect();
                out.push(format!("{}({a})*({})", if j % 2 == 1 { "-" } else { "" }, determinant(&minor)));
            }
            if out.is_empty() { "0".into() } else { out.join("+").replace("+-", "-") }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(names: &[&str]) -> Vec<Coord> {
        names.iter().map(|n| Coord::named(n)).collect()
    }

    #[test]
    fn coordinates_have_one_order() {
        let mut names = ["p", "x10", "a", "y", "x2", "theta", "x", "q", "w", "b1"].map(Coord::named).to_vec();
        names.sort();
        assert_eq!(names.iter().map(Coord::name).collect::<Vec<_>>(), ["x", "x2", "x10", "y", "w", "theta", "q", "p", "a", "b1"]);
        assert!(Coord::standard("x7").is_some() && Coord::standard("q").is_some() && Coord::standard("a").is_none() && Coord::standard("alpha").is_none());
    }

    #[test]
    fn a_wedge_is_sorted_with_its_sign() {
        assert_eq!(ordered(&key(&["z"]), &key(&["x", "y"])), Some((key(&["x", "y", "z"]), false)));
        assert_eq!(ordered(&key(&["y"]), &key(&["x", "z"])), Some((key(&["x", "y", "z"]), true)));
        assert_eq!(ordered(&key(&["y"]), &key(&["x", "y"])), None);
        assert_eq!(ordered(&key(&["x10"]), &key(&["x2"])), Some((key(&["x2", "x10"]), true)));
    }

    #[test]
    fn a_wedge_opens_to_signed_tensors() {
        let f = Form::single(Coord::named("x")).wedge(&Form::single(Coord::named("y"))).unwrap().as_tensor().unwrap();
        assert_eq!(f.terms, BTreeMap::from([(key(&["x", "y"]), "1".to_string()), (key(&["y", "x"]), "-(1)".to_string())]));
    }

    #[test]
    fn a_determinant_is_expanded_along_the_first_row() {
        let m = |rows: &[&[&str]]| determinant(&rows.iter().map(|r| r.iter().map(|c| c.to_string()).collect()).collect::<Vec<_>>());
        assert_eq!(m(&[&["1", "2"], &["3", "4"]]), "(1)*((4))-(2)*((3))");
        assert_eq!(m(&[&["0", "0"], &["3", "4"]]), "0");
    }
}
