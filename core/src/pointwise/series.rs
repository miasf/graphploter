//! 座標を含む有限の Σ・Π で、項が多いもの（`docs/plan-bugfix.md` の BF17・決めたこと 2）。
//!
//! 項が 2,000 個を超える Σ・Π（⚙ の段 m が 2,000 を超えた ∞ の Σ・Π の部分和・部分積と、$\sum_{k=1}^{10^4}\frac{\sin kx}{k}$ のような明示の有限の和）は、
//! 式に展開すると木が大きくなりすぎるので、項の命令列（[座標…, 添字]）を別に持ち、点ごとに $k = a, \dots, b$ を回して
//! [`crate::accurate::Sum`]・[`crate::accurate::Product`] で足す・掛ける。展開した式の中では点ごとの極限の節（[`super::OP`]）の中身を
//! [`OP`] の節にし、`eval.rs` が点ごとの極限の命令（`Op::Limit`）の器に入れる（説明・GPU・区間演算の扱いは点ごとの極限と同じ）。
//!
//! 点の数 × 項の数が重い行は、止まらない守り（計画の 2.3）で区切る: 頼みの持ち時間を過ぎたら、その頼みの残りの点は
//! そこまで足した所（$k \le K$）でそろえ、説明に「途中の値（k ≤ K まで）」、知らせ（`timing::note_unfinished`）に「k ≤ K まで」と書く。
//! 点ごとの途中の和（次の k と部分和）は式とパラメータの値の鍵で覚え、次の頼みは続きから足す（同じ点なら、続けた値は 1 回で足したものとビットまで同じ）。

use crate::adaptive::HashMap;
use crate::eval::Program;
use num_complex::Complex64 as C;
use std::cell::RefCell;

/// 展開した式の中の、項の多い Σ・Π の節の名前（点ごとの極限の節の中身。[`node`]）。`#` で始まるので、入力からは書けない
pub const OP: &str = "#sumfin";

/// 1 回の命令列の実行でまとめて計算する（点, 添字）の組の数
const BATCH: usize = 1 << 14;

/// 覚えておく式の数（古いものから忘れる）
const STORE_SLOTS: usize = 4;

/// 1 つの式で覚えておく点の数（超えたら忘れて覚え直す）
const STORE_POINTS: usize = 1 << 17;

/// 節 `#sumfin(和か (1/0), a, b, 項)`（[`OP`]）。項は添字 `var`（点ごとの極限の節の変数）と座標の式
pub(crate) fn node(sum: bool, a: i64, b: i64, term: crate::parser::Expr) -> crate::parser::Expr {
    use crate::parser::Expr;
    Expr::Op { op: OP.into(), args: vec![Expr::Num(if sum { 1.0 } else { 0.0 }), Expr::Num(a as f64), Expr::Num(b as f64), term] }
}

/// [`node`] の引数を読む: (和か, a, b, 項)
pub(crate) fn read_node(args: &[crate::parser::Expr]) -> Option<(bool, i64, i64, &crate::parser::Expr)> {
    use crate::parser::Expr;
    let [Expr::Num(sum), Expr::Num(a), Expr::Num(b), term] = args else { return None };
    Some((*sum != 0.0, *a as i64, *b as i64, term))
}

/// 1 つの点の途中の和・積（次に足す添字と、そこまでの値）
#[derive(Clone, Debug)]
struct Acc {
    next: i64,
    re: crate::accurate::Sum,
    im: crate::accurate::Sum,
    /// 積（項が全部実数の間）
    prod: crate::accurate::Product,
    /// 積（実数でない項が出た後。ふつうの複素数の積）
    cprod: Option<C>,
}

impl Acc {
    fn new(a: i64) -> Acc {
        Acc { next: a, re: Default::default(), im: Default::default(), prod: Default::default(), cprod: None }
    }

    fn add(&mut self, sum: bool, t: C) {
        if sum {
            self.re.add(t.re);
            // 虚部は 0 でない項だけ足す（実数の項ばかりの和を 2 倍重くしない。0 を足しても値は変わらない）
            if t.im != 0.0 {
                self.im.add(t.im);
            }
        } else if let Some(p) = &mut self.cprod {
            *p *= t;
        } else if t.im != 0.0 {
            self.cprod = Some(C::new(self.prod.value(), 0.0) * t);
        } else {
            self.prod.add(t.re);
        }
    }

    /// 値（実数にならない点は NaN。描かない）
    fn value(&self, sum: bool) -> f64 {
        if sum {
            if self.im.value() != 0.0 { f64::NAN } else { self.re.value() }
        } else {
            match self.cprod {
                Some(p) if p.im != 0.0 => f64::NAN,
                Some(p) => p.re,
                None => self.prod.value(),
            }
        }
    }
}

/// 1 つの式の覚えた状態（頼みをまたぐ）
struct Stored {
    key: String,
    /// 最後に使った頼みの番号
    slice: u64,
    /// その頼みの仕事の締め切り
    job: crate::timing::Job,
    /// その頼みで、時間を過ぎて下げた終わりの添字（None なら b まで）
    target: Option<i64>,
    /// その頼みで、どこかの点が足し終えた添字の最大
    top: i64,
    /// 点ごとの途中の和（座標のビット → 途中の和）
    points: HashMap<[u64; super::MEMO_ARGS], Acc>,
}

thread_local! {
    /// 新しいものが後ろ
    static STORE: RefCell<Vec<Stored>> = const { RefCell::new(Vec::new()) };
}

/// 項の多い Σ・Π の命令（[`super::PointwiseLimit`] の中身）
pub(crate) struct PointSeries {
    sum: bool,
    a: i64,
    b: i64,
    /// 項（入力は [座標…, 添字]）
    term: Program,
    /// 添字の名前（説明の文に使う）
    var: String,
    /// 式とパラメータの値の鍵
    key: String,
}

impl PointSeries {
    pub(crate) fn new(sum: bool, a: i64, b: i64, term: Program, var: &str, key: String) -> PointSeries {
        PointSeries { sum, a, b, term, var: var.to_string(), key }
    }

    /// 点 `which`（`coords[k][i]` は点 i の k 番目の座標）の値
    pub(crate) fn points(&self, coords: &[&[f64]], which: &[usize]) -> Vec<super::Point> {
        let ats: Vec<Vec<f64>> = which.iter().map(|&i| coords.iter().map(|c| c[i]).collect()).collect();
        let slice = crate::timing::current_slice();
        let keyed = coords.len() <= super::MEMO_ARGS;
        let bits = |at: &[f64]| {
            let mut k = [0u64; super::MEMO_ARGS];
            for (slot, v) in k.iter_mut().zip(at) {
                *slot = v.to_bits();
            }
            k
        };
        // 覚えた状態を取り出す（計算の中で入れ子の Σ が同じ表を使うので、借りたままにしない）
        let mut stored = slice.and_then(|id| {
            STORE.with(|s| {
                let mut s = s.borrow_mut();
                let at = s.iter().position(|x| x.key == self.key);
                let mut st = match at {
                    Some(at) => s.remove(at),
                    None => Stored { key: self.key.clone(), slice: 0, job: crate::timing::job(), target: None, top: i64::MIN, points: HashMap::default() },
                };
                if st.slice != id {
                    // 新しい頼み: 締め切りを取り直し、終わりの添字を b に戻す
                    st.slice = id;
                    st.job = crate::timing::job();
                    st.target = None;
                    st.top = i64::MIN;
                }
                Some(st)
            })
        });
        let mut accs: Vec<Acc> = ats
            .iter()
            .map(|at| {
                let known = stored.as_ref().filter(|_| keyed).and_then(|st| st.points.get(&bits(at)));
                known.cloned().unwrap_or_else(|| Acc::new(self.a))
            })
            .collect();
        let mut goal = stored.as_ref().and_then(|st| st.target).unwrap_or(self.b);
        let dims = coords.len();
        let mut inputs: Vec<Vec<f64>> = vec![Vec::new(); dims + 1];
        let mut out: Vec<C> = Vec::new();
        loop {
            // まだ goal まで足していない点のうち、いちばん遅れている点の組を、次に進んでいる点の手前までまとめて足す
            let Some(lo) = accs.iter().filter(|x| x.next <= goal).map(|x| x.next).min() else { break };
            let ahead = accs.iter().filter(|x| x.next > lo).map(|x| x.next).min().unwrap_or(i64::MAX);
            let group: Vec<usize> = (0..accs.len()).filter(|&j| accs[j].next == lo).collect();
            let width = (BATCH / group.len()).max(1) as i64;
            let hi = lo.saturating_add(width - 1).min(goal).min(ahead.saturating_sub(1));
            let count = (hi - lo + 1) as usize;
            for col in &mut inputs {
                col.clear();
            }
            for &j in &group {
                for (col, v) in inputs.iter_mut().zip(&ats[j]) {
                    col.extend(std::iter::repeat_n(*v, count));
                }
                inputs[dims].extend((lo..=hi).map(|k| k as f64));
            }
            out.clear();
            out.resize(group.len() * count, C::default());
            let refs: Vec<&[f64]> = inputs.iter().map(Vec::as_slice).collect();
            self.term.eval_batch(&refs, &mut out);
            for (g, &j) in group.iter().enumerate() {
                let acc = &mut accs[j];
                for t in &out[g * count..(g + 1) * count] {
                    acc.add(self.sum, *t);
                }
                acc.next = hi.saturating_add(1);
            }
            // 時間を過ぎたら、この頼みの終わりの添字を、どこかの点が足し終えた所まで下げる（遅れている点はそこまで足す）
            if let Some(st) = stored.as_mut() {
                if st.target.is_none() && goal > hi && st.job.out_of_time() {
                    let reached = accs.iter().map(|x| x.next - 1).max().unwrap_or(hi);
                    let t = reached.max(st.top).min(self.b);
                    if t < self.b {
                        st.target = Some(t);
                        goal = t;
                    }
                }
            }
        }
        let values: Vec<super::Point> = accs.iter().map(|x| super::Point::Value(x.value(self.sum))).collect();
        let behind = accs.iter().map(|x| x.next - 1).min().unwrap_or(self.b);
        if behind < self.b {
            let upto = crate::timing::count_text(goal.min(self.b) as f64);
            crate::timing::note_unfinished(&format!("{} ≤ {upto} まで", self.var));
            crate::expand::add_note(&format!("途中の値（{} ≤ {upto} まで）", self.var));
        }
        if let Some(mut st) = stored {
            st.top = st.top.max(accs.iter().map(|x| x.next - 1).max().unwrap_or(i64::MIN));
            if keyed {
                if st.points.len() + accs.len() > STORE_POINTS {
                    st.points.clear();
                }
                for (at, acc) in ats.iter().zip(accs) {
                    st.points.insert(bits(at), acc);
                }
            }
            STORE.with(|s| {
                let mut s = s.borrow_mut();
                if s.len() >= STORE_SLOTS {
                    s.remove(0);
                }
                s.push(st);
            });
        }
        values
    }
}

impl std::fmt::Debug for PointSeries {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PointSeries").field("sum", &self.sum).field("a", &self.a).field("b", &self.b).finish_non_exhaustive()
    }
}

/// 覚えた途中の和を全部忘れる（テスト用）
#[doc(hidden)]
pub fn forget_all() {
    STORE.with(|s| s.borrow_mut().clear());
}
