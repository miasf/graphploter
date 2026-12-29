//! 影と実の断面を、図の側（`views/complex_zeros.rs`）が点ごとに使う形で。中身の計算は画面の頼み（[`super::answer`]）と同じ

use super::pol::Pol;
use super::project::R;
use super::solve::{classify, Ctx, Kind};
use super::*;
use crate::eval::Params;

/// どこまで決まったか
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    /// 式で決まった
    Found,
    /// 空と示せた
    Empty,
    /// 決められない（空とは限らない）
    Unknown,
}

/// 条件の組 1 つ
#[derive(Debug, Clone)]
struct Cut {
    rels: Vec<(Pol, R)>,
    /// 点だけの組なら、その点
    points: Vec<Vec<f64>>,
}

/// 集合 1 つ（影・実の断面）
#[derive(Debug, Clone)]
pub(crate) struct Seen {
    pub state: State,
    /// 条件の式か、図形の名前か、決められないわけ
    pub words: String,
    cuts: Vec<Cut>,
}

impl Seen {
    fn unknown(why: &str) -> Seen {
        Seen { state: State::Unknown, words: why.into(), cuts: Vec::new() }
    }

    /// 点が入るか（等式の条件は、丸めの分だけ緩める）
    pub fn holds(&self, p: &[f64]) -> bool {
        self.cuts.iter().any(|c| {
            c.rels.iter().all(|(f, r)| {
                let (v, near) = (f.approx(p), 1e-11 * f.size(p));
                match r {
                    R::Eq => v.abs() <= near,
                    R::Ne => v.abs() > near,
                    R::Le => v <= near,
                    R::Lt => v < -near,
                }
            })
        })
    }

    /// 等式のある組（面積の無い影）
    pub fn thin(&self) -> Vec<Thin<'_>> {
        self.cuts.iter().filter(|c| c.points.is_empty()).filter_map(|cut| cut.rels.iter().position(|r| r.1 == R::Eq).map(|k| Thin { cut, k })).collect()
    }

    /// 離れた点
    pub fn points(&self) -> Vec<Vec<f64>> {
        self.cuts.iter().flat_map(|c| c.points.iter().cloned()).collect()
    }
}

/// 等式のある組: 等式の左辺の値と、残りの条件が成り立つか
pub(crate) struct Thin<'a> {
    cut: &'a Cut,
    k: usize,
}

impl Thin<'_> {
    pub fn value(&self, p: &[f64]) -> f64 {
        self.cut.rels[self.k].0.approx(p)
    }

    /// 残りの条件（等式の線の上の、丸めの分だけ緩める）
    pub fn rest(&self, p: &[f64]) -> bool {
        self.cut.rels.iter().enumerate().filter(|(j, _)| *j != self.k).all(|(_, (f, r))| {
            let (v, near) = (f.approx(p), 1e-7 * (1.0 + f.size(p)));
            match r {
                R::Eq => v.abs() <= near,
                R::Ne => true,
                R::Le | R::Lt => v <= near,
            }
        })
    }
}

/// `x^(2)>=1` を `x² ≥ 1` に
fn readable(t: &str) -> String {
    const UP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let (mut out, mut rest) = (String::new(), t);
    while let Some((head, tail)) = rest.split_once("^(") {
        out.push_str(head);
        match tail.split_once(')') {
            Some((d, after)) if d.bytes().all(|b| b.is_ascii_digit()) => {
                out.extend(d.bytes().map(|b| UP[usize::from(b - b'0')]));
                rest = after;
            }
            _ => {
                out.push_str("^(");
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    [("<=", " ≤ "), (">=", " ≥ "), ("<", " < "), (">", " > "), ("=", " = "), ("≠", " ≠ "), ("+", " + "), ("-", " − ")].iter().fold(out, |s, (from, to)| s.replace(from, to)).replace("= − ", "= −").replace("≤ − ", "≤ −").replace("≥ − ", "≥ −").trim().to_string()
}

/// 読んだ関係式
pub(crate) struct Parts(Relation);

/// 行 `source`（宣言で書き直す前の文）を、複素数の文字 `vars` の関係として読む。多項式でなければ None
pub(crate) fn parts(source: &str, vars: &[String], params: &Params) -> Option<Parts> {
    let (f, vars) = read::relation(source, vars, params).ok()?;
    let reader = Reader { params, vars, real: false, rounded: false.into(), work: Work::new(EFFORT) };
    let parts = reader.formula(&f, false, 0).ok()?.iter().filter_map(simplified).collect();
    Some(Parts(Relation { parts, rounded: reader.rounded.get(), vars: reader.vars.clone() }))
}

impl Parts {
    /// 影。`names` は、文に出す文字
    pub fn shadow(&self, real: bool, names: &[String]) -> Seen {
        let n = self.0.n();
        let parts = match self.0.shadow(real) {
            Ok(p) => p,
            Err(w) => return Seen::unknown(why(w)),
        };
        let mut kept: Vec<Cut> = Vec::new();
        for s in parts {
            let c = Ctx::new(self.0.rounded, EFFORT / 20);
            let shape = classify(&s, n, &c).unwrap_or_default();
            if shape.is_empty() && classify(&s, n, &Ctx::new(self.0.rounded, EFFORT / 20)).is_ok() {
                continue;
            }
            let only = !shape.is_empty() && shape.iter().all(|p| p.kind == Kind::Flat && p.dim == Some(0) && p.at.len() == p.count);
            let points = if only { shape.into_iter().flat_map(|p| p.at).collect() } else { Vec::new() };
            kept.push(Cut { rels: s, points });
        }
        if kept.is_empty() {
            return Seen { state: State::Empty, words: "空".into(), cuts: kept };
        }
        let whole = if n > 2 { "空間の全部" } else { "平面の全部" };
        let told = |c: &Cut| if c.rels.is_empty() { whole.into() } else { c.rels.iter().map(|r| readable(&relation_text(r, names, false))).collect::<Vec<_>>().join(" かつ ") };
        let words = kept.iter().map(told).collect::<Vec<String>>().join("、または ");
        Seen { state: State::Found, words: format!("{words}{}", rough(!self.0.rounded)), cuts: kept }
    }

    /// 実の断面（虚部 0）
    pub fn section(&self) -> Seen {
        let n = self.0.n();
        match self.0.figures(&self.0.fixed(false, &vec![zero(); n]), POINT) {
            Err(w) => Seen::unknown(why(w)),
            Ok((v, _)) if v.is_empty() => Seen { state: State::Empty, words: "空".into(), cuts: Vec::new() },
            Ok((v, exact)) => {
                let words = v.iter().map(|p| part_words(p, n)).collect::<Vec<_>>().join(" と ");
                let points = v.iter().filter(|p| p.kind == Kind::Flat && p.dim == Some(0)).flat_map(|p| p.at.clone()).collect();
                Seen { state: State::Found, words: format!("{words}{}", rough(exact)), cuts: vec![Cut { rels: Vec::new(), points }] }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(source: &str) -> Parts {
        parts(source, &["z".into(), "w".into()], &Params::new()).unwrap()
    }

    #[test]
    fn shadows_by_formula() {
        let names = ["x".to_string(), "y".to_string()];
        let s = read("z^(2)+w^(2)=1");
        let re = s.shadow(true, &names);
        assert_eq!((re.state, re.words.as_str()), (State::Found, "x² + y² ≥ 1"));
        assert!(re.holds(&[1.0, 0.0]) && re.holds(&[2.0, 2.0]) && !re.holds(&[0.5, 0.5]));
        assert_eq!(s.section().words, "円（中心 (0, 0)、半径 1）");
        let s = read("z^(2)+w^(2)=-1");
        assert_eq!(s.section().state, State::Empty);
        assert_eq!(s.shadow(true, &names).words, "平面の全部");
        assert!(s.shadow(false, &names).holds(&[1.0, 0.5]) && !s.shadow(false, &names).holds(&[0.5, 0.5]));
        // zw = 1: 0 < xy ≤ 1 と原点
        let s = read("z w=1").shadow(true, &names);
        assert!(s.holds(&[0.5, 1.0]) && s.holds(&[0.0, 0.0]) && !s.holds(&[0.0, 1.0]) && !s.holds(&[2.0, 1.0]));
        assert_eq!(s.points(), [[0.0, 0.0]]);
        // z + w = 1 の実部の射影は直線
        let s = read("z+w=1").shadow(true, &names);
        assert_eq!(s.thin().len(), 1);
        assert!(s.thin()[0].value(&[0.25, 0.75]).abs() < 1e-12);
    }
}
