//! ちょうどの答えの文。証明できた階数だけを「階数は r」と書き、上下の界が離れていれば界のまま書く。
//!
//! 注の行の数は、答えが変わっても同じにする（スライダーを動かしたとき、下の行が揺れない）

use fieldnum::canonical::{Field, Ring};
use fieldnum::tensor_ranks::{self as core, two, Bounds, Number, Over, Simple, Why};

use super::surds::Surds;
use super::Given;
use crate::exact::radical_field::Rad;

/// 答え 1 つ: 種類の文と注
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Answer {
    pub kind: String,
    pub notes: Vec<String>,
}

pub(crate) const LARGE: &str = "テンソルが大きすぎて、厳密な計算が終わりません";

pub(crate) fn field(over: Over) -> &'static str {
    match over {
        Over::Real => "実数の上",
        Over::Complex => "複素数の上",
    }
}

pub(crate) fn list(v: &[usize]) -> String {
    format!("({})", v.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))
}

/// 添字（0 始まり）の文 `(1, 2, 1)`
pub(crate) fn place(at: &[usize]) -> String {
    list(&at.iter().map(|i| i + 1).collect::<Vec<_>>())
}

fn vector(v: &[Rad]) -> String {
    format!("({})", v.iter().map(Rad::shown).collect::<Vec<_>>().join(", "))
}

/// 単純テンソルの和の文 `(1, 0)⊗(1, 1)⊗(0, 1) + …`。0 項なら `0`
pub(crate) fn terms_text(terms: &[Simple<Rad>]) -> String {
    if terms.is_empty() {
        return "0".into();
    }
    terms.iter().map(|t| t.iter().map(|v| vector(v)).collect::<Vec<_>>().join("⊗")).collect::<Vec<_>>().join(" + ")
}

/// 既定の体: 成分が全部実数なら実数の上
pub(crate) fn natural(t: &Given) -> Over {
    if t.complex() { Over::Complex } else { Over::Real }
}

/// 展開の階数の並び
pub(crate) fn multilinear(t: &Given) -> Result<Vec<usize>, String> {
    let f = Surds::default();
    let r = core::multilinear(&f, &t.shape, &t.items);
    if f.stopped() { Err(LARGE.into()) } else { Ok(r) }
}

/// 一覧に書いてあって、すべての成分で確かめた分解: 項の数と、ベクトルが全部実数か
pub(crate) type Known = Option<(usize, bool)>;

/// CP 階数の界。書いてある分解の項の数も上界に使う。実数の上で聞いたのに実数でない成分があれば、断る
pub(crate) fn bounds(t: &Given, over: Over, known: Known) -> Result<Bounds, String> {
    if over == Over::Real && t.complex() {
        return Err(format!("{} の成分に実数でない数があるので、実数の上の CP 階数はありません（複素数の上なら rank_ℂ）", t.called()));
    }
    let mut b = core::cp_bounds(&Surds::default(), over, &t.shape, &t.items).ok_or(LARGE)?;
    if let Some((n, _)) = known.filter(|k| k.0 < b.high && (k.1 || over == Over::Complex)) {
        (b.high, b.why) = (n.max(b.low), Why::Written);
    }
    Ok(b)
}

/// `pu² + quv + rv²` の文
fn quadratic(c: &[Rad; 3]) -> String {
    let mut out = String::new();
    for (c, name) in c.iter().zip(["u²", "uv", "v²"]).filter(|x| !x.0.is_zero()) {
        let minus = Rad::rational(-crate::exact::num::Rat::ONE);
        let single = c.parts().count() == 1;
        let text = c.shown();
        let (sign, body) = match text.strip_prefix('−') {
            Some(b) if single => ("−", b.to_string()),
            _ => ("+", text),
        };
        let body = if *c == Surds::default().one() || *c == minus { String::new() } else if single && !body.contains('/') { body } else { format!("({body})") };
        out += &match (out.is_empty(), sign) {
            (true, "−") => format!("−{body}{name}"),
            (true, _) => format!("{body}{name}"),
            _ => format!(" {} {body}{name}", if sign == "−" { "−" } else { "+" }),
        };
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 超行列式と、断面の行列式
pub(crate) fn determinant(t: &Given) -> Result<(Rad, String), String> {
    if t.shape != [2, 2, 2] {
        return Err(format!("超行列式 Det は、形が 2×2×2 のテンソルだけ計算します（{} の形は {}）", t.called(), size(&t.shape)));
    }
    let f = Surds::default();
    let form = two::form(&f, &t.items);
    let d = two::hyperdeterminant(&f, &t.items);
    Ok((d.clone(), format!("断面 A = (t_1jk)・B = (t_2jk) で det(uA + vB) = {}。Det はこの式の判別式 q² − 4pr = {}", quadratic(&form), d.shown())))
}

/// 形の文 `2×3×2`
pub(crate) fn size(shape: &[usize]) -> String {
    shape.iter().map(usize::to_string).collect::<Vec<_>>().join("×")
}

/// どうして決まったか
fn reason(t: &Given, over: Over, b: &Bounds, multi: &[usize]) -> String {
    let (f, m) = (field(over), list(multi));
    let small = |t: &Given| {
        let core = core::compress(&Surds::default(), &t.shape, &t.items);
        let items = core.items;
        let long: Vec<usize> = core.shape.into_iter().filter(|n| *n > 1).collect();
        (long == [2, 2, 2]).then_some(items)
    };
    let form = || small(t).map(|x| quadratic(&two::form(&Surds::default(), &x))).unwrap_or_default();
    // 切り詰めた 2×2×2 か、もとのままか
    let cut = if t.shape == [2, 2, 2] { "" } else { "（1 次独立な断面だけを残した 2×2×2 で）" };
    match &b.why {
        Why::Zero => "成分がすべて 0（項の要らない和）".into(),
        Why::Simple => format!("展開の階数が {m} ですべて 1 なので、単純テンソル a⊗b⊗⋯ 1 つ"),
        Why::Matrix => format!("展開の階数が {m} で、2 以上の軸が 2 本だけなので、行列と同じ"),
        Why::Hyperdeterminant(s) => {
            let what = match (over, s) {
                (Over::Real, 1..) => "の判別式が正で、違う実数の根が 2 つ",
                (Over::Real, ..=-1) => "の判別式が負で、実数の根が無い",
                (_, 0) => "の判別式が 0 で、根が重なる",
                _ => "の判別式が 0 でなく、違う根が 2 つ",
            };
            format!("展開の階数が {m} で、det(uA + vB) = {}{cut} {what}", form())
        }
        Why::HyperdeterminantComplex(zero) => format!("展開の階数が {m} で、det(uA + vB) = {}{cut} の判別式が 0 {}", form(), if *zero { "で、根が重なる" } else { "でなく、違う根が 2 つ" }),
        Why::Pencil { m: a, n, normal, heavy } => format!("展開の階数が {m}。断面 2 枚の束 sA + B の不変因子のうち、{f}で違う 1 次式の積にならないものが {heavy} 個なので {a} + {n} − {normal} + {heavy}（ヤ・ヤの定理）"),
        Why::Squeezed => format!("展開の階数が {m}。{}から {} 以上で、断面ごとに分けた和がその項の数で書ける", below(t, b), b.low),
        Why::Written if b.low == b.high => format!("展開の階数が {m}。{}から {} 以上で、書いてある分解がその項の数", below(t, b), b.low),
        Why::Written => format!("展開の階数が {m}。{}から {} 以上、書いてある分解の項の数から {} 以下", below(t, b), b.low, b.high),
        Why::Open => format!("展開の階数が {m}。{}から {} 以上、断面ごとに分けた和で {} 以下", below(t, b), b.low, b.high),
    }
}

/// 下界の出どころ
fn below(t: &Given, b: &Bounds) -> String {
    match b.wedge {
        Some((k, r, by)) => format!("軸 {} のベクトルとの ∧ を取った行列の階数 {r}（単純テンソル 1 つからは {by}）", k + 1),
        None => format!("{}の階数 {} ", split(t, &b.rows), b.low),
    }
}

fn split(t: &Given, rows: &[usize]) -> String {
    let axes = |v: Vec<usize>| v.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join("・");
    format!("軸 {} と {} に分けた行列", axes(rows.to_vec()), axes((0..t.shape.len()).filter(|k| !rows.contains(k)).collect()))
}

/// CP 階数の答え。注は 2 行（決まった理由・手で確かめられる分解か、もう片方の体）
pub(crate) fn rank(t: &Given, over: Over, known: Known) -> Result<Answer, String> {
    let b = bounds(t, over, known)?;
    let f = field(over);
    let head = match b.exact() {
        Some(r) => format!("{f}の CP 階数 {r}"),
        None => format!("{f}の CP 階数は {} 以上 {} 以下（どれかは、ここでは決められません）", b.low, b.high),
    };
    let written = two::decomposition(&Surds::default(), over, &t.shape, &t.items);
    let shown = match (&written, b.exact()) {
        (Some(w), Some(r)) if w.len() == r => format!("{r} 項の分解（すべての成分で確かめた）: {} = {}", t.called(), terms_text(w)),
        (_, Some(r)) if b.why == Why::Written => format!("{r} 項の分解は、式の一覧に書いてあるもの（すべての成分で確かめた）"),
        (_, Some(r)) => format!("{r} 項の分解は、根号で書けないか、ここでは作れません（階数は上の理由から決まる）"),
        _ => "分解を {T}=a⊗b⊗c+⋯ と書いた行が正しければ、その項の数が上界になります".replace("{T}", if t.name.is_empty() { "T" } else { &t.name }),
    };
    let other = match (over, t.complex()) {
        (Over::Real, _) => Some(Over::Complex),
        (Over::Complex, false) => Some(Over::Real),
        _ => None,
    };
    let beside = other.and_then(|o| Some((o, bounds(t, o, known).ok()?))).map(|(o, b)| match b.exact() {
        Some(r) => format!("。{}では {r}", field(o)),
        None => format!("。{}では {} 以上 {} 以下", field(o), b.low, b.high),
    });
    Ok(Answer { kind: format!("{head}{}", beside.unwrap_or_default()), notes: vec![reason(t, over, &b, &multilinear(t)?), shown] })
}

/// 境界階数の界: 下は展開の階数の最大（近づいても展開の階数は極限より小さくならない）、上は CP 階数の上界か、作った 2 項の列
pub(crate) struct Border {
    pub low: usize,
    pub high: usize,
    /// 下界の出どころ（「…から」に続く言葉）
    pub from: &'static str,
    /// 2 項で近づく列を作れたか
    pub made: Option<two::Tangent<Rad>>,
}

/// 実数の上で超行列式が負なら 3: 実数の 2 項の和の判別式は 0 以上で、負という条件は近くでも変わらないので、2 項の和では近づけない
/// （大きい形でも、切り詰める行列を掛けると 2×2×2 の話になる）
pub(crate) fn border(t: &Given, over: Over, known: Known) -> Result<Border, String> {
    let b = bounds(t, over, known)?;
    let f = Surds::default();
    let low = core::low_bound(&f, &core::compress(&f, &t.shape, &t.items)).0;
    if f.stopped() {
        return Err(LARGE.into());
    }
    let negative = over == Over::Real && matches!(b.why, Why::Hyperdeterminant(s) if s < 0);
    let (low, from) = if negative { (low.max(3), "判別式の符号") } else { (low, "行列の階数") };
    let made = if t.shape.len() == 3 { two::approach(&Surds::default(), &t.shape, &t.items) } else { None };
    Ok(Border { low, from, high: if made.is_some() { b.high.min(2) } else { b.high }, made })
}

/// 境界階数の答え。注は 2 行
pub(crate) fn border_rank(t: &Given, over: Over, known: Known) -> Result<Answer, String> {
    let (b, r) = (border(t, over, known)?, bounds(t, over, known)?);
    let f = field(over);
    let cp = r.exact().map_or(format!("{} 以上 {} 以下", r.low, r.high), |r| r.to_string());
    let kind = if b.low == b.high { format!("{f}の境界階数 {}（CP 階数は {cp}）", b.low) } else { format!("{f}の境界階数は {} 以上 {} 以下（CP 階数は {cp}）", b.low, b.high) };
    let from = if r.wedge.is_some() { below(t, &r) } else { "展開の階数".into() };
    let below = if b.from == "行列の階数" {
        format!("下界: {from}から {} 以上（行列の階数なので、{} へ近づく途中で、これより小さくはならない）", b.low, t.called())
    } else {
        format!("下界: 判別式が負なので {} 以上（{} の近くでも負のまま。実数の 2 項の和の判別式は 0 以上なので、近づけない）", b.low, t.called())
    };
    let above = match &b.made {
        Some(m) => format!("上界: h → 0 で {} → {}", near_text(m), t.called()),
        None => format!("上界: CP 階数の上界 {}（それより少ない項で近づく列は、ここでは作っていません）", b.high),
    };
    Ok(Answer { kind, notes: vec![below, above] })
}

/// 近づく列の文 `(1/h)[(a + ha′)⊗(b + hb′)⊗(c + hc′) − a⊗b⊗c]` と、使ったベクトル
pub(crate) fn near_text(m: &two::Tangent<Rad>) -> String {
    let ab = ["a", "b", "c"];
    let given = (0..3).map(|k| format!("{} = {}・{}′ = {}", ab[k], vector(&m.base[k]), ab[k], vector(&m.moved[k]))).collect::<Vec<_>>().join("、");
    format!("(1/h)((a+ha′)⊗(b+hb′)⊗(c+hc′) − a⊗b⊗c)（{given}）")
}

/// 展開の行列（計算エンジンの行列の文）と、並べ方の注
pub(crate) fn unfolding(t: &Given, axis: usize) -> Result<(String, String), String> {
    let d = t.shape.len();
    if axis == 0 || axis > d {
        return Err(format!("{} の軸は {d} 本なので、展開 {}_({axis}) はありません（1〜{d}）", t.called(), if t.name.is_empty() { "T" } else { &t.name }));
    }
    let m = core::unfolding(&t.shape, &t.items, axis - 1);
    let text = m.a.chunks(m.cols.max(1)).map(|r| r.iter().map(Rad::engine).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";");
    Ok((format!("⟦{text}⟧"), format!("{} の軸 {axis} の展開: 行が {axis} 番目の番号、列は{}", t.called(), order(&t.shape, axis - 1))))
}

/// 列の並べ方: 残りの番号の組を、後ろの番号から先に動かした順
pub(crate) fn order(shape: &[usize], axis: usize) -> String {
    let rest: Vec<String> = (1..=shape.len()).filter(|k| *k != axis + 1).map(|k| k.to_string()).collect();
    let all = core::columns_of(shape, axis);
    let shown: Vec<String> = all.iter().take(4).map(|c| list(c)).collect();
    let tail = if all.len() > 4 { format!(", …, {}", list(&all[all.len() - 1])) } else { String::new() };
    if rest.len() == 1 {
        return format!("{} 番目の番号の順", rest[0]);
    }
    format!("残りの番号（{} 番目）の組を {}{tail} の順（後ろの番号から先に動かす）", rest.join("・"), shown.join(", "))
}

/// 書いた分解 $T=\sum a_r\otimes b_r\otimes\cdots$ の答え。`right` は右辺の成分、`count` は右辺の単純テンソルの数
pub(crate) fn written(t: &Given, right: &Given, count: usize) -> Result<Answer, String> {
    let f = Surds::default();
    if t.shape != right.shape {
        return Err(format!("左の形は {}、右の形は {} なので、比べられません", size(&t.shape), size(&right.shape)));
    }
    if let Some((at, a, b)) = core::first_difference(&f, &t.shape, &t.items, &right.items) {
        return Ok(Answer { kind: format!("成り立たない（偽）。成分 {} が、左 {}・右 {}", place(&at), a.shown(), b.shown()), notes: vec![format!("右は {count} 項の和。違う分解からは、階数のことは何も言えません")] });
    }
    let over = natural(t);
    let b = bounds(t, over, None)?;
    let high = b.high.min(count);
    let what = match (b.low, high) {
        (l, h) if l == h && h == count => format!("{}の CP 階数はちょうど {h}（これより少ない項では書けない）", field(over)),
        (l, h) if l == h => format!("{}の CP 階数は {h} なので、もっと少ない項でも書ける", field(over)),
        (l, h) => format!("{}の CP 階数は {l} 以上 {h} 以下", field(over)),
    };
    Ok(Answer { kind: format!("成り立つ（真）。{} の {count} 項の分解。全部の成分（{} 個）で等しい", t.called(), t.items.len()), notes: vec![format!("{what}。{}", reason(t, over, &b, &multilinear(t)?))] })
}

/// 対称テンソルの斉次多項式の文。変数は 3 つまで x・y・z
pub(crate) fn polynomial(t: &Given) -> Result<String, String> {
    let f = Surds::default();
    let n = t.shape.first().copied().unwrap_or(0);
    let p = core::symmetric::polynomial(&f, &t.shape, &t.items);
    let mut out = String::new();
    // x の次数の高い順
    for (e, c) in p.iter().rev() {
        let mono: String = e
            .iter()
            .enumerate()
            .filter(|(_, k)| **k > 0)
            .map(|(i, k)| {
                let v = if n <= 3 { ["x", "y", "z"][i].to_string() } else { format!("x_{}", i + 1) };
                if *k == 1 { v } else { v + &k.to_string().chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - '0' as usize]).collect::<String>() }
            })
            .collect();
        let single = c.parts().count() == 1;
        let text = c.shown();
        let (minus, body) = match text.strip_prefix('−') {
            Some(b) if single => (true, b.to_string()),
            _ => (false, if single { text } else { format!("({text})") }),
        };
        let body = if body == "1" { mono } else { body + &mono };
        out += &match (out.is_empty(), minus) {
            (true, true) => format!("−{body}"),
            (true, false) => body,
            (false, true) => format!(" − {body}"),
            (false, false) => format!(" + {body}"),
        };
    }
    Ok(if out.is_empty() { "0".into() } else { out })
}

/// 重なる特異値
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Singular {
    /// 値の 2 乗の厳密な数（1 次・2 次の因子から出たとき）
    pub square: Option<Rad>,
    pub value: f64,
    /// 重なり（特異値が 0 でないもの）
    pub times: usize,
}

impl Singular {
    pub fn text(&self) -> String {
        let one = match &self.square {
            Some(q) => match q.sqrt() {
                Some(r) => r.shown(),
                None => format!("√({})", q.shown()),
            },
            None => format!("約 {}", crate::limit::number_text(self.value)),
        };
        if self.times > 1 { format!("{one}（{} 重）", self.times) } else { one }
    }
}

/// 展開 $T_{(k)}$ の 0 でない特異値（大きい順）。重なりは、$T_{(k)}T_{(k)}^*$ の固有多項式の重なる因子から、ちょうど数える
pub(crate) fn singular(t: &Given, axis: usize) -> Result<Vec<Singular>, String> {
    let f = Surds::default();
    let m = core::unfolding(&t.shape, &t.items, axis);
    // 行と列の少ない側で
    let vectors: Vec<Vec<&Rad>> = if m.rows <= m.cols { (0..m.rows).map(|i| (0..m.cols).map(|j| m.at(i, j)).collect()).collect() } else { (0..m.cols).map(|j| (0..m.rows).map(|i| m.at(i, j)).collect()).collect() };
    let n = vectors.len();
    let g = vectors.iter().flat_map(|x| vectors.iter().map(move |y| (x, y))).map(|(x, y)| x.iter().zip(y).fold(f.zero(), |s, (a, b)| f.add(&s, &f.mul(a, &b.conj())))).collect();
    let p = fieldnum::canonical::charpoly(&f, &fieldnum::canonical::Mat::new(n, n, g));
    let mut out = Vec::new();
    for (q, times) in core::pencil::multiplicities(&f, &p) {
        let half = f.inv(&f.int(2));
        let exact: Option<Vec<Rad>> = match q.len() {
            2 => Some(vec![f.neg(&q[0])]),
            3 => f.root(&f.sub(&f.mul(&q[1], &q[1]), &f.mul(&f.int(4), &q[0]))).map(|d| [f.sub(&d, &q[1]), f.neg(&f.add(&d, &q[1]))].iter().map(|x| f.mul(x, &half)).collect()),
            _ => None,
        };
        match exact {
            Some(v) => out.extend(v.into_iter().filter(|x| !x.is_zero()).map(|x| Singular { value: super::surds::approx(&x).0.max(0.0).sqrt(), square: Some(x), times })),
            // 0 の根は、別の因子 t になっている（割り切れるときだけ外す）
            None => {
                let q: Vec<f64> = q.iter().skip(usize::from(q[0].is_zero())).map(|c| super::surds::approx(c).0).collect();
                out.extend(roots(&q).into_iter().map(|x| Singular { square: None, value: x.max(0.0).sqrt(), times }));
            }
        }
    }
    if f.stopped() {
        return Err(LARGE.into());
    }
    out.sort_by(|a, b| b.value.total_cmp(&a.value));
    Ok(out)
}

/// 根が全部実数で重ならない多項式の根（微分の根の間に 1 つずつ）
fn roots(p: &[f64]) -> Vec<f64> {
    let d = p.len() - 1;
    if d == 0 {
        return Vec::new();
    }
    if d == 1 {
        return vec![-p[0] / p[1]];
    }
    let slope: Vec<f64> = p.iter().enumerate().skip(1).map(|(k, c)| c * k as f64).collect();
    let far = 1.0 + p[..d].iter().map(|c| (c / p[d]).abs()).fold(0.0, f64::max);
    let mut ends = vec![-far];
    ends.extend(roots(&slope));
    ends.push(far);
    let at = |x: f64| p.iter().rev().fold(0.0, |s, c| s * x + c);
    ends.windows(2)
        .map(|w| {
            let (mut a, mut b) = (w[0], w[1]);
            let up = at(b) > at(a);
            for _ in 0..200 {
                let m = (a + b) / 2.0;
                if (at(m) > 0.0) == up { b = m } else { a = m }
            }
            (a + b) / 2.0
        })
        .collect()
}

/// 特異値の文。重なる特異値には、向きが 1 本に決まらないことを添える
pub(crate) fn singular_text(t: &Given) -> Result<(String, String), String> {
    let all = (0..t.shape.len()).map(|k| singular(t, k)).collect::<Result<Vec<_>, _>>()?;
    let one = |(k, s): (usize, &Vec<Singular>)| format!("T_({}): {}", k + 1, if s.is_empty() { "0 だけ".into() } else { s.iter().map(Singular::text).collect::<Vec<_>>().join(", ") });
    let values = all.iter().enumerate().map(one).collect::<Vec<_>>().join(" ／ ");
    let twice: Vec<String> = all.iter().enumerate().flat_map(|(k, s)| s.iter().filter(|x| x.times > 1).map(move |x| (k, x.times))).map(|(k, n)| format!("軸 {} の {n} 次元", k + 1)).collect();
    let note = if twice.is_empty() {
        "0 でない特異値は重ならないので、それぞれの特異ベクトルは向き（符号・位相）を除いて 1 本に決まる".into()
    } else {
        format!("重なる特異値の特異ベクトルは 1 本に決まらない。決まるのは部分空間（{}）だけで、画面の因子はその基底の 1 つ", twice.join("・"))
    };
    Ok((values.replace("T_(", &format!("{}_(", if t.name.is_empty() { "T" } else { &t.name })), note))
}

/// 対称か・交代かと、対応する式の文
pub(crate) fn symmetry(t: &Given) -> Result<Answer, String> {
    let f = Surds::default();
    let d = t.shape.len();
    let pair = |x: &[Vec<usize>; 2]| format!("成分 {} が {}、{} が {}", place(&x[0]), t.items[core::flat(&t.shape, &x[0])].shown(), place(&x[1]), t.items[core::flat(&t.shape, &x[1])].shown());
    match core::symmetric::symmetric(&f, &t.shape, &t.items) {
        Ok(()) => {
            let p = polynomial(t)?;
            let mut notes = vec![format!("対応する {d} 次の斉次多項式（どの軸にも同じベクトルを入れた値）: {p}")];
            if t.shape == [2, 2, 2] {
                let form = core::symmetric::polynomial(&f, &t.shape, &t.items);
                let disc = core::symmetric::cubic_discriminant(&f, &form);
                notes.push(format!("3 次形式の判別式 {} は、超行列式 {} の −27 倍", disc.shown(), two::hyperdeterminant(&f, &t.items).shown()));
            }
            Ok(Answer { kind: format!("対称テンソル（{d} 本の軸をどう入れ替えても同じ）"), notes })
        }
        Err(None) => Ok(Answer { kind: format!("軸の長さが違う（{}）ので、対称とも交代とも言えません", size(&t.shape)), notes: Vec::new() }),
        Err(Some(x)) => match core::symmetric::alternating(&f, &t.shape, &t.items) {
            Ok(()) if d == 2 => Ok(Answer { kind: "交代テンソル（軸を入れ替えると符号が変わる）".into(), notes: vec![simple_two_form(t)] }),
            Ok(()) => Ok(Answer { kind: "交代テンソル（軸を入れ替えると符号が変わる）".into(), notes: Vec::new() }),
            Err(_) => Ok(Answer { kind: format!("対称でない。{}", pair(&x)), notes: Vec::new() }),
        },
    }
}

/// 交代な $(p_{ij})$ が 1 つの外積 $u\wedge v$ か（プリュッカー関係式）
fn simple_two_form(t: &Given) -> String {
    let f = Surds::default();
    let n = t.shape[0];
    match core::symmetric::pluecker(&f, n, &t.items) {
        Some(([i, j, k, l], v)) => {
            let p = |a: usize, b: usize| format!("p{}{}", a + 1, b + 1);
            format!("プリュッカー関係式 {}{} − {}{} + {}{} が {} で 0 でないので、1 つの u∧v では書けない", p(i, j), p(k, l), p(i, k), p(j, l), p(i, l), p(j, k), v.shown())
        }
        None => match core::symmetric::plane(&f, n, &t.items) {
            Some((u, v)) => format!("プリュッカー関係式がすべて 0 なので u∧v = u⊗v − v⊗u と書ける: u = {}、v = {}（平面を表す）", vector(&u), vector(&v)),
            None => "0（平面を表さない）".into(),
        },
    }
}

/// TT 分解の内部の次元
pub(crate) fn train(t: &Given) -> Result<Vec<usize>, String> {
    let f = Surds::default();
    let r = core::train_ranks(&f, &t.shape, &t.items);
    if f.stopped() { Err(LARGE.into()) } else { Ok(r) }
}
