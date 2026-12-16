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
//!
//! 集合の上の Σ・Π（`@sumset(n; 条件) 項`。`expand.rs` の `set_sum`）で、条件を満たす添字の組が 2,000 個を超え、項に座標が入るものも同じ命令にする
//! （[`SET_OP`] の節）。添字の組の並びは式に入れず、指紋の鍵で表（[`index_set`]）に置く（素数の上の和は 100 万個を超えることがある）。
//! 添字の名前は、節の中では内部の名前 `#set{深さ}_{番号}` にする（入れ子の Σ が外の添字を使っても重ならない。節が束縛する。`parser.rs` の `collect_vars`）。

use crate::adaptive::HashMap;
use crate::eval::Program;
use crate::parser::Expr;
use num_complex::Complex64 as C;
use std::cell::RefCell;
use std::sync::{Arc, Mutex};

/// 展開した式の中の、項の多い Σ・Π の節の名前（点ごとの極限の節の中身。[`node`]）。`#` で始まるので、入力からは書けない
pub const OP: &str = "#sumfin";

/// 1 回の命令列の実行でまとめて計算する（点, 添字）の組の数
const BATCH: usize = 1 << 14;

/// 覚えておく式の数（古いものから忘れる）
const STORE_SLOTS: usize = 4;

/// 1 つの式で覚えておく点の数（超えたら忘れて覚え直す）
const STORE_POINTS: usize = 1 << 17;

/// 節 `#sumfin(和か (1/0), a, b, 項)`（[`OP`]）。項は添字 `var`（点ごとの極限の節の変数）と座標の式
pub(crate) fn node(sum: bool, a: i64, b: i64, term: Expr) -> Expr {
    Expr::Op { op: OP.into(), args: vec![Expr::Num(if sum { 1.0 } else { 0.0 }), Expr::Num(a as f64), Expr::Num(b as f64), term] }
}

/// [`node`] の引数を読む: (和か, a, b, 項)
pub(crate) fn read_node(args: &[Expr]) -> Option<(bool, i64, i64, &Expr)> {
    let [Expr::Num(sum), Expr::Num(a), Expr::Num(b), term] = args else { return None };
    Some((*sum != 0.0, *a as i64, *b as i64, term))
}

/// 展開した式の中の、集合の上の Σ・Π で添字の組の多いものの節の名前（点ごとの極限の節の中身。[`set_node`]）
pub const SET_OP: &str = "#sumset";

/// 覚えておく添字の組の並びの数（古いものから忘れる）
const INDEX_SLOTS: usize = 32;

/// 添字の組の並び（鍵 → 組を順につないだ値）。式の命令列はほかのスレッドでも作るので、スレッドごとでなく 1 つ
static INDEX_SETS: Mutex<Vec<(String, Arc<Vec<f64>>)>> = Mutex::new(Vec::new());

/// 鍵 `key` の添字の組の並び（[`set_node`] で置いたもの）
pub(crate) fn index_set(key: &str) -> Option<Arc<Vec<f64>>> {
    let sets = INDEX_SETS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    sets.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
}

/// 節 `#sumset(和か (1/0), 並びの鍵, 項, 添字の内部の名前…)`（[`SET_OP`]）。点ごとの極限の節に入れるときの変数は 1 つ目の添字の名前にする
/// （項の中には残らないので何も隠さない。途中の値の説明の文に使う）。
/// `names` は添字の名前、`values` は条件を満たす添字の組（順に足す・掛ける）、`term` は項（添字と座標の式）
pub(crate) fn set_node(sum: bool, names: &[String], values: &[Vec<f64>], term: &Expr) -> Expr {
    // 項の中に入れ子の節があれば、その深さの次の番号の名前にする（同じ式なら毎回同じ名前。続きの頼みの鍵が変わらない）
    let shown = format!("{term:?}");
    let depth = (0..).find(|d| !shown.contains(&format!("#set{d}_"))).unwrap_or(0);
    let locals: Vec<String> = (0..names.len()).map(|d| format!("#set{depth}_{d}")).collect();
    let term = term.substitute(&|v: &str| names.iter().position(|n| n == v).map(|d| Expr::Var(locals[d].clone())));
    let flat: Vec<f64> = values.iter().flatten().copied().collect();
    let key = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        flat.iter().for_each(|v| v.to_bits().hash(&mut h));
        format!("{:016x}-{}-{}", h.finish(), names.len(), flat.len())
    };
    {
        let mut sets = INDEX_SETS.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(at) = sets.iter().position(|(k, _)| *k == key) {
            let found = sets.remove(at);
            sets.push(found);
        } else {
            if sets.len() >= INDEX_SLOTS {
                sets.remove(0);
            }
            sets.push((key.clone(), Arc::new(flat)));
        }
    }
    let mut args = vec![Expr::Num(if sum { 1.0 } else { 0.0 }), Expr::Text(key), term];
    args.extend(locals.iter().map(|l| Expr::Text(l.clone())));
    Expr::Op { op: SET_OP.into(), args }
}

/// [`set_node`] の引数を読む: (和か, 並びの鍵, 項, 添字の内部の名前)
pub(crate) fn read_set_node(args: &[Expr]) -> Option<(bool, &str, &Expr, Vec<&str>)> {
    let [Expr::Num(sum), Expr::Text(key), term, locals @ ..] = args else { return None };
    let locals: Vec<&str> = locals.iter().map(|l| if let Expr::Text(l) = l { Some(l.as_str()) } else { None }).collect::<Option<_>>()?;
    (!locals.is_empty()).then_some((*sum != 0.0, key.as_str(), term, locals))
}

/// [`SET_OP`] の節が束縛する名前（添字の内部の名前。`parser.rs` の `collect_vars`・`uses_var` が外へ出さない）
pub fn set_locals(args: &[Expr]) -> Vec<&str> {
    args.iter().skip(3).filter_map(|a| if let Expr::Text(l) = a { Some(l.as_str()) } else { None }).collect()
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
    /// 項（入力は [座標…, 添字…]）
    term: Program,
    /// 添字の名前（説明の文に使う）
    var: String,
    /// 集合の上の Σ・Π（[`SET_OP`]）なら、添字の数と組の並び（このとき a = 0, b = 組の数 − 1 は並びの位置）。None なら添字は a..b の整数
    set: Option<(usize, Arc<Vec<f64>>)>,
    /// 式とパラメータの値の鍵
    key: String,
}

impl PointSeries {
    pub(crate) fn new(sum: bool, a: i64, b: i64, term: Program, var: &str, key: String) -> PointSeries {
        PointSeries { sum, a, b, term, var: var.to_string(), key, set: None }
    }

    /// 集合の上の Σ・Π（[`SET_OP`]）: `values` は `dims` 個ずつの添字の組を順につないだもの。`var` は 1 つ目の添字の名前（説明の文に使う）
    pub(crate) fn over_set(sum: bool, dims: usize, values: Arc<Vec<f64>>, term: Program, var: &str, key: String) -> PointSeries {
        let n = (values.len() / dims.max(1)) as i64;
        PointSeries { sum, a: 0, b: n - 1, term, var: var.to_string(), key, set: Some((dims, values)) }
    }

    /// 途中で返すときの「どこまで」の文（添字の値。集合の上で添字が 2 つ以上なら項の数）
    fn upto(&self, last: i64) -> String {
        match &self.set {
            None => format!("{} ≤ {}", self.var, crate::timing::count_text(last as f64)),
            Some((1, values)) => format!("{} ≤ {}", self.var, crate::timing::count_text(values[last.max(0) as usize])),
            Some(_) => format!("項 {} 個のうち {} 個", crate::timing::count_text((self.b + 1) as f64), crate::timing::count_text((last + 1) as f64)),
        }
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
        let index_dims = self.set.as_ref().map_or(1, |(d, _)| *d);
        let mut inputs: Vec<Vec<f64>> = vec![Vec::new(); dims + index_dims];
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
                match &self.set {
                    None => inputs[dims].extend((lo..=hi).map(|k| k as f64)),
                    Some((d, values)) => {
                        for (j, col) in inputs[dims..].iter_mut().enumerate() {
                            col.extend((lo..=hi).map(|p| values[p as usize * d + j]));
                        }
                    }
                }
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
            let upto = self.upto(goal.min(self.b));
            crate::timing::note_unfinished(&format!("{upto} まで"));
            crate::expand::add_note(&format!("途中の値（{upto} まで）"));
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
