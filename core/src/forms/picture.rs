//! 図に渡す値（文書 39 の WF5）。ここは、形式の値・引き戻し・鎖の計算（[`super::operate`]・[`super::chains`]・[`super::stokes`]）が返したものを、
//! 描く側（`views/form_pictures.rs`）が使える数と計算の命令にするだけで、図のための別の計算はしない。
//!
//! - [`Measured`]: 点とベクトルを入れた値の行 $\omega_p(v)$・$\beta(v,w)$。つかんだ矢印を書き戻す先（行の中の数・スライダー）も
//! - [`Pulled`]: 引き戻しの行 $F^*\beta$ の写像と、係数
//! - [`Drawn`]: 鎖の片（写像）と、縁の片ごとの寄与。寄与の文は、行の下に出すものと同じ関数から

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::algebra::{ordered, Coord, Form};
use super::chains::{number, Cell, Chain, CUT};
use super::operate::{engine_text, Operator};
use super::read::{Book, Text};
use super::stokes::{program, tagged, Part};
use crate::eval::{Params, Program};
use crate::exact::diff::subst;
use crate::exact::term::Term;
use crate::parser::Tok;

/// つかんだ矢印の成分 1 つを書き戻す先
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Hold {
    /// 行の中の数の番号（[`crate::views::Row::numbers_in`] と同じ数え方）
    Number(usize),
    Slider(String),
}

/// 成分 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Slot {
    pub value: f64,
    pub write: Option<Hold>,
}

/// 点とベクトルを入れた形式の値
#[derive(Debug, Clone)]
pub(crate) struct Measured {
    pub form: Form,
    /// 成分の座標（書いた順）
    pub names: Vec<Coord>,
    pub point: Vec<Slot>,
    pub vectors: Vec<Vec<Slot>>,
    pub value: Term,
    pub size: f64,
}

/// 平面から平面への写像での引き戻し
#[derive(Debug, Clone)]
pub(crate) struct Pulled {
    /// 元の側の座標（向きの順）と、写した側の座標
    pub from: [Coord; 2],
    pub to: [Coord; 2],
    /// 写した点の成分（`from` の文字の式）
    pub comps: [String; 2],
    /// 引き戻した形式の係数と、面積の形式だけを引き戻した係数（向きつきの面積の倍率）
    pub coef: String,
    pub area: String,
}

/// 片 1 つ: 箱 $[0,1]^k$ からの写像
#[derive(Clone)]
pub(crate) struct Patch {
    pub dims: usize,
    maps: Rc<Vec<Program>>,
    pub weight: f64,
    pub weight_text: String,
    pub label: String,
}

impl Patch {
    /// 箱の点の並びを写した点（足りない成分は 0）。`at` は 1 点が `dims` 個の数
    pub fn points(&self, at: &[f64]) -> Vec<[f64; 3]> {
        let n = if self.dims == 0 { 1 } else { at.len() / self.dims };
        let columns: Vec<Vec<f64>> = (0..self.dims).map(|k| at.iter().skip(k).step_by(self.dims).copied().collect()).collect();
        let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        let mut out = vec![[0.0; 3]; n];
        for (j, p) in self.maps.iter().enumerate().take(3) {
            let mut v = vec![0.0; n];
            p.eval_batch_real(&inputs, &mut v);
            out.iter_mut().zip(v).for_each(|(o, x)| o[j] = x);
        }
        out
    }
}

/// 片ごとの寄与: 名前・行の下に書く値の文・値
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Share {
    pub label: String,
    pub text: String,
    pub value: f64,
}

/// 鎖の図に描くもの
#[derive(Clone, Default)]
pub(crate) struct Drawn {
    /// 片の次元と、点の成分の数
    pub dims: usize,
    pub n: usize,
    /// 片（縁の積分なら、縁の片）
    pub cells: Vec<Patch>,
    /// 縁の積分なら、中の範囲 M の次元と片
    pub whole: Option<(usize, Vec<Patch>)>,
    /// 片ごとの寄与と、その合計（値の無い鎖の行では空）
    pub shares: Vec<Share>,
    pub total: Option<Share>,
    /// 等式のもう片方の側の値
    pub other: Option<Share>,
}

thread_local! {
    /// 直前に計算した鎖の積分（値の行の図のため。[`Book::over_chain`] が置く）
    static LAST: RefCell<Option<Rc<Drawn>>> = const { RefCell::new(None) };
}

pub(super) fn keep(d: Option<Drawn>) {
    LAST.with(|l| *l.borrow_mut() = d.map(Rc::new));
}

/// 直前に計算した鎖の積分の図（取り出すと空になる）
pub(crate) fn take() -> Option<Rc<Drawn>> {
    LAST.with(|l| l.borrow_mut().take())
}

/// 片の写像。端の ∞ を切った範囲・計算の命令に直せない写像なら None
fn patch(cell: &Cell) -> Option<Patch> {
    let k = cell.args.len();
    let letters: Vec<String> = ["x", "y", "z", "w"].iter().map(|s| s.to_string()).chain((5..=32).map(|k| format!("x{k}"))).take(k).collect();
    if letters.len() < k {
        return None;
    }
    let none = Params::new();
    let maps = cell
        .straight()
        .iter()
        .map(|t| {
            if super::chains::uses(t, CUT) {
                return None;
            }
            let t = letters.iter().enumerate().fold(t.clone(), |t, (i, v)| subst(&t, &format!("#{i}"), &Term::Sym(v.clone())));
            program(&engine_text(&t)?, &letters, &none)
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Patch { dims: k, maps: Rc::new(maps), weight: number(&cell.weight)?, weight_text: crate::views::forms::value_words(&cell.weight), label: cell.label.clone() })
}

fn patches(chain: &Chain) -> Vec<Patch> {
    chain.cells.iter().map(patch).collect::<Option<Vec<_>>>().unwrap_or_default()
}

/// 鎖と片ごとの値から、図に描くもの。`whole` は、縁の積分の中の範囲
pub(super) fn drawn(chain: &Chain, whole: Option<&Chain>, parts: &[Part]) -> Drawn {
    let (shares, total) = tagged(whole.is_some(), chain, parts);
    Drawn { dims: chain.dims, n: chain.n, cells: patches(chain), whole: whole.map(|w| (w.dims, patches(w))), shares, total, other: None }
}

impl Book<'_> {
    /// 行の全体が、点とベクトルを入れた形式の値 $\omega_p(v)$・$\beta(v,w)$ なら、その中身。値が 1 つの数に決まるときだけ
    pub(crate) fn measured(&self, source: &str) -> Option<Measured> {
        if source.contains('=') || self.opened(source).is_some() {
            return None;
        }
        let t = Text::read(source)?;
        let n = t.toks.len();
        if self.applies(&t, 0, n, 0)? != n {
            return None;
        }
        let end = self.primary(&t, 0, n, 0)?;
        let app = self.application(&t, end, n)?;
        let form = self.sum(&t, 0, end, 0).ok()?;
        if form.tensor || form.mixed || !(1..=2).contains(&form.degree) {
            return None;
        }
        let given = app.vectors.as_ref()?;
        let size = given.first()?.comps.len();
        if !(2..=3).contains(&size) || given.len() != form.degree || given.iter().any(|v| v.comps.len() != size) {
            return None;
        }
        // 成分が書いてある所（名前だけのベクトルなら、書き戻す先は無い）
        let slots = |a: usize, b: usize| -> Vec<Option<Hold>> {
            let (mut a, mut b) = (a, b);
            while t.tok(a) == Some(&Tok::LParen) && t.close(a) == Some(b - 1) {
                (a, b) = (a + 1, b - 1);
            }
            let parts = t.split(a, b, &Tok::Comma);
            if parts.len() != size { vec![None; size] } else { parts.into_iter().map(|(p, q)| self.slot(&t, p, q)).collect() }
        };
        let mut at = end;
        let mut point_slots = vec![None; size];
        if t.tok(at) == Some(&Tok::Sub) {
            let close = t.close(at + 1)?;
            point_slots = slots(at + 2, close);
            at = close + 1;
        }
        let vector_slots: Vec<Vec<Option<Hold>>> = match t.tok(at) {
            Some(Tok::LParen) => t.split(at + 1, t.close(at)?, &Tok::Comma).into_iter().map(|(a, b)| slots(a, b)).collect(),
            _ => vec![vec![None; size]; given.len()],
        };
        let own = given.iter().all(|v| v.args.is_none() && !v.basis);
        let names = if own { self.ambient(&form, size).ok()? } else { self.along(&given[0], &form).ok()?.into_keys().collect::<Vec<_>>() };
        if names.len() != size || vector_slots.len() != given.len() {
            return None;
        }
        let along = given.iter().map(|v| self.along(v, &form)).collect::<Result<Vec<_>, _>>().ok()?;
        let put: BTreeMap<String, String> = match app.place() {
            Some(p) => self.along(p, &form).ok()?.into_iter().map(|(k, c)| (k.name(), c)).collect_tree(),
            None => BTreeMap::new(),
        };
        let real = |text: &str| number(&self.constant(text)?);
        let point = names.iter().zip(point_slots).map(|(c, w)| Some(Slot { value: put.get(&c.name()).map_or(Some(0.0), |s| real(s))?, write: if own { w } else { None } })).collect::<Option<Vec<_>>>()?;
        let vectors = along
            .iter()
            .zip(vector_slots)
            .map(|(v, slots)| names.iter().zip(slots).map(|(c, w)| Some(Slot { value: real(&self.substitute(v.get(c)?, &put).ok()?)?, write: if own { w } else { None } })).collect::<Option<Vec<_>>>())
            .collect::<Option<Vec<_>>>()?;
        let value = self.constant(&self.evaluation(&t, 0, n, 0).ok()?)?;
        Some(Measured { form, names, point, vectors, size: number(&value)?, value })
    }

    /// 数 1 つ（符号つき）か、スライダー 1 つだけの成分の、書き戻す先
    fn slot(&self, t: &Text, a: usize, b: usize) -> Option<Hold> {
        let first = if matches!(t.tok(a), Some(Tok::Minus)) { a + 1 } else { a };
        if first + 1 != b {
            return None;
        }
        match t.tok(first)? {
            Tok::Num(_) => Some(Hold::Number(t.toks[..first].iter().filter(|x| matches!(x.tok, Tok::Num(_))).count())),
            Tok::Var(v) if first == a && self.params.contains_key(v) => Some(Hold::Slider(v.clone())),
            _ => None,
        }
    }

    /// 形式 `form` の、点 `p` での値（`vectors` の成分は `names` の順）。行の値と同じ計算の道
    pub(crate) fn measure(&self, form: &Form, names: &[Coord], p: &[f64], vectors: &[Vec<f64>]) -> Option<(Term, f64)> {
        let text = |x: &f64| format!("({x})");
        let put: BTreeMap<String, String> = names.iter().map(Coord::name).zip(p.iter().map(text)).collect_tree();
        let mut at = form.clone();
        for c in at.terms.values_mut() {
            *c = self.substitute(c, &put).ok()?;
        }
        let given: Vec<BTreeMap<Coord, String>> = vectors.iter().map(|v| names.iter().cloned().zip(v.iter().map(text)).collect_tree()).collect();
        let value = self.constant(&format!("({})", at.applied(&given).ok()?))?;
        let size = number(&value)?;
        Some((value, size))
    }

    /// 図の横・縦（・奥行き）に取る座標: 形式に出る文字を全部含む、2 つか 3 つの並び
    pub(crate) fn picture_names(&self, form: &Form) -> Option<Vec<Coord>> {
        [2, 3].into_iter().filter(|n| *n >= form.degree).find_map(|n| self.ambient(form, n).ok())
    }

    /// 引き戻しだけの行 $F^*\beta$（平面から平面への写像と、2 次の形式）
    pub(crate) fn pulled_row(&self, text: &str) -> Option<Pulled> {
        let t = Text::read(text)?;
        let n = t.toks.len();
        let (op, next) = self.operator(&t, 0, n)?;
        let Operator::Pull(m) = op else { return None };
        if m.args.len() != 2 || m.comps.len() != 2 || t.terms(0, n).len() != 1 {
            return None;
        }
        let f = self.product(&t, next, n, 0).ok()?;
        if f.degree != 2 || f.tensor || f.mixed {
            return None;
        }
        let target = self.ambient(&f, 2).ok()?;
        let back = self.pulled_to(&f, &m, &target).ok()?;
        // F^*α の後ろに続きがあって、行の値が違うなら、引き戻しだけの行でない
        if self.read(text).ok()? != back {
            return None;
        }
        let (key, odd) = ordered(&target, &[])?;
        let unit = Form { degree: 2, terms: [(key, if odd { "-1".to_string() } else { "1".into() })].into(), ..Default::default() };
        let area = self.pulled_to(&unit, &m, &target).ok()?;
        let (from, _) = ordered(&m.args.iter().map(|a| Coord::named(a)).collect::<Vec<_>>(), &[])?;
        let coef = |f: &Form| f.terms.get(&from).cloned().unwrap_or_else(|| "0".into());
        Some(Pulled { coef: coef(&back), area: coef(&area), to: [target[0].clone(), target[1].clone()], comps: [m.comps[0].clone(), m.comps[1].clone()], from: [from[0].clone(), from[1].clone()] })
    }

    /// 鎖を決める行 $K=\gamma_1-2\gamma_2$ の片
    pub(crate) fn chain_picture(&self, line: &str) -> Option<Drawn> {
        let c = self.chain(self.chain_definition(line)?.1, None, 0).ok()??;
        Some(drawn(&c, None, &[]))
    }
}
