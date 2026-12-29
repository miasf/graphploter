//! 平面を 1 つの動きで割った商: $\mathbb C^\times/(z\sim3z)$（トーラス）・$\mathbb C/(z\sim-z)$（円すいの形。$z\mapsto z^2$ で平面と同じ）・
//! $\mathbb C/(z\sim\bar z)$（閉じた半平面）。$\mathbb R^2/(p\sim-p)$・$\mathbb R^\times/(x\sim2x)$ も同じ道。
//!
//! 動き $z\mapsto az+b$ の種類は、$\lvert a\rvert$ が 1 か・$a$ が 1 のべき根かを厳密値で見て決める（[`Act`]）。ずらす動き $z\mapsto z+b$ は、群で割った商
//! $\mathbb C/b\mathbb Z$ と同じなので、そちらの行に書き直す（[`Text::translations`]）

use super::super::{float, imaginary, negative, pretty, unwrapped, whole_term, zero, Body, Drawing, Piece, View};
use super::change::{self, equal, vanishes};
use super::map::{terms, Checked, Move, Truth};
use super::space::{number as numeral, peel, Kind, Space};
use crate::exact::term::{add, div, mul, pow, re_im, sub, Atom, Term};
use crate::scene::{Arrow, Layer, Palette, Role, Scene, P3};
use crate::views::{split_args, split_outside, Row};
use std::f64::consts::TAU;

/// 割る前の集合
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Base {
    Complex,
    /// 実数直線
    Real,
    /// 点の組で書いた平面
    Pairs,
}

#[derive(Debug, Clone, PartialEq)]
enum Right {
    /// `z∼3z, …`
    Items(Vec<[String; 2]>),
    /// $\{\pm1\}$ の掛け算
    Signs,
    /// $\langle3\rangle$・$3^{\mathbb Z}$ の掛け算
    Powers(String),
    /// 書き並べた 1 のべき根 $\{1,i,-1,-i\}$ の掛け算
    Roots(Vec<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Text {
    pub base: Base,
    /// 0 を除いたか
    star: bool,
    right: Right,
    /// 割る前の集合の文
    pub left: String,
}

/// 1 文字の名前か
fn letter(t: &str) -> bool {
    t.chars().count() == 1 && t.starts_with(char::is_alphabetic)
}

impl Text {
    /// 空きを除いた文から
    pub fn read(t: &str) -> Option<Text> {
        let sides = split_outside(t, '/')?;
        let [l, r] = sides.as_slice() else { return None };
        let left = peel(&l.text);
        let (whole, star) = match left.strip_suffix("∖⦃0⦄").or_else(|| left.strip_suffix("∖⦃(0,0)⦄")) {
            Some(x) => (peel(x), true),
            None => match left.strip_suffix("^(×)").or_else(|| left.strip_suffix("^(∗)")) {
                Some(x) => (x, true),
                None => (left, false),
            },
        };
        let base = match whole {
            "ℂ" => Base::Complex,
            "ℝ" => Base::Real,
            "ℝ^(2)" => Base::Pairs,
            _ => return None,
        };
        let raw = r.text.trim();
        let right = peel(raw);
        let right = if matches!(right, "⦃±1⦄" | "⦃1,-1⦄" | "⦃-1,1⦄" | "±1" | "1,-1" | "-1,1") {
            Right::Signs
        } else if let Some(v) = right.strip_prefix('⦃').and_then(|x| x.strip_suffix('⦄')).filter(|x| base == Base::Complex && !x.contains(['∣', '∼', '±'])) {
            Right::Roots(split_args(v)?.into_iter().map(|p| p.text).collect())
        } else if let Some(a) = right.strip_prefix("@gen(").and_then(|x| x.strip_suffix(')')).or_else(|| right.strip_prefix('⟨').and_then(|x| x.strip_suffix('⟩'))) {
            // ⟨(1,0)⟩ は、足し算の群の生成元
            if !star || a.contains([',', 'ℤ']) {
                return None;
            }
            Right::Powers(a.into())
        } else if let Some(a) = right.strip_suffix("^(ℤ)").filter(|_| star) {
            Right::Powers(a.into())
        } else {
            unwrapped(raw)?;
            let parts = split_args(right)?;
            let items = parts.iter().map(|i| match split_outside(&i.text, '∼').as_deref() {
                Some([a, b]) if letter(&a.text) && !b.text.is_empty() => Some([a.text.clone(), b.text.clone()]),
                Some([a, b]) if letter(&b.text) && !a.text.is_empty() => Some([b.text.clone(), a.text.clone()]),
                _ => None,
            });
            Right::Items(items.collect::<Option<Vec<_>>>().filter(|v| !v.is_empty())?)
        };
        Some(Text { base, star, right, left: left.into() })
    }

    /// 関係の行の条件 $w=\pm z$・$\exists n\in\mathbb Z\ w=3^nz$ から
    pub fn of_relation(left: &str, x: &str, y: &str, body: &str) -> Option<Text> {
        let t = Text::read(&format!("({left})/({x}∼-{x})"))?;
        let body: String = body.split_whitespace().collect();
        let body = body.strip_prefix("@exists(").and_then(|b| b.split_once(')')).filter(|(q, _)| q.ends_with("∈ℤ")).map_or(body.as_str(), |p| p.1);
        let body = body.trim_start_matches(',');
        let sides = split_outside(body, '=')?;
        let [a, b] = sides.as_slice() else { return None };
        let (own, other) = if a.text == x || a.text == y { (a.text.as_str(), b.text.as_str()) } else { (b.text.as_str(), a.text.as_str()) };
        let from = if own == x { y } else if own == y { x } else { return None };
        if other == format!("±{from}") {
            return Some(Text { right: Right::Signs, ..t });
        }
        if other.contains(['±', '∨', '∧', '∈', '=']) || crate::generic::uses(other, own) {
            return None;
        }
        Some(Text { right: Right::Items(vec![[from.into(), other.into()]]), ..t })
    }

    pub fn real(&self) -> bool {
        self.base == Base::Real
    }

    /// 0 を除いた集合を割るか
    pub fn starred(&self) -> bool {
        self.star
    }

    /// 全部がずらす動きなら、足し算の群で割った商の文
    pub fn translations(&self, row: &Row) -> Option<String> {
        let Right::Items(items) = &self.right else { return None };
        if self.star || self.base == Base::Pairs {
            return None;
        }
        let steps = items.iter().map(|[z, e]| {
            let v = terms(row, e, &[z.clone()], self.real(), false).ok()?;
            let [t] = v.as_slice() else { return None };
            let (c, b) = change::linear(t, &[z.clone()])?;
            (equal(&c[0], &Term::one()) && !vanishes(&b)).then(|| if equal(&b, &Term::one()) { "ℤ".to_string() } else { format!("({})ℤ", crate::exact::latex::to_engine(&b)) })
        });
        Some(format!("{}/({})", self.left, steps.collect::<Option<Vec<_>>>()?.join("+")))
    }
}

/// 動きの種類
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Act {
    /// 何も動かさない
    Still,
    /// 1/n 回転
    Spin(u32),
    /// 1 のべき根でない角の回転
    Swirl,
    /// $\lvert a\rvert\ne1$ の倍
    Scale,
    /// $z\mapsto\bar z$
    Flip,
}

pub(super) struct Plane {
    pub label: String,
    pub real: bool,
    base: Base,
    star: bool,
    a: Term,
    b: Term,
    /// 動かない点
    center: Term,
    pub act: Act,
}

/// $a+bi$ の文
pub(super) fn complex_text(x: &Term, y: &Term) -> String {
    match (zero(x), zero(y)) {
        (_, true) => numeral(x),
        (true, _) => imaginary(y, false),
        _ => format!("{} + {}", numeral(x), imaginary(y, false)).replace("+ −", "− "),
    }
}

fn number(t: &Term) -> String {
    re_im(t).map_or_else(|| numeral(t), |(x, y)| complex_text(&x, &y))
}

/// $\lvert t\rvert^2$
fn square(t: &Term) -> Option<Term> {
    let (x, y) = re_im(t)?;
    Some(add(vec![mul(vec![x.clone(), x]), mul(vec![y.clone(), y])]))
}

fn near(t: &Term) -> Option<[f64; 2]> {
    let p = match re_im(t) {
        Some((x, y)) => [float(&x), float(&y)],
        None => {
            let (x, y) = crate::exact::ball::value(t, 64).ok()?.to_f64();
            [x, y]
        }
    };
    p.iter().all(|v| v.is_finite()).then_some(p)
}

/// $e^{i\theta}$（θ は実数）の θ
fn turn(t: &Term) -> Option<Term> {
    let Term::Pow(b, e) = t else { return None };
    let (x, y) = re_im(e).filter(|_| **b == Term::Atom(Atom::E))?;
    zero(&x).then_some(y)
}

/// べき根の次数を探す上限（見つからなければ、有理数の座標のほかは決められないと言う）
const ROOTS: u32 = 720;

impl Plane {
    pub fn new(row: &Row, t: &Text) -> Result<Plane, String> {
        let left = super::space::label(&t.left);
        let label = |right: &str| if left.contains('∖') { format!("({left})/{right}") } else { format!("{left}/{right}") };
        let real = t.base == Base::Real;
        let mut flip = false;
        let (a, b, label) = match &t.right {
            Right::Signs => (Term::int(-1), Term::zero(), label("{±1}")),
            Right::Powers(a) => {
                let v = terms(row, a, &[], false, false)?;
                let [a] = v.as_slice() else { return Err("掛ける数は、1 つにしてください".into()) };
                (a.clone(), Term::zero(), label(&format!("⟨{}⟩", number(a))))
            }
            Right::Roots(list) => {
                let v = list.iter().map(|t| terms(row, t, &[], false, false).and_then(|v| <[Term; 1]>::try_from(v).map(|[t]| t).map_err(|_| "割る側の数は、1 つずつ書いてください".to_string()))).collect::<Result<Vec<_>, _>>()?;
                let n = v.len();
                let bad = || format!("{{{}}} は、掛け算で閉じた 1 のべき根の全体ではないので、群で割った商になりません", v.iter().map(number).collect::<Vec<_>>().join(", "));
                let apart = (0..n).all(|i| (0..i).all(|j| !equal(&v[i], &v[j])));
                if !apart || !v.iter().all(|t| equal(&pow(t.clone(), Term::int(n as i64)), &Term::one())) {
                    return Err(bad());
                }
                // n 個の違う n 乗根なら、n 乗根の全部。生成元は、角がいちばん小さいもの
                let turn = |t: &Term| near(t).map_or(f64::INFINITY, |[x, y]| y.atan2(x).rem_euclid(TAU));
                let first = v.iter().filter(|t| !equal(t, &Term::one())).min_by(|a, b| turn(a).total_cmp(&turn(b))).cloned().unwrap_or(Term::one());
                (first, Term::zero(), label(&format!("{{{}}}", v.iter().map(number).collect::<Vec<_>>().join(", "))))
            }
            Right::Items(items) => {
                let [[z, e]] = items.as_slice() else {
                    return Err(format!("{} の同一視は、1 つの動き（z ∼ 3z・z ∼ −z など）か、ずらす動き（z ∼ z + 1, z ∼ z + i）だけを読めます", pretty(&t.left)));
                };
                let label = label(&format!("({z}∼{})", pretty(e)));
                if *e == format!("conj({z})") {
                    flip = true;
                    (Term::one(), Term::zero(), label)
                } else {
                    let (a, b) = movement(row, z, e, real)?;
                    (a, b, label)
                }
            }
        };
        if flip && t.base != Base::Complex {
            return Err("共役の同一視は、ℂ の上で書いてください".into());
        }
        if vanishes(&a) {
            return Err("0 を掛けるとすべての点が 1 点になるので、割り算の商になりません。0 でない数を掛けてください".into());
        }
        let still = equal(&a, &Term::one());
        if t.star && !vanishes(&b) {
            return Err("0 を除いた集合の上では、掛け算の動き（z ∼ 3z など）で書いてください（ずらすと 0 に当たる点があります）".into());
        }
        let center = if still || vanishes(&b) { Term::zero() } else { div(b.clone(), sub(Term::one(), a.clone())) };
        let act = if flip { Act::Flip } else if still { Act::Still } else { kind(&a)? };
        if still && !flip && !vanishes(&b) {
            return Err("ずらす同一視は、ℂ/ℤ のように、足す群で割って書いてください".into());
        }
        if t.base == Base::Pairs && act != Act::Spin(2) {
            return Err("ℝ^2 の同一視は、p ∼ −p だけを読めます。回転や倍は、ℂ/(z ∼ iz)・ℂ^×/(z ∼ 3z) のように複素数で書いてください".into());
        }
        Ok(Plane { label, real, base: t.base, star: t.star, a, b, center, act })
    }

    pub fn moves(&self) -> Vec<Move> {
        match self.act {
            Act::Flip => vec![Move::Conjugate],
            Act::Still => Vec::new(),
            _ if vanishes(&self.b) => vec![Move::Times(self.a.clone())],
            _ => vec![Move::Affine(self.a.clone(), self.b.clone())],
        }
    }

    /// 点を複素数 1 つに
    fn point(&self, v: &[Term]) -> Result<Term, String> {
        match v {
            [z] if self.base != Base::Pairs => {
                if self.real && !re_im(z).is_some_and(|p| zero(&p.1)) {
                    return Err(format!("{} の点は、実数で書いてください", self.label));
                }
                Ok(z.clone())
            }
            [x, y] if !self.real => Ok(add(vec![x.clone(), mul(vec![y.clone(), Term::Atom(Atom::I)])])),
            _ => Err(format!("{} の点を読めません", self.label)),
        }
    }

    /// 倍率 `f` が、割る群 $\{a^k\}$ に入るか（入ると示せたときだけ真）
    pub fn group(&self, f: &Term) -> bool {
        vanishes(&self.b) && self.act != Act::Flip && self.power(f) == Some(true)
    }

    /// 足す数 `s` が、割る群に入るか
    pub fn shifts(&self, s: &Term) -> bool {
        vanishes(s)
    }

    /// 比 r が $a^k$ の形か
    fn power(&self, r: &Term) -> Option<bool> {
        match self.act {
            Act::Still => Some(equal(r, &Term::one())),
            Act::Spin(n) => Some((0..n).any(|k| equal(r, &pow(self.a.clone(), Term::int(i64::from(k)))))),
            Act::Scale => {
                let length = |t: &Term| near(&square(t)?).map(|p| p[0].ln());
                let k = (length(r)? / length(&self.a)?).round();
                (k.abs() < 1e9).then(|| equal(r, &pow(self.a.clone(), whole_term(k))))
            }
            Act::Swirl => (-200..=200).any(|k| equal(r, &pow(self.a.clone(), Term::int(k)))).then_some(true).or_else(|| {
                // 長さが違えば、回しても重ならない
                (!equal(&square(r)?, &Term::one())).then_some(false)
            }),
            Act::Flip => None,
        }
    }

    /// 同じ類か
    pub fn same(&self, p: &Term, q: &Term) -> Result<bool, String> {
        if equal(p, q) {
            return Ok(true);
        }
        if self.act == Act::Flip {
            let (Some((a, b)), Some((c, d))) = (re_im(p), re_im(q)) else { return Err("点の実部と虚部を決められません".into()) };
            return Ok(equal(&a, &c) && (equal(&b, &d) || equal(&b, &crate::exact::term::neg(d))));
        }
        let (p, q) = (sub(p.clone(), self.center.clone()), sub(q.clone(), self.center.clone()));
        if vanishes(&p) || vanishes(&q) {
            return Ok(vanishes(&p) && vanishes(&q));
        }
        self.power(&div(q, p)).ok_or_else(|| format!("{} の 2 つの点が同じ類かを決められません", self.label))
    }

    /// できる形の名前（位相の形）
    pub fn shape(&self) -> Option<&'static str> {
        Some(match (self.base, self.act, self.star) {
            (Base::Real, Act::Spin(2), false) => "半直線",
            (Base::Real, Act::Spin(2), true) => "直線",
            (Base::Real, Act::Scale, true) => if negative(&re_im(&self.a)?.0) { "円" } else { "2 つの円" },
            (Base::Real, ..) => return None,
            (_, Act::Spin(_) | Act::Still, false) => "平面",
            (_, Act::Spin(_) | Act::Still, true) => "円柱",
            (_, Act::Scale, true) => "トーラス",
            (_, Act::Flip, false) => "閉じた半平面",
            _ => return None,
        })
    }

    /// $\lvert a\rvert>1$ にそろえた倍率（長さと角）
    fn ratio(&self) -> Option<(Term, [f64; 2])> {
        let length = pow(square(&self.a)?, Term::rat(1, 2));
        let [x, y] = near(&self.a)?;
        Some(if x.hypot(y) > 1.0 { (length, [x.hypot(y), y.atan2(x)]) } else { (div(Term::one(), length), [1.0 / x.hypot(y), -y.atan2(x)]) })
    }

    fn describe(&self) -> String {
        let c = if vanishes(&self.center) { String::new() } else { format!(" − ({})", number(&self.center)) };
        let z = if c.is_empty() { "z".to_string() } else { format!("(z{c})") };
        match (self.base, self.act) {
            (Base::Real, Act::Spin(2)) if self.star => "正の数の半直線。代表は x > 0".into(),
            (Base::Real, Act::Spin(2)) => "閉じた半直線。代表は x ≥ 0".into(),
            (Base::Real, Act::Scale) if self.star => {
                let (length, _) = self.ratio().unwrap_or((Term::one(), [1.0, 0.0]));
                if re_im(&self.a).is_some_and(|p| negative(&p.0)) {
                    format!("円。代表は 1 ≤ x < {}", numeral(&mul(vec![length.clone(), length])))
                } else {
                    format!("円 2 つ。代表は 1 ≤ |x| < {}（正の側と負の側）", numeral(&length))
                }
            }
            (_, Act::Still) => "動かないので、もとの集合のまま".into(),
            (_, Act::Spin(n)) => {
                let angle = if n == 2 { "π".to_string() } else { format!("2π/{n}") };
                let region = match (n, vanishes(&self.center)) {
                    (2, true) => "代表は、上半平面と、実軸の 0 以上の側".to_string(),
                    (_, true) => format!("代表は、角が 0 以上 {angle} 未満の扇形{}", if self.star { "" } else { "と 0" }),
                    _ => format!("代表は、動かない点 {} と、そのまわりの角が 0 以上 {angle} 未満の所", number(&self.center)),
                };
                if self.star {
                    format!("円柱の形。{region}（0 を除く）")
                } else {
                    format!("角 {angle} の円すいの形。{region}")
                }
            }
            (_, Act::Scale) => {
                let (length, _) = self.ratio().unwrap_or((Term::one(), [1.0, 0.0]));
                if self.star {
                    format!("トーラス。代表は円環 1 ≤ |z| < {}", numeral(&length))
                } else {
                    format!("動かない点 {} の類は 1 点だけで、ほかのすべての類がその近くまで来るので、2 点を分けられない（ハウスドルフでない）商", number(&self.center))
                }
            }
            (_, Act::Swirl) => "角が 2π の有理数倍でない回転なので、どの類も円周の上に詰まっていて、2 点を分けられない（ハウスドルフでない）商".into(),
            (_, Act::Flip) => "閉じた半平面。代表は Im z ≥ 0".into(),
        }
        .replace("|z|", &format!("|{}|", z.trim_matches(['(', ')'])))
    }

    /// 商の行
    pub fn row(&self, row: &Row) -> Scene {
        let mut s = Scene::new(format!("{}（{}）", self.label, self.describe()));
        let n = |t: &Term| Some(number(t)).map(|t| if t.contains(' ') { format!("({t})") } else { t }).unwrap_or_default();
        // 説明の行の数は、いつも 2 つ（倍率のスライダーを動かしても、下が動かないように）
        let notes: [String; 2] = match (self.base, self.act) {
            (Base::Real, Act::Scale) if self.star => ["代表の区間の両端は、同じ点です".into(), "log |x| にすると、一定の長さずつずらす商と同じ".into()],
            (Base::Real, Act::Scale) => ["0 を除けば、円の形になります".into(), "0 のどの近くにも、ほかのすべての類の点があります".into()],
            (Base::Real, _) => ["同じ類の点は、x と、動かした点だけです".into(), "動かない点の類は 1 点だけです".into()],
            (_, Act::Spin(k)) => [
                if !self.star && vanishes(&self.center) {
                    format!("z ↦ z^{k} の値は同じ類で等しく、違う類で違うので、{} は平面 ℂ と同じ形（同相）です", self.label)
                } else {
                    format!("動かない点のほかの類は、どれも {k} 個の点です")
                },
                "▶ は、扇形の 2 つの辺を貼り合わせて円すいにする動き（長さは変わりません）".into(),
            ],
            (_, Act::Scale) if self.star => {
                let (length, _) = self.ratio().unwrap_or((Term::one(), [1.0, 0.0]));
                let outward = equal(&length, &pow(square(&self.a).unwrap_or(Term::one()), Term::rat(1, 2)));
                [
                    format!("内側の円の点 z と、外側の円の点 {}z は同じ類。▶ は、2 つの円を貼り合わせてトーラスにする動き", if outward { n(&self.a) } else { n(&div(Term::one(), self.a.clone())) }),
                    format!("log z にすると、横に log {} ずつ・縦に 2πi ずつずらす商（ℂ を格子で割ったトーラス）と同じ", numeral(&length)),
                ]
            }
            (_, Act::Scale) => [format!("動かない点 {} を除けば、トーラスになります", number(&self.center)), "同じ類の点は、動かない点のまわりに等比で並びます".into()],
            (_, Act::Swirl) => ["同じ類の点は、動かない点からの距離がどれも等しい円周の上にあります".into(), "その円周のどの弧にも、同じ類の点が限りなくあります".into()],
            (_, Act::Still) => ["倍率が 1 なので、どの点も自分だけの類です".into(), "倍率を変えると、点が重なります".into()],
            (_, Act::Flip) => ["実軸の点の類は 1 点だけで、ほかの類は 2 点です".into(), "平面を、実軸で折り重ねた形です".into()],
        };
        notes.into_iter().for_each(|t| s.note(t));
        if row.draw {
            self.draw(row, &mut s);
        }
        s
    }

    /// 類の行 `[2]_X`・`[2]_X=[6]_X`（`not` は ≠）
    pub fn classes(&self, row: &Row, texts: &[String], not: bool) -> Result<Scene, String> {
        let mut points = Vec::new();
        for t in texts {
            let v = terms(row, &tuple(t), &[], false, false)?;
            let p = self.point(&v)?;
            if near(&p).is_none() {
                return Err(format!("点 {} の値を決められません", pretty(t)));
            }
            points.push(p);
        }
        if self.star && points.iter().any(vanishes) {
            return Err(format!("0 は {} の割る前の集合に入っていないので、[0] はありません", self.label));
        }
        let mut s = match points.as_slice() {
            [p, q] => {
                let same = self.same(p, q)?;
                let why = if same { "同じ類" } else { "違う類" };
                Scene::new(format!("{}: [{}] と [{}] は {} の{why}", if same != not { "成り立つ（真）" } else { "成り立たない（偽）" }, number(p), number(q), self.label))
            }
            _ => Scene::new(format!("[{}] の類（{} の点。代表 {}）", number(&points[0]), self.label, self.representative(&points[0]))),
        };
        if row.draw {
            for (k, p) in points.iter().enumerate().take(2) {
                let dots = self.orbit(row, p);
                s.point(Layer::new(if k == 0 { Role::Closed } else { Role::Aux }, &dots).tone(k as u8).named(&format!("[{}]", number(p))));
            }
        }
        Ok(s)
    }

    /// 決まった代表
    fn representative(&self, p: &Term) -> String {
        let Some(z) = near(&sub(p.clone(), self.center.clone())) else { return number(p) };
        if z == [0.0, 0.0] {
            return number(p);
        }
        let k = match self.act {
            Act::Scale => {
                let Some((_, [l, _])) = self.ratio() else { return number(p) };
                let down = (z[0].hypot(z[1]).ln() / l.ln() + 1e-12).floor();
                let up = near(&self.a).is_some_and(|a| a[0].hypot(a[1]) > 1.0);
                if up { -down } else { down }
            }
            Act::Spin(n) => {
                let inside = |k: &u32| near(&mul(vec![pow(self.a.clone(), Term::int(i64::from(*k))), sub(p.clone(), self.center.clone())])).is_some_and(|z| {
                    let turn = z[1].atan2(z[0]).rem_euclid(TAU);
                    turn < TAU / f64::from(n) - 1e-9 || turn > TAU - 1e-9
                });
                (0..n).find(inside).map_or(0.0, f64::from)
            }
            Act::Flip if z[1] < 0.0 => return re_im(p).map_or_else(|| number(p), |(x, y)| complex_text(&x, &crate::exact::term::neg(y))),
            _ => 0.0,
        };
        number(&add(vec![self.center.clone(), mul(vec![pow(self.a.clone(), whole_term(k)), sub(p.clone(), self.center.clone())])]))
    }

    /// 表示範囲の中の、類の点
    fn orbit(&self, row: &Row, p: &Term) -> Vec<P3> {
        let (Some(c), Some(p), Some(a)) = (near(&self.center), near(p), near(&self.a)) else { return Vec::new() };
        let mut out = vec![p];
        let z = [p[0] - c[0], p[1] - c[1]];
        if self.act == Act::Flip {
            out.push([p[0], -p[1]]);
        } else if self.act != Act::Still && z != [0.0, 0.0] {
            let times = |z: [f64; 2], a: [f64; 2]| [z[0] * a[0] - z[1] * a[1], z[0] * a[1] + z[1] * a[0]];
            let l = a[0] * a[0] + a[1] * a[1];
            let far = row.view.iter().fold(0.0f64, |m, v| m.max(v.abs())) * 2.0;
            let steps = match self.act { Act::Spin(n) => n as usize - 1, _ => 400 };
            for by in [a, [a[0] / l, -a[1] / l]] {
                let mut w = z;
                for _ in 0..steps {
                    w = times(w, by);
                    let size = w[0].hypot(w[1]);
                    if size > far || size < far * 1e-3 {
                        break;
                    }
                    out.push([w[0] + c[0], w[1] + c[1]]);
                }
                if matches!(self.act, Act::Spin(_)) {
                    break;
                }
            }
        }
        out.into_iter().map(|q| row.place(&q)).collect()
    }

    /// 商からの写像 $z\mapsto cz^k+d$ の、単射・全射
    pub fn fibres(&self, parts: &[Term], vars: &[String], to: &Space, out: &mut Checked, notes: &mut Vec<String>) {
        let ([f], [z]) = (parts, vars) else { return };
        let Act::Spin(n) = self.act else { return };
        let plain = matches!(&to.kind, Kind::Plain(l) if l == &[if self.real { 'ℝ' } else { 'ℂ' }]);
        if !vanishes(&self.b) || self.star || !plain {
            return;
        }
        let Some(k) = change::degrees(f, vars).map(|d| d[0]).filter(|k| *k > 0) else { return };
        let at = |x: i64| change::put(f, std::slice::from_ref(z), &[Term::int(x)]);
        let d = at(0);
        let c = sub(at(1), d.clone());
        let monomial = (2..=i64::from(k) + 1).all(|x| equal(&at(x), &add(vec![mul(vec![c.clone(), pow(Term::int(x), Term::int(i64::from(k)))]), d.clone()])));
        if !monomial || vanishes(&c) {
            return;
        }
        let same = if self.real { k % 2 == 0 } else { k == n };
        out.injective = if same { Truth::Yes } else { Truth::No(format!("値の等しい類が {} 個ずつある", k / n)) };
        match &to.kind {
            Kind::Plain(l) if l == &['ℂ'] && !self.real => {
                out.surjective = Truth::Yes;
                if same {
                    notes.push(format!("この写像で、{} は平面 ℂ と同じ形（同相）と分かります", self.label));
                }
            }
            Kind::Plain(l) if l == &['ℝ'] && self.real => out.surjective = Truth::No("値は、半直線の上だけ".into()),
            _ => {}
        }
    }

    fn draw(&self, row: &Row, s: &mut Scene) {
        let size = [row.view[1] - row.view[0], row.view[3] - row.view[2]].into_iter().fold(f64::INFINITY, f64::min);
        let reach = 0.42 * size;
        let Some(c) = near(&self.center) else { return };
        if self.base == Base::Real {
            return self.draw_line(row, s, reach);
        }
        let figure = match self.act {
            Act::Spin(n) => Figure::Cone { n: f64::from(n), reach, at: c },
            Act::Scale if self.star => match self.ratio() {
                Some((_, [l, turn])) => Figure::Ring { long: l, turn },
                None => return,
            },
            Act::Flip => Figure::Half { reach },
            _ => return,
        };
        let asked = View::read(row.settings.text("view"));
        let view = if row.flat || asked == View::Domain || self.act == Act::Flip { View::Domain } else { View::Glued };
        let mut d = Drawing::new(row, &figure);
        let (long, wide) = (16usize, if matches!(figure, Figure::Half { .. }) { 16 } else { 48 });
        let spot = |i: usize, j: usize| [i as f64 / long as f64, j as f64 / wide as f64];
        let mut fill = Vec::new();
        let mut color = Vec::new();
        for i in 0..long {
            for j in 0..wide {
                for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                    let p = spot(i + a, j + b);
                    fill.push(Some(p));
                    color.push(p[1] as f32);
                }
            }
        }
        d.fills.push(Piece { view, layer: Layer { role: Role::Main, range: Some((0.0, 1.0)), values: color, palette: Palette::Value, ..Default::default() }, at: fill });
        let line = |from: [f64; 2], to: [f64; 2]| (0..=96).map(|k| k as f64 / 96.0).map(|u| Some([from[0] + (to[0] - from[0]) * u, from[1] + (to[1] - from[1]) * u])).collect::<Vec<_>>();
        match self.act {
            // 貼り合わさる 2 本は、同じ色
            Act::Scale => {
                d.line(view, Layer { role: Role::Result, name: "|z| = 1（同じ類の円どうし）".into(), ..Default::default() }, line([0.0, 0.0], [0.0, 1.0]));
                d.line(view, Layer { role: Role::Result, ..Default::default() }, line([1.0, 0.0], [1.0, 1.0]));
                if view == View::Domain {
                    for v in [0.0, 1.0 / 3.0, 2.0 / 3.0] {
                        d.arrows.push((view, Arrow { role: Role::Aux, ..Default::default() }, [0.0, v], [1.0, v]));
                    }
                }
            }
            Act::Spin(_) => {
                d.line(view, Layer { role: Role::Result, name: "貼り合わさる 2 つの辺".into(), ..Default::default() }, line([0.0, 0.0], [1.0, 0.0]));
                d.line(view, Layer { role: Role::Result, ..Default::default() }, line([0.0, 1.0], [1.0, 1.0]));
                if !self.star {
                    d.point(view, Layer { role: Role::Closed, ..Default::default() }, [[0.0, 0.0]]);
                } else {
                    d.point(view, Layer { role: Role::Open, ..Default::default() }, [[0.0, 0.0]]);
                }
            }
            _ => d.line(view, Layer { role: Role::Result, name: "動かない点（実軸）".into(), ..Default::default() }, line([0.0, 0.0], [0.0, 1.0])),
        }
        let act = self.act;
        d.finish(s, &move |q| match (act, q) {
            (Act::Scale, q) if q <= 0.0 => "平らな円環".into(),
            (Act::Scale, q) if q >= 1.0 => "内側と外側の円が重なったトーラス".into(),
            (Act::Scale, _) => "内側の円と外側の円を近づける".into(),
            (Act::Spin(_), q) if q <= 0.0 => "平らな扇形".into(),
            (Act::Spin(_), q) if q >= 1.0 => "2 つの辺が重なった円すい".into(),
            (Act::Spin(_), _) => "2 つの辺を近づける".into(),
            _ => "実軸で折り重ねる".into(),
        });
    }

    fn draw_line(&self, row: &Row, s: &mut Scene, reach: f64) {
        let place = |x: f64| row.place(&[x, 0.0]);
        let (lo, hi, closed) = match self.act {
            Act::Spin(2) => (0.0, reach, !self.star),
            Act::Scale if self.star => {
                let Some((_, [l, _])) = self.ratio() else { return };
                let minus = re_im(&self.a).is_some_and(|p| negative(&p.0));
                if !minus {
                    s.line(Layer::new(Role::Main, &[place(-1.0), place(-l)]).tone(1));
                    s.point(Layer::new(Role::Closed, &[place(-1.0)]).tone(1));
                    s.point(Layer::new(Role::Open, &[place(-l)]).tone(1));
                }
                (1.0, if minus { l * l } else { l }, true)
            }
            _ => return,
        };
        s.line(Layer::new(Role::Main, &[place(lo), place(hi)]));
        s.point(Layer::new(if closed { Role::Closed } else { Role::Open }, &[place(lo)]));
        if self.act == Act::Scale {
            s.point(Layer::new(Role::Open, &[place(hi)]));
        }
    }
}

/// 動き $z\mapsto e$ の $a,b$（`3^n z` は、n = 1 のときの倍率で生成される）
fn movement(row: &Row, z: &str, e: &str, real: bool) -> Result<(Term, Term), String> {
    let bad = || format!("同一視 {z} ∼ {} の右を、{z} の 1 次式（3{z}・−{z}・i{z} など）として読めません", pretty(e));
    let mut letters = vec![z.to_string()];
    if let Ok(toks) = crate::parser::tokenize(e) {
        for t in toks {
            if let crate::parser::Tok::Var(v) = t.tok {
                if !letters.contains(&v) && !row.params.contains_key(&v) && letter(&v) && !crate::expand::is_defined(&v) {
                    letters.push(v);
                }
            }
        }
    }
    let v = terms(row, e, &letters, real, false).map_err(|_| bad())?;
    let [t] = v.as_slice() else { return Err(bad()) };
    match letters.as_slice() {
        [_] => {
            let (c, b) = change::linear(t, &letters).ok_or_else(bad)?;
            Ok((c[0].clone(), b))
        }
        // 整数 n を動く倍率
        [_, _] => {
            let at = |n: i64| change::put(t, &letters, &[Term::one(), Term::int(n)]);
            let a = at(1);
            let twice = change::put(t, &letters, &[Term::int(2), Term::one()]);
            let fits = [0, 2, 3, -1].into_iter().all(|n| equal(&at(n), &pow(a.clone(), Term::int(n)))) && equal(&twice, &mul(vec![Term::int(2), a.clone()]));
            fits.then_some((a, Term::zero())).ok_or_else(bad)
        }
        _ => Err(bad()),
    }
}

/// 倍率の種類
fn kind(a: &Term) -> Result<Act, String> {
    if let Some(angle) = turn(a) {
        // θ が 0 でない分数なら、θ/2π は無理数
        if super::super::rational(&angle).is_ok_and(|q| q.is_some()) {
            return Ok(Act::Swirl);
        }
        if let Ok(Some(q)) = super::super::rational(&div(angle, mul(vec![Term::int(2), Term::Atom(Atom::Pi)]))) {
            return u32::try_from(q.denominator()).map(|n| if n == 1 { Act::Still } else { Act::Spin(n) }).map_err(|_| "回転の次数が大きすぎます".into());
        }
    }
    let unsure = || format!("倍率 {} の大きさか角を、厳密に決められません", number(a));
    let long = square(a).ok_or_else(unsure)?;
    if !equal(&long, &Term::one()) {
        return Ok(Act::Scale);
    }
    let [x, y] = near(a).ok_or_else(unsure)?;
    let turn = y.atan2(x).rem_euclid(TAU) / TAU;
    for n in 2..=ROOTS {
        let k = turn * f64::from(n);
        if (k - k.round()).abs() < 1e-9 && equal(&pow(a.clone(), Term::int(i64::from(n))), &Term::one()) {
            return Ok(Act::Spin(n));
        }
    }
    // 有理数の座標の 1 のべき根は ±1・±i だけ
    let rational = re_im(a).is_some_and(|(x, y)| x.as_rat().is_some() && y.as_rat().is_some());
    if rational { Ok(Act::Swirl) } else { Err(format!("倍率 {} が 1 のべき根かを決められません", number(a))) }
}

/// 組の成分だけの文を、組に
fn tuple(t: &str) -> String {
    if split_args(t).is_some_and(|p| p.len() > 1) { format!("({t})") } else { t.into() }
}

/// 図の座標（0〜1 の 2 つ）を場所にする形
enum Figure {
    /// 円環: 1 つ目が半径の向き、2 つ目が角
    Ring { long: f64, turn: f64 },
    /// 扇形
    Cone { n: f64, reach: f64, at: [f64; 2] },
    /// 平面を実軸で折る: 1 つ目が高さ、2 つ目が横
    Half { reach: f64 },
}

impl Body for Figure {
    fn stage<'s>(&'s self, view: View, q: f64) -> Box<dyn Fn([f64; 2]) -> P3 + 's> {
        let q = if view == View::Domain { 0.0 } else { q };
        match self {
            Figure::Ring { long, turn } => Box::new(move |[u, v]| {
                let l = long - 1.0;
                let s = (long.powf(u) - 1.0) / l;
                let [x, y] = super::super::arc(l, s, q);
                let r = 1.0 + 0.5 * q * l + x;
                let angle = TAU * v + turn * u * (1.0 - q);
                [r * angle.cos(), r * angle.sin(), y]
            }),
            Figure::Cone { n, reach, at } => Box::new(move |[u, v]| {
                let (own, now) = (TAU / n, TAU / n + (TAU - TAU / n) * q);
                let k = own / now;
                let r = u * reach;
                let angle = v * now;
                [at[0] + r * k * angle.cos(), at[1] + r * k * angle.sin(), -r * (1.0 - k * k).max(0.0).sqrt()]
            }),
            Figure::Half { reach } => Box::new(move |[u, v]| [(2.0 * v - 1.0) * reach, u * reach, 0.0]),
        }
    }
}
