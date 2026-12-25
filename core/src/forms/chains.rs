//! 鎖（文書 39 の WF3）: 片 =（写像・もとの範囲・重み）の並びと、その境界 $\partial$。
//!
//! - 片のもとの範囲は $a_1\le t_1\le b_1,\ a_2(t_1)\le t_2\le b_2(t_1),\dots$（端は、前の文字の式でもよい）。箱も、単体 $\{x_i\ge0,\ \sum x_i\le1\}$ も、
//!   $g(x)\le y\le h(x)$ で挟んだ範囲も、この 1 つの形
//! - 境界は、文字を 1 つずつ端に止めた面の和。向きは「外向きが先頭」で、符号は並べ替えの符号の芯 [`fieldnum::exterior`] が決める。
//!   箱なら $\sum_i(-1)^{i+1}(\text{上の面}-\text{下の面})$、単体なら頂点を抜く順の $(-1)^i$ と同じになる
//! - つぶれた面（円板の $r=0$ など）は落とし、同じ面を逆に回る 2 つは打ち消す（[`gathered`]）。$\partial\partial=0$ は、この打ち消しで空の並びになる
//! - 集合の境界（位相の境界）とは別のもの。集合の和 $C_1\cup C_2$ は鎖にしない（重なりを 2 度数えないので、和と違う）
//!
//! 範囲の文から片を作るのは [`super::shapes`]、積分と等式の行は [`super::stokes`]。

use fieldnum::exterior;

use super::algebra::Coord;
use super::integral::bare;
use super::operate::{engine_text, Map};
use super::read::{Book, Text};
use super::shapes::Region;
use crate::exact::assume::Assumptions;
use crate::exact::diff::{subst, subst_checked};
use crate::exact::term::{self, Term};
use crate::exact::vanish;
use crate::parser::{Rel, Tok};

/// 媒介変数 1 つと、その端
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Arg {
    pub name: String,
    pub lo: Term,
    pub hi: Term,
}

/// 片 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Cell {
    pub args: Vec<Arg>,
    /// 点の成分（媒介変数の式）
    pub comps: Vec<Term>,
    /// 符号のついた重み
    pub weight: Term,
    /// 行の下に書く名前（「r = 2」）
    pub label: String,
    /// 境界の面なら、もとの片と文字の番号
    pub(super) face_of: Option<(usize, usize)>,
    /// 端が正確な式でなく、近い分数（積分の値も「約」にする）
    pub(super) rough: bool,
    /// 端で縦に向く曲線のある片（数値の積分で、端に点を集める）
    pub(super) bent: bool,
    /// 端の面の名前: 文字・上の端か・行の下に書く名前（「x⁴ + y⁴ = 1」。無ければ「r = 1」）
    pub(super) marks: Vec<(String, bool, String)>,
}

/// 鎖
#[derive(Debug, Clone, Default)]
pub(super) struct Chain {
    /// 片の次元
    pub dims: usize,
    /// 点の成分の数
    pub n: usize,
    /// 点の成分の文字（集合 `⦃(q,p)∣…⦄` の q, p。決まっていなければ、形式から）
    pub coords: Option<Vec<String>>,
    pub cells: Vec<Cell>,
    /// 向きの決め方
    pub sense: Vec<String>,
    /// 範囲が、縁の点を含まない
    pub open: bool,
    /// 端の ∞ を [`CUT`] で切った
    pub cut: bool,
    /// 打ち消した面の組の数
    pub cancelled: usize,
    /// 1 点か線につぶれた、内側の縁
    pub collapsed: Vec<String>,
    /// 同じ辺を同じ向きに 2 度通る縁（向きの付かない面）
    pub twisted: Vec<String>,
    /// 切り分けた範囲（[`super::sweep`]）の縁。片の面からでなく、じかに求めたもの
    pub edge: Option<Vec<Cell>>,
    /// 閉じた曲線だけの鎖（[`Chain::edge`] から作った縁）。境界は空
    pub closed: bool,
    /// 今までの積分の道より、鎖の道のほうが正確な範囲（斜めの 2 次式・同次式・切り分けた範囲）
    pub fine: bool,
}

/// 端の ∞ の代わりに置く文字（後で N → ∞）
pub(super) const CUT: &str = "N";

/// 名前・括弧・倍をたどる深さの上限（y = … y … のような行が自分自身をたどり続けないように、小さく）
const DEEP: usize = 8;

/// 片の数の上限（文字のままの式を扱うので、これより多いと 1 秒に収まらない）
const MOST: usize = 400;
pub(super) const LARGE: &str = "計算が大きすぎる（鎖の片が多すぎます）";

/// 整理した式
pub(super) fn tidy(t: &Term) -> Term {
    if matches!(t, Term::Num(_) | Term::Sym(_)) {
        return t.clone();
    }
    vanish::simple(t, &Assumptions::new())
}

/// 文字を同時に入れ替えた式（整理する）
pub(super) fn put(t: &Term, with: &[(String, Term)]) -> Term {
    let mark = |k: usize| format!("#put{k}");
    let marked = with.iter().enumerate().fold(t.clone(), |t, (k, (v, _))| subst(&t, v, &Term::Sym(mark(k))));
    let out = with.iter().enumerate().fold(marked, |t, (k, (_, e))| subst(&t, &mark(k), e));
    tidy(&out)
}

pub(super) fn uses(t: &Term, v: &str) -> bool {
    crate::exact::solve::contains(t, v)
}

/// 数の式の f64 の値
pub(super) fn number(t: &Term) -> Option<f64> {
    if !t.is_number() || t.has_division_by_zero() {
        return None;
    }
    let v = crate::exact::ball::eval(t, 80).ok()?.to_f64();
    v.0.is_finite().then_some(v.0)
}

/// 行の下に書く式（長い式は None）
pub(super) fn plainly(t: &Term) -> Option<String> {
    Some(crate::views::forms::value_words(t)).filter(|s| s.chars().count() <= 24)
}

/// 範囲の文の、行の下に書く形
fn titled(text: &str) -> String {
    let t = Text::read(text);
    let words = t.map(|t| (0..t.toks.len()).map(|k| t.var(k).map_or_else(|| t.slice(k, k + 1), crate::expand::screen_name)).collect::<String>());
    words.unwrap_or_else(|| text.to_string()).replace(' ', "")
}

impl Cell {
    /// 点 1 つ（0 次元の片）でない片の、文字の組。範囲の幅が 0 か、点が文字によらなければ、つぶれた片
    fn collapsed(&self) -> bool {
        self.args.iter().enumerate().any(|(k, a)| {
            tidy(&term::sub(a.hi.clone(), a.lo.clone())).is_zero()
                || !self.comps.iter().any(|c| uses(c, &a.name)) && !self.args[k + 1..].iter().any(|b| uses(&b.lo, &a.name) || uses(&b.hi, &a.name))
        })
    }

    /// 文字 k を端 `to` に止めた面
    fn face(&self, k: usize, to: &Term, high: bool) -> Option<Cell> {
        let v = &self.args[k].name;
        let fix = |t: &Term| subst_checked(t, v, to).ok().map(|t| tidy(&t));
        // 外向きの文字 k を先頭に置いた並びの符号
        let order: Vec<usize> = std::iter::once(k).chain((0..self.args.len()).filter(|j| *j != k)).collect();
        let odd = exterior::sorted(&order)?.1;
        let args = self.args.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, a)| Some(Arg { name: a.name.clone(), lo: fix(&a.lo)?, hi: fix(&a.hi)? })).collect::<Option<Vec<_>>>()?;
        let own = self.marks.iter().find(|m| m.0 == *v && m.1 == high).map(|m| m.2.clone());
        let at = own.unwrap_or_else(|| format!("{} = {}", crate::expand::screen_name(v), plainly(to).unwrap_or_else(|| "…".into())));
        Some(Cell {
            args,
            comps: self.comps.iter().map(fix).collect::<Option<_>>()?,
            weight: if odd == high { term::neg(self.weight.clone()) } else { self.weight.clone() },
            label: if self.label.is_empty() { at } else { format!("{}, {at}", self.label) },
            face_of: None,
            rough: self.rough,
            bent: self.bent,
            marks: self.marks.iter().filter(|m| m.0 != *v).cloned().collect(),
        })
    }

    /// もとの範囲を箱 $[0,1]^k$ にそろえた点の成分（文字は `#0`・`#1`・…）
    pub(super) fn straight(&self) -> Vec<Term> {
        let mut with: Vec<(String, Term)> = Vec::new();
        for (k, a) in self.args.iter().enumerate() {
            let (lo, hi) = (put(&a.lo, &with), put(&a.hi, &with));
            let value = term::add(vec![lo.clone(), term::mul(vec![term::sub(hi, lo), Term::Sym(unit(k))])]);
            with.push((a.name.clone(), value));
        }
        self.comps.iter().map(|c| put(c, &with)).collect()
    }
}

fn unit(k: usize) -> String {
    format!("#{k}")
}

/// 箱の文字の並べ替えと裏返し（番号の並び・裏返す文字・向きが逆か）。3 次元より上は、そのままだけ
fn symmetries(k: usize) -> Vec<(Vec<usize>, Vec<bool>, bool)> {
    if k > 3 {
        return vec![((0..k).collect(), vec![false; k], false)];
    }
    let orders = (0..k).fold(vec![Vec::new()], |lists: Vec<Vec<usize>>, _| lists.iter().flat_map(|l| (0..k).filter(|j| !l.contains(j)).map(|j| [l.as_slice(), &[j]].concat()).collect::<Vec<_>>()).collect());
    let mut out = Vec::new();
    for o in orders {
        let odd = exterior::sorted(&o).is_some_and(|s| s.1);
        for bits in 0..1usize << k {
            out.push((o.clone(), (0..k).map(|j| bits >> j & 1 == 1).collect(), odd != (bits.count_ones() % 2 == 1)));
        }
    }
    out
}

/// 片の動き方（もとの範囲を箱にそろえた成分）と、並べ替えても動かない真ん中の点
struct Trace {
    k: usize,
    straight: Vec<Term>,
    middle: Option<Vec<f64>>,
    probe: Vec<Term>,
    here: Option<Vec<f64>>,
}

fn near(a: &[f64], b: &[f64]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 1e-9 * (1.0 + x.abs() + y.abs()))
}

impl Trace {
    fn of(cell: &Cell) -> Trace {
        let k = cell.args.len();
        let straight = cell.straight();
        let middle = Trace::at(&straight, &vec![Term::rat(1, 2); k]);
        let probe: Vec<Term> = (0..k).map(|j| Term::rat([1, 2, 3, 5][j % 4], [7, 11, 13, 17][j % 4])).collect();
        let here = middle.is_some().then(|| Trace::at(&straight, &probe)).flatten();
        Trace { k, straight, middle, probe, here }
    }

    fn at(s: &[Term], p: &[Term]) -> Option<Vec<f64>> {
        let with: Vec<(String, Term)> = p.iter().enumerate().map(|(k, v)| (unit(k), v.clone())).collect();
        s.iter().map(|c| number(&with.iter().fold(c.clone(), |t, (v, e)| subst(&t, v, e)))).collect()
    }

    /// 同じ点の集まりを動くか。動くなら、向きが逆か
    fn same(&self, o: &Trace) -> Option<bool> {
        if self.k != o.k || self.straight.len() != o.straight.len() {
            return None;
        }
        // 数にならない成分（切った端 N の入った面）は、文字のまま同じときだけ
        let fits = match (&o.middle, &self.middle) {
            (Some(a), Some(b)) => near(a, b),
            (None, None) => true,
            _ => false,
        };
        if !fits {
            return None;
        }
        let hit = symmetries(self.k).into_iter().find(|(order, flips, _)| {
            let moved: Vec<Term> = order.iter().zip(flips).map(|(j, f)| if *f { term::sub(Term::one(), o.probe[*j].clone()) } else { o.probe[*j].clone() }).collect();
            let likely = match &o.here {
                Some(h) => Trace::at(&self.straight, &moved).is_some_and(|p| near(h, &p)),
                None => order.iter().enumerate().all(|(i, j)| i == *j) && flips.iter().all(|f| !f),
            };
            likely && {
                let with: Vec<(String, Term)> = order.iter().zip(flips).enumerate().map(|(i, (j, f))| (unit(i), if *f { term::sub(Term::one(), Term::Sym(unit(*j))) } else { Term::Sym(unit(*j)) })).collect();
                self.straight.iter().zip(&o.straight).all(|(a, b)| tidy(&term::sub(put(a, &with), b.clone())).is_zero())
            }
        });
        hit.map(|h| h.2)
    }
}

/// 同じ片（点の動き方が同じもの）を 1 つにまとめ、重みが 0 になったものを消す
fn gathered(cells: Vec<Cell>, chain: &mut Chain) {
    let mut kept: Vec<(Cell, Trace)> = Vec::new();
    for cell in cells {
        let own = Trace::of(&cell);
        let hit = kept.iter().enumerate().filter(|(_, o)| !o.0.weight.is_zero()).find_map(|(i, o)| Some((i, o.1.same(&own)?)));
        let Some((i, reversed)) = hit else {
            kept.push((cell, own));
            continue;
        };
        let old = &mut kept[i].0;
        let more = if reversed { term::neg(cell.weight.clone()) } else { cell.weight.clone() };
        let sum = tidy(&term::add(vec![old.weight.clone(), more]));
        if sum.is_zero() {
            chain.cancelled += 1;
        } else if let (Some(a), Some(b)) = (old.face_of, cell.face_of) {
            // 1 枚の片の向かい合う面が、同じ向きに重なる
            if a == b {
                chain.twisted.push(old.label.clone());
            }
        }
        old.weight = sum;
    }
    chain.cells = kept.into_iter().map(|s| s.0).filter(|c| !c.weight.is_zero()).collect();
}

impl Chain {
    /// 境界 $\partial$
    pub(super) fn boundary(&self) -> Result<Chain, String> {
        if self.dims == 0 {
            return Err("点の境界はありません（∂ は 1 次元以上の範囲に使ってください）".into());
        }
        let mut out = Chain { dims: self.dims - 1, cells: Vec::new(), sense: self.sense.clone(), cancelled: 0, twisted: Vec::new(), edge: None, closed: self.edge.is_some(), ..self.clone() };
        if let Some(edge) = &self.edge {
            out.cells = edge.clone();
            return Ok(out);
        }
        if self.closed {
            out.cancelled = self.cells.len();
            return Ok(out);
        }
        gathered(self.faces()?, &mut out);
        out.cells.iter_mut().for_each(|c| c.face_of = None);
        Ok(out)
    }

    /// 片の面の全部（打ち消す前）
    fn faces(&self) -> Result<Vec<Cell>, String> {
        if self.cells.len() * self.dims * 2 > MOST {
            return Err(LARGE.into());
        }
        let mut faces = Vec::new();
        for (c, cell) in self.cells.iter().enumerate() {
            for (k, a) in cell.args.iter().enumerate() {
                for (to, high) in [(&a.hi, true), (&a.lo, false)] {
                    let f = cell.face(k, to, high).ok_or("範囲の縁で、写像の値が決まりません")?;
                    if f.collapsed() {
                        // 線や点につぶれた面。その縁どうしも打ち消し合うので、落としても ∂∂ = 0 のまま
                        continue;
                    }
                    faces.push(Cell { face_of: Some((c, k)), ..f });
                }
            }
        }
        Ok(faces)
    }

    /// 重みを掛ける
    pub(super) fn times(mut self, by: &Term) -> Chain {
        for list in std::iter::once(&mut self.cells).chain(&mut self.edge) {
            list.iter_mut().for_each(|c| c.weight = tidy(&term::mul(vec![by.clone(), c.weight.clone()])));
            list.retain(|c| !c.weight.is_zero());
        }
        self
    }

    /// 何枚も貼って作った面（立体）に向きが付くか。辺の全体が重なる所だけを、貼った所と見る。
    /// 貼った所が無ければ None、あれば説明の文
    pub(super) fn glued(&self) -> Option<String> {
        const MANY: usize = 24;
        if self.dims < 2 || self.cells.len() < 2 || self.cells.len() > MANY || self.edge.is_some() {
            return None;
        }
        let faces: Vec<(usize, f64, Trace)> = Chain { cells: self.cells.clone(), ..self.clone() }.faces().ok()?.into_iter().map(|f| Some((f.face_of?.0, number(&f.weight)?.signum(), Trace::of(&f)))).collect::<Option<_>>()?;
        // 貼った組: 片 i・片 j・今の向きのままで打ち消し合うか
        let mut pairs: Vec<(usize, usize, bool)> = Vec::new();
        let mut times = vec![0; faces.len()];
        for i in 0..faces.len() {
            for j in 0..i {
                let Some(reversed) = faces[j].2.same(&faces[i].2) else { continue };
                times[i] += 1;
                times[j] += 1;
                pairs.push((faces[j].0, faces[i].0, (faces[i].1 == faces[j].1) == reversed));
            }
        }
        if !pairs.iter().any(|p| p.0 != p.1) {
            return None;
        }
        if times.iter().any(|t| *t > 1) {
            return Some("3 枚以上の片が 1 つの辺に集まるので、面（多様体）として貼れていません".into());
        }
        // 片ごとに、向きを逆にするかを決めていく
        let mut turn: Vec<Option<bool>> = vec![None; self.cells.len()];
        for start in 0..turn.len() {
            if turn[start].is_some() {
                continue;
            }
            turn[start] = Some(false);
            let mut moved = true;
            while moved {
                moved = false;
                for (i, j, fits) in &pairs {
                    for (a, b) in [(*i, *j), (*j, *i)] {
                        if let (Some(t), None) = (turn[a], turn[b]) {
                            turn[b] = Some(t == *fits);
                            moved = true;
                        }
                    }
                }
            }
        }
        // fits なら同じ、そうでなければ逆
        let clash = pairs.iter().any(|(i, j, fits)| (turn[*i] == turn[*j]) != *fits);
        if clash {
            return Some("貼った辺をたどると、片の向きをどう選んでも打ち消し合わない辺が残るので、貼って作った面には向きが付きません（メビウスの帯など）".into());
        }
        let name = |k: usize| Some(self.cells[k].label.clone()).filter(|l| !l.is_empty()).unwrap_or_else(|| format!("{} 番目の片", k + 1));
        let flips: Vec<String> = (0..turn.len()).filter(|k| turn[*k] == Some(true)).map(name).collect();
        Some(if flips.is_empty() {
            format!("貼った辺 {} 本は、どれも逆向きに重なって打ち消し合います。貼って作った面に、向きが付いています", pairs.len())
        } else {
            format!("今の向きのままでは、貼った辺に打ち消し合わないものがあります。{} の向きを逆（重みを −1 倍）にすれば全部打ち消し合うので、向きは付きます", flips.join("、"))
        })
    }

    /// 鎖の和
    pub(super) fn plus(mut self, other: Chain) -> Result<Chain, String> {
        if self.dims != other.dims {
            return Err(format!("次元の違う範囲は、鎖として足せません（{} 次元と {} 次元）", self.dims, other.dims));
        }
        if self.n != other.n {
            return Err(format!("点の成分の数の違う範囲は、鎖として足せません（{} 個と {} 個）", self.n, other.n));
        }
        if self.coords.is_some() && other.coords.is_some() && self.coords != other.coords {
            return Err("点の文字の違う範囲は、鎖として足せません（どちらも同じ文字の組で書いてください）".into());
        }
        // 縁をじかに持つ範囲との和は、縁どうしの和も持つ
        self.edge = match (&self.edge, &other.edge) {
            (None, None) => None,
            _ => {
                let rim = |c: &Chain| c.edge.clone().map_or_else(|| c.faces(), Ok);
                let mut out = Chain { dims: self.dims.saturating_sub(1), n: self.n, ..Default::default() };
                gathered(rim(&self)?.into_iter().chain(rim(&other)?).collect(), &mut out);
                Some(out.cells)
            }
        };
        self.closed &= other.closed;
        self.fine |= other.fine;
        let cells = std::mem::take(&mut self.cells).into_iter().chain(other.cells).collect::<Vec<_>>();
        if cells.len() > MOST {
            return Err(LARGE.into());
        }
        self.coords = self.coords.or(other.coords);
        for s in other.sense {
            if !self.sense.contains(&s) {
                self.sense.push(s);
            }
        }
        self.open |= other.open;
        self.cut |= other.cut;
        self.cancelled += other.cancelled;
        self.collapsed.extend(other.collapsed);
        self.twisted.extend(other.twisted);
        gathered(cells, &mut self);
        Ok(self)
    }
}

// ---------------------------------------------------------------------------
// 鎖の式を読む
// ---------------------------------------------------------------------------

impl Book<'_> {
    /// 範囲の文が、集合としては読めない書き方か: 鎖の和・差・$-C$・$2C$・$\partial\partial M$・写像の像の境界・4 次元以上や区間の境界
    pub(super) fn needs_chain(&self, set: &str, depth: usize) -> bool {
        let set = bare(set);
        let Some(t) = Text::read(set).filter(|_| depth < DEEP && !commanded(set)) else { return false };
        let n = t.toks.len();
        if n == 0 || t.tok(0) == Some(&Tok::Sym('⦃')) && t.close(0) == Some(n - 1) {
            return false;
        }
        if t.signs(0, n).iter().any(|k| !matches!(t.toks.get(k + 1).map(|t| &t.tok), Some(Tok::RBracket) | None)) {
            return true;
        }
        if t.tok(0) == Some(&Tok::Sym('∂')) {
            let inner = t.slice(1, n);
            return self.needs_chain(&inner, depth + 1) || bare(&inner).starts_with('∂') || self.edge_needs_chain(&inner);
        }
        if let Some(v) = t.var(0).filter(|_| n == 1) {
            return !self.params.contains_key(v) && self.sides(v).is_some_and(|(args, right)| args.is_empty() && self.needs_chain(right, depth + 1) && !self.sum_of_sets(right));
        }
        self.image(&t).is_some_and(|(_, inner)| !matches!(self.chain(&inner, None, depth + 1), Ok(None))) || self.multiplied(&t, depth).is_some()
    }

    /// 名前の行の右辺が、中身の詰まった集合だけの和・倍（$K=D+E$・$K=2D$）か。集合の計算（点どうしの和・拡大）として決めた行なので、鎖にしない
    fn sum_of_sets(&self, right: &str) -> bool {
        let Some(t) = Text::read(bare(right)) else { return false };
        let names: Vec<&str> = (0..t.toks.len()).filter_map(|k| t.var(k)).filter(|v| !self.params.contains_key(*v)).collect();
        !t.toks.iter().any(|t| t.tok == Tok::Sym('∂')) && !names.is_empty() && names.iter().all(|v| self.sides(v).is_some_and(|(args, _)| args.is_empty()) && self.set_range(&crate::views::written(v), 0).is_some_and(|r| !r.path && r.dims == Some(r.n)))
    }

    /// 鎖を決める行 $K=\gamma_1-2\gamma_2$・$S=\varphi([0,1]^2)$ の名前と右辺。写像の行（成分が 2 つ以上）の名前があるものだけ
    /// （集合だけの和は集合の計算、数の関数の差 $h=f-2g$ は関数の定義）
    pub(crate) fn chain_definition<'l>(&self, line: &'l str) -> Option<(String, &'l str)> {
        let (left, right) = line.split_once('=')?;
        let (left, right) = (left.trim(), right.trim());
        let name = crate::views::unwritten(left);
        let simple = crate::views::written(&name) == left && name.chars().next().is_some_and(char::is_alphabetic) && name.chars().all(char::is_alphanumeric);
        if !simple || right.contains(['=', '<', '>', '∈', '∣', '@']) || self.params.contains_key(&name) {
            return None;
        }
        let t = Text::read(right)?;
        let mapped = |v: &str| v != name && self.sides(v).is_some_and(|s| !s.0.is_empty()) && self.map(v, 0).is_some_and(|m| m.comps.len() > 1);
        // 自分の名前の入った式は、鎖を決めない
        if (0..t.toks.len()).any(|k| t.var(k) == Some(name.as_str())) {
            return None;
        }
        let whole = match self.image(&t) {
            Some((v, inner)) => mapped(&v) && inner.trim_start().starts_with('['),
            None => (0..t.toks.len()).filter_map(|k| t.var(k)).any(mapped) && self.needs_chain(right, 0),
        };
        (whole && matches!(self.chain(right, None, 0), Ok(Some(_)))).then_some((name, right))
    }

    /// 鎖を決める行の説明
    pub(crate) fn chain_kind(&self, line: &str) -> Option<String> {
        let c = self.chain(self.chain_definition(line)?.1, None, 0).ok()??;
        let labels: Vec<&str> = c.cells.iter().take(6).map(|c| c.label.as_str()).filter(|s| !s.is_empty()).collect();
        let list = if labels.is_empty() { String::new() } else { format!("（{}）", labels.join("、")) };
        let glued = c.glued().map(|g| format!("。{g}")).unwrap_or_default();
        Some(format!("鎖: 向きのついた {} 次元の片 {} 個{list}。∫ の下・∂ の後ろで使えます{glued}", c.dims, c.cells.len()))
    }

    /// 境界が、今までの道（平面の領域・立体・曲面の縁）に無いもの
    fn edge_needs_chain(&self, inner: &str) -> bool {
        let Some(r) = self.set_range(inner, 0) else { return false };
        r.path || r.n > 3 || r.dims.is_some_and(|d| d <= 1 && !(d == 1 && r.n > 1 && r.comps.is_none()))
    }

    /// 写像の像 `φ(X)`: 写像の名前と、中の文
    fn image(&self, t: &Text) -> Option<(String, String)> {
        let n = t.toks.len();
        let v = t.var(0).filter(|v| n > 3 && !self.params.contains_key(*v))?;
        let (args, _) = self.sides(v)?;
        (matches!(t.tok(1), Some(Tok::LParen | Tok::LBracket)) && t.close(1) == Some(n - 1) && !args.is_empty()).then(|| (v.to_string(), t.slice(2, n - 1)))
    }

    /// 数と範囲の積 `2C`・`a∂D`・`\frac12(C_1+C_2)`: 数の文と、範囲の文
    fn multiplied(&self, t: &Text, depth: usize) -> Option<(String, String)> {
        let n = t.toks.len();
        (1..n).find_map(|k| {
            if matches!(t.tok(k)?, Tok::Star | Tok::Slash | Tok::Caret | Tok::RParen | Tok::Comma) || !t.outside(0, k, |j| matches!(t.toks[j].tok, Tok::Sym(_) | Tok::Comma)).is_empty() {
                return None;
            }
            let head = t.slice(0, k);
            let head = head.trim_end_matches(['*', ' ', '·']);
            // 開いた括弧の途中では切らない
            let inside: i32 = t.toks[..k].iter().map(|x| super::read::step(&x.tok)).sum();
            let tail = t.slice(k, n);
            let ranged = |s: &str| {
                let s = bare(s);
                let r = Text::read(s)?;
                let whole = r.toks.len();
                let name = r.var(0).filter(|_| whole == 1).is_some_and(|v| !self.params.contains_key(v) && self.sides(v).is_some_and(|(a, right)| !a.is_empty() || right.contains(['⦃', '[', '∂', 'ℝ']) || self.needs_chain(right, depth + 1)));
                let sums = r.signs(0, whole).first().is_some_and(|_| self.needs_chain(s, depth + 1)) && self.chain(s, None, depth + 1).ok().flatten().is_some();
                (name || sums || s.starts_with(['∂', '⦃', '[']) || self.image(&r).is_some() || self.joined_sets(s).is_some()).then_some(())
            };
            (inside == 0 && self.constant(head).is_some() && ranged(&tail).is_some()).then(|| (head.to_string(), tail))
        })
    }

    /// 鎖の和を、重みと、今までの道で読める範囲の並びに（そうでない範囲があれば None）
    pub(super) fn spread(&self, set: &str, depth: usize) -> Option<Vec<(String, String)>> {
        let set = bare(set);
        let t = Text::read(set).filter(|t| depth < DEEP && !t.toks.is_empty())?;
        let n = t.toks.len();
        let terms = t.terms(0, n);
        if terms.len() > 1 || terms.first().is_some_and(|t| t.0) {
            let mut out = Vec::new();
            for (minus, a, b) in terms {
                let own = self.spread(&t.slice(a, b), depth + 1)?;
                out.extend(own.into_iter().map(|(by, s)| (if minus { format!("-({by})") } else { by }, s)));
            }
            return Some(out);
        }
        if !self.needs_chain(set, depth) {
            return self.set_range(set, 0).map(|_| vec![("1".into(), set.to_string())]);
        }
        if let Some((args, right)) = t.var(0).filter(|_| n == 1).and_then(|v| self.sides(v)) {
            return if args.is_empty() { self.spread(right, depth + 1) } else { None };
        }
        let (by, tail) = self.multiplied(&t, depth)?;
        Some(self.spread(&tail, depth + 1)?.into_iter().map(|(c, s)| (format!("({by})*({c})"), s)).collect())
    }

    /// 動く文字の無い数の文の値（スライダーは今の値）
    pub(super) fn constant(&self, text: &str) -> Option<Term> {
        let t = Text::read(text).filter(|t| !t.toks.is_empty())?;
        if (0..t.toks.len()).filter_map(|k| t.var(k)).any(|v| !self.params.contains_key(v) && self.sides(v).is_none_or(|s| !s.0.is_empty())) {
            return None;
        }
        self.value(text, &[]).filter(|t| t.is_number())
    }

    /// 文の式（スライダーは今の値を入れる）。`free` のほかの文字が残れば None
    pub(super) fn value(&self, text: &str, free: &[String]) -> Option<Term> {
        let (t, _) = self.term(text).ok()?;
        let t = tidy(&vanish::at_sliders(&t, self.params)?);
        let mut vars = Vec::new();
        crate::exact::solve::collect_syms(&t, &mut vars);
        (!t.has_division_by_zero() && vars.iter().all(|v| free.contains(v))).then_some(t)
    }

    /// 範囲の文を鎖に。鎖に直せない範囲なら None。`names` は、区間の直積の座標の名前
    pub(super) fn chain(&self, set: &str, names: Option<&[String]>, depth: usize) -> Result<Option<Chain>, String> {
        if depth >= DEEP {
            return Err("範囲の定義が、自分自身を使っています".into());
        }
        let set = bare(set);
        let Some(t) = Text::read(set).filter(|t| !t.toks.is_empty()) else { return Ok(None) };
        let n = t.toks.len();
        // 集合の和・共通部分・差（重なりは 1 度だけ）
        if self.joined_sets(set).is_some() {
            return self.combined(set, names, depth + 1);
        }
        if t.tok(0) == Some(&Tok::Sym('⦃')) && t.close(0) == Some(n - 1) {
            let inner = t.slice(1, n - 1);
            let Some([point, conds]) = crate::views::split_outside(&inner, '∣').as_deref().map(|v| match v {
                [a, b] => [a.text.clone(), b.text.clone()],
                _ => [String::new(), String::new()],
            }) else {
                return Ok(None);
            };
            let own = self.set_chain(&point, &conds, depth + 1)?;
            return if own.is_some() { Ok(own) } else { self.swept(set, names) };
        }
        let terms = t.terms(0, n);
        if terms.len() > 1 || terms.first().is_some_and(|t| t.0) {
            let mut out: Option<Chain> = None;
            for (minus, a, b) in terms {
                let text = t.slice(a, b);
                let Some(c) = self.chain(&text, names, depth + 1)? else { return Ok(None) };
                let mut c = if minus { c.times(&Term::int(-1)) } else { c };
                // どの範囲の片か分かるように、範囲の名前を片の名前の頭に
                let head = titled(&text);
                if head.chars().count() <= 12 {
                    c.cells.iter_mut().for_each(|c| c.label = if c.label.is_empty() { head.clone() } else { format!("{head}: {}", c.label) });
                }
                out = Some(match out {
                    None => c,
                    Some(o) => o.plus(c)?,
                });
            }
            return Ok(out);
        }
        if t.tok(0) == Some(&Tok::Sym('∂')) {
            let inner = t.slice(1, n);
            let raw = Text::read(&inner);
            if raw.is_some_and(|r| r.outside(0, r.toks.len(), |k| r.toks[k].tok == Tok::Sym('×')).first().is_some()) {
                return Err("∂ を付ける直積は、括弧でくくってください（∂([0,1]×[0,1])）".into());
            }
            return Ok(match self.chain(&inner, names, depth + 1)? {
                Some(c) => Some(c.boundary()?),
                None => None,
            });
        }
        if let Some(v) = t.var(0).filter(|_| n == 1) {
            if self.params.contains_key(v) {
                return Ok(None);
            }
            let Some((args, right)) = self.sides(v) else { return Ok(None) };
            if args.is_empty() && self.needs_chain(right, depth) && self.sum_of_sets(right) {
                return Ok(None);
            }
            return if args.is_empty() { self.chain(right, names, depth + 1) } else { self.path_chain(v, depth + 1) };
        }
        if let Some((v, inner)) = self.image(&t) {
            let Some(m) = self.map(&v, depth) else { return Ok(None) };
            let Some(domain) = self.chain(&inner, Some(&m.args), depth + 1)? else { return Ok(None) };
            if domain.n != m.args.len() {
                return Err(format!("{} の引数は {} 個ですが、範囲の点の成分は {} 個です", crate::expand::screen_name(&v), m.args.len(), domain.n));
            }
            return self.mapped(&m, domain).map(Some);
        }
        if let Some(sides) = self.boxes(set, 1) {
            return Ok(self.box_chain(&sides, names, set));
        }
        if let Some((by, tail)) = self.multiplied(&t, depth) {
            let by = self.constant(&by).ok_or("鎖の重みを読めません")?;
            return Ok(self.chain(&tail, names, depth + 1)?.map(|c| c.times(&by)));
        }
        Ok(None)
    }

    /// $A\cup B$・$A\cap B$・$A\setminus B$。条件を並べて 1 つの範囲に直せれば（円環など）それ、平面なら切り分けた片
    fn combined(&self, set: &str, names: Option<&[String]>, depth: usize) -> Result<Option<Chain>, String> {
        let Some((sign, parts)) = self.joined_sets(set) else { return Ok(None) };
        let Some(range) = self.set_range(&parts[0], depth) else { return self.swept(set, names) };
        let own = names.filter(|v| v.len() == range.n).map(<[String]>::to_vec);
        let letters = if range.vars.len() == range.n { range.vars } else { own.unwrap_or_else(|| if range.n <= 4 { ["x", "y", "z", "w"][..range.n].iter().map(|s| s.to_string()).collect() } else { Vec::new() }) };
        if letters.len() == range.n && sign != '∪' {
            let lists: Option<Vec<Vec<String>>> = parts.iter().map(|p| self.spelled(&letters, p, depth)).collect();
            let flipped = |list: &Vec<String>| match &list[..] {
                [one] => opposite(one).map(|c| vec![c]),
                _ => None,
            };
            let conds = lists.and_then(|l| {
                let rest = l[1..].iter().map(|c| if sign == '∩' { Some(c.clone()) } else { flipped(c) }).collect::<Option<Vec<_>>>()?;
                Some([l[0].clone(), rest.concat()].concat())
            });
            if let Some(conds) = conds {
                if let Some(r) = self.solved(&letters, &conds)? {
                    let base = r.chain(&letters);
                    return Ok(Some(Chain { coords: Some(letters), ..base }));
                }
            }
        }
        self.swept(set, names)
    }

    /// 区間の直積
    fn box_chain(&self, sides: &[(String, String)], names: Option<&[String]>, set: &str) -> Option<Chain> {
        let n = sides.len();
        let names: Vec<String> = match names.filter(|v| v.len() == n) {
            Some(v) => v.to_vec(),
            None if n <= 4 => ["x", "y", "z", "w"][..n].iter().map(|s| s.to_string()).collect(),
            None => (1..=n).map(|k| format!("x{k}")).collect(),
        };
        // 端が 0 と ±∞ だけの範囲を、箱でなく球で切る（[`super::stokes`] が、箱で切った値を式で書けなかったとき）
        if self.round_cut.get() {
            let far = |s: &str| matches!(s.replace(' ', "").as_str(), "∞" | "+∞" | "-∞");
            let conds: Vec<String> = names.iter().zip(sides).flat_map(|(v, (a, b))| [(a, ">="), (b, "<=")].into_iter().filter(|(e, _)| !far(e)).map(|(e, sign)| format!("{}{sign}{e}", crate::views::written(v))).collect::<Vec<_>>()).collect();
            let r = self.solved(&names, &conds).ok()??;
            return Some(Chain { coords: None, ..r.chain(&names) });
        }
        let mut cut = false;
        let mut end = |s: &str| match s.replace(' ', "").as_str() {
            "∞" | "+∞" => {
                cut = true;
                Some(Term::Sym(CUT.into()))
            }
            "-∞" => {
                cut = true;
                Some(term::neg(Term::Sym(CUT.into())))
            }
            _ => self.constant(s),
        };
        let mut args = Vec::new();
        for (v, (a, b)) in names.iter().zip(sides) {
            args.push(Arg { name: v.clone(), lo: end(a)?, hi: end(b)? });
        }
        let comps = names.iter().map(|v| Term::Sym(v.clone())).collect();
        // 端の数を含まない丸括弧（∞ の側は、いつも含まない）
        let open = crate::views::split_outside(bare(set), '×').is_some_and(|v| v.iter().any(|f| {
            let f = f.text.split('^').next().unwrap_or_default().trim();
            f.starts_with('(') && !f.starts_with("(-∞") && f.contains(',') && !f.contains(['[', '⦃']) || f.ends_with(')') && f.starts_with('[') && !f.ends_with("∞)")
        }));
        let cell = Cell { args, comps, weight: Term::one(), label: String::new(), face_of: None, rough: false, bent: false, marks: Vec::new() };
        if cell.args.iter().any(|a| number(&term::sub(a.hi.clone(), a.lo.clone())).is_some_and(|w| w < 0.0)) {
            return None;
        }
        let sense = vec![format!("座標の順 ({}) が正", names.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join(", "))];
        Some(Chain { dims: n, n, cells: vec![cell], sense, open, cut, ..Default::default() })
    }

    /// 写像の行 $\gamma(t)=\dots$
    fn path_chain(&self, name: &str, depth: usize) -> Result<Option<Chain>, String> {
        let Some(mut m) = self.map(name, depth) else { return Ok(None) };
        let mut conds = std::mem::take(&mut m.conds);
        if conds.is_empty() {
            if m.args.len() != 1 {
                return Err(format!("写像 {} の、引数の範囲が決まっていません（{}([0,1]^{}) のように、もとの範囲を書いてください）", crate::expand::screen_name(name), crate::expand::screen_name(name), m.args.len()));
            }
            crate::expand::add_note(&format!("{} は 0 ≤ {} ≤ 2π の範囲と読みました", crate::expand::screen_name(name), crate::expand::screen_name(&m.args[0])));
            conds.push(format!("0<={}<=2*pi", crate::views::written(&m.args[0])));
        }
        let Some(r) = self.solved(&m.args, &conds)? else { return Ok(None) };
        self.mapped(&m, r.chain(&m.args)).map(Some)
    }

    /// 集合 `⦃点∣条件⦄`
    fn set_chain(&self, point: &str, conds: &str, depth: usize) -> Result<Option<Chain>, String> {
        let Some(args) = crate::views::split_args(conds) else { return Ok(None) };
        let mut list: Vec<String> = args.into_iter().flat_map(|c| super::integral::conjuncts(&c.text)).collect();
        let tight = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        let point_names = |s: &str| Text::read(s).map(|t| super::integral::names_of(&t)).unwrap_or_default();
        if let [c] = &list[..] {
            if let Some((left, set)) = super::integral::split_member(c).filter(|m| tight(&m.0) == tight(point)) {
                let names = point_names(&left);
                return Ok(self.chain(&set, Some(&names), depth + 1)?.map(|c| if names.len() == c.n && c.coords.is_none() && !set.contains('(') { Chain { coords: Some(names), ..c } } else { c }));
            }
        }
        // 一部の文字の所属 (x,y)∈D・t∈[0,1] は、その条件に開く
        let mut k = 0;
        while k < list.len() {
            let Some((left, set)) = super::integral::split_member(&list[k]) else {
                k += 1;
                continue;
            };
            let Some(more) = self.spelled(&point_names(&left), &set, depth + 1) else { return Ok(None) };
            list.splice(k..=k, more);
            if list.len() > 64 {
                return Ok(None);
            }
        }
        let Some(mut r) = self.described(point, list.clone(), depth) else { return Ok(None) };
        // 媒介変数の順（面の向き）は、今までの面積分と同じ、点の式に出てくる順
        if let Some(comps) = r.comps.as_ref().filter(|c| c.len() <= 3) {
            let order: Vec<String> = comps.iter().flat_map(|c| point_names(c)).collect();
            r.vars.sort_by_key(|v| order.iter().position(|w| w == v));
        }
        if r.vars.iter().any(|v| self.params.contains_key(v)) {
            return Ok(None);
        }
        let Some(region) = self.solved(&r.vars, &list)? else { return Ok(None) };
        let base = region.chain(&r.vars);
        match r.comps {
            None => Ok(Some(Chain { coords: Some(r.vars), ..base })),
            Some(comps) => self.mapped(&Map { args: r.vars, comps, conds: Vec::new() }, base).map(Some),
        }
    }

    /// 文字 `names` の組が集合 `set` に入る条件の文
    fn spelled(&self, names: &[String], set: &str, depth: usize) -> Option<Vec<String>> {
        let r = self.set_range(set, depth).filter(|r| r.n == names.len() && r.comps.is_none())?;
        if let Some(sides) = r.sides {
            return Some(names.iter().zip(sides).map(|(v, (a, b))| format!("{a}<={}<={b}", crate::views::written(v))).collect());
        }
        if set.contains('∂') || r.conds.is_empty() {
            return None;
        }
        let with = r.vars.iter().cloned().zip(names.iter().map(|v| crate::views::written(v))).collect();
        r.conds.iter().map(|c| self.substitute(c, &with).ok()).collect()
    }

    /// もとの範囲の鎖を、写像で写した鎖
    fn mapped(&self, m: &Map, domain: Chain) -> Result<Chain, String> {
        let mut allowed = m.args.clone();
        allowed.push(CUT.into());
        let comps: Vec<Term> = m.comps.iter().map(|c| self.value(c, &allowed).ok_or_else(|| format!("写像の成分 {c} を、式のまま計算できません"))).collect::<Result<_, _>>()?;
        let moved = |c: Cell| {
            let with: Vec<(String, Term)> = m.args.iter().cloned().zip(c.comps.iter().cloned()).collect();
            Cell { comps: comps.iter().map(|t| put(t, &with)).collect(), ..c }
        };
        let cells = domain.cells.iter().cloned().map(moved).collect();
        let edge = domain.edge.clone().map(|v| v.into_iter().map(moved).collect());
        let sense = vec![match &m.args[..] {
            [t] => format!("{} が増える向き", crate::expand::screen_name(t)),
            many => format!("媒介変数 ({}) の順が正", many.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join(", ")),
        }];
        Ok(Chain { n: comps.len(), coords: None, cells, edge, sense, ..domain })
    }

    /// 片の点の成分に当たる座標
    pub(super) fn target(&self, f: &super::algebra::Form, chain: &Chain) -> Result<Vec<Coord>, String> {
        let used = self.used(f);
        if let Some(own) = &chain.coords {
            let own: Vec<Coord> = own.iter().map(|v| Coord::named(v)).collect();
            if used.iter().all(|c| own.contains(c)) {
                return Ok(own);
            }
        }
        self.ambient(f, chain.n)
    }
}

/// 大小 1 つだけの条件の、反対の条件（$x^2+y^2<1$ → $x^2+y^2\ge1$）
fn opposite(cond: &str) -> Option<String> {
    let t = Text::read(cond)?;
    let n = t.toks.len();
    let [k] = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)))[..] else { return None };
    let sign = match &t.toks[k].tok {
        Tok::Rel(Rel::Le) => ">",
        Tok::Rel(Rel::Lt) => ">=",
        Tok::Rel(Rel::Ge) => "<",
        Tok::Rel(Rel::Gt) => "<=",
        _ => return None,
    };
    Some(format!("{}{sign}{}", t.slice(0, k), t.slice(k + 1, n)))
}

/// 集合の括弧の外に、命令（`@int`・`@det` など）のある文か（範囲の式ではない）
fn commanded(text: &str) -> bool {
    let mut inside = 0;
    text.chars().any(|c| {
        inside += i32::from(c == '⦃') - i32::from(c == '⦄');
        c == '@' && inside == 0
    })
}

/// 範囲を条件で書いた写像 `(@cases(cos t,0<=t<=pi),@cases(sin t,0<=t<=pi))` の成分と条件
pub(super) fn parted(comps: &[String]) -> Option<(Vec<String>, Vec<String>)> {
    let mut found: Option<Vec<String>> = None;
    let mut out = Vec::new();
    for c in comps {
        let inner = c.trim().strip_prefix("@cases(")?.strip_suffix(')')?;
        let mut parts = crate::views::split_args(inner)?.into_iter().map(|a| a.text);
        out.push(parts.next()?);
        let conds: Vec<String> = parts.collect();
        if conds.is_empty() || found.as_ref().is_some_and(|f| *f != conds) {
            return None;
        }
        found = Some(conds);
    }
    Some((out, found?.iter().flat_map(|c| super::integral::conjuncts(c)).collect()))
}

impl Region {
    /// 条件を解いた範囲を、鎖に（点の成分は `vars` の順）
    fn chain(self, vars: &[String]) -> Chain {
        let comps = vars.iter().map(|v| self.comps.get(v).cloned().unwrap_or_else(|| Term::Sym(v.clone()))).collect();
        let weight = if self.flip { Term::int(-1) } else { Term::one() };
        let cell = Cell { args: self.args, comps, weight, label: String::new(), face_of: None, rough: false, bent: false, marks: self.marks };
        Chain { dims: cell.args.len(), n: vars.len(), coords: None, cells: vec![cell], sense: vec![self.sense], open: self.open, cut: self.cut, collapsed: self.collapsed, fine: self.fine, ..Default::default() }
    }
}

/// 片の写像の文（計算エンジンの読める形）
pub(super) fn map_of(cell: &Cell) -> Option<Map> {
    let comps = cell.comps.iter().map(engine_text).collect::<Option<Vec<_>>>()?;
    Some(Map { args: cell.args.iter().map(|a| a.name.clone()).collect(), comps, conds: Vec::new() })
}
