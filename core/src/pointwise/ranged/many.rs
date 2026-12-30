//! 表を引けない範囲の和（項にも座標が入る $\sum_{j=1}^{i}\cos jx$）を、たくさんの点でまとめて求める（`docs/perf/load.md`）。
//!
//! 前は点ごとに命令の列を呼び、足す項の数の合計に上限（1400 万）を付けて、超えた点は描いていなかった。ここでは
//!
//! - いくつもの点の項を、1 回の命令の列の実行にまとめる
//! - 端のほかが同じ点（同じ $x$ の $i=1,2,\dots$）は、1 度の足し算の途中の値を順に取る（足す順は点ごとに足すときと同じなので、値も同じ）
//! - 上限を付けずに、頼みの持ち時間で区切る。求めた点は次の頼みまで覚え、残りの点から続ける。途中の頼みの図は使わない（[`timing::pause`]）:
//!   値の無い点が混ざった曲線を描かせると、標本を取る側が「定義域の縁」を探して、いつまでも細かく調べる

use super::*;
use crate::timing::{self, Job};
use std::cell::RefCell;
use crate::adaptive::{HashMap, HashSet};

/// ここから重い（求めた点を、次の頼みのために覚える）と見る項の数
const HEAVY: u64 = 1 << 20;
/// 覚えておく点の数（1 つ 50 バイトほど）。入りきらない頼みは、次から区切らずに最後まで計算する（忘れながら区切ると、
/// いつまでも終わらない）
const KEEP: usize = 1 << 21;
/// 1 回の頼みで進める時間（区切りの何倍か）。途中の図は出せず、頼み直すたびに覚えた点を並べ直すので、図の出る仕事より長く
const SLICES: f64 = 4.0;
type Key = [u64; super::super::MEMO_ARGS];

/// 頼みをまたいで覚えた点
#[derive(Default)]
struct Kept {
    /// 今の頼みの番号と、締め切り（新しい点を初めて足すときに決める: 覚えた点を並べ直すだけで持ち時間を使い切る頼みでも、
    /// それと同じだけの時間は先へ進む。[`timing::job`]）
    slice: Option<(u64, Option<Job>)>,
    late: bool,
    /// 今の頼みで足した項の数（全部の式の合計）
    spent: u64,
    /// 式の鍵ごとの、点の値
    points: HashMap<String, HashMap<Key, Point>>,
    count: usize,
    /// 今の頼みで求めた、まだ `points` に入れていない点（軽い式では、入れずに捨てる）
    fresh: Vec<(String, Vec<(Key, Point)>)>,
    /// 覚えきれなかった頼み（[`timing::request`]）
    bulky: HashSet<Option<String>>,
    /// 今の頼みが `bulky` にあるか
    whole: bool,
}

thread_local! {
    static KEPT: RefCell<Kept> = RefCell::new(Kept::default());
}

/// 覚えた点を全部忘れる（テスト用）
#[doc(hidden)]
pub fn forget_all() {
    KEPT.with(|k| *k.borrow_mut() = Kept::default());
}

/// 同じ足し算の途中の値を取る点の組
struct Chain {
    /// 項の命令に入れる座標（組の初めの点）
    at: usize,
    lo: i64,
    /// （上の端, 点の番号）。小さい順
    ends: Vec<(i64, usize)>,
}

/// 進めている 1 組
struct Run {
    chain: usize,
    next: i64,
    /// 次に値を取る端
    end: usize,
    total: Total,
}

impl RangedSum {
    /// 点ごとの和・積・最大最小。約数・素数の上の和は 1 点ずつ
    pub(super) fn many(&self, ats: &[Vec<f64>]) -> Vec<Point> {
        if self.target.is_some() || self.prime {
            return ats.iter().map(|at| self.direct(at)).collect();
        }
        let coords = ats.first().map_or(0, Vec::len);
        // 中の和が途中で止まると、外の和が決まらない値を足してしまうので、いちばん外でだけ区切る
        let slice = timing::current_slice().filter(|_| coords <= super::super::MEMO_ARGS && super::super::DEPTH.with(std::cell::Cell::get) <= 1);
        let bits = |at: &[f64]| {
            let mut k: Key = [0; super::super::MEMO_ARGS];
            k.iter_mut().zip(at).for_each(|(k, v)| *k = v.to_bits());
            k
        };
        let mut out = vec![Point::Unknown; ats.len()];
        let mut open: Vec<usize> = (0..ats.len()).collect();
        if let Some(id) = slice {
            KEPT.with(|k| {
                let mut k = k.borrow_mut();
                if k.slice.as_ref().is_none_or(|s| s.0 != id) {
                    k.slice = Some((id, None));
                    k.late = false;
                    k.spent = 0;
                    k.fresh.clear();
                    k.whole = k.bulky.contains(&timing::request());
                }
                if let Some(known) = k.points.get(&self.key) {
                    open.retain(|&i| match known.get(&bits(&ats[i])) {
                        Some(p) => {
                            out[i] = *p;
                            false
                        }
                        None => true,
                    });
                }
            });
        }
        // `more` は、この呼び出しで足した項の数。1 回の頼みで、少なくとも 1 度は進める
        let late = |more: u64| {
            slice.is_some()
                && KEPT.with(|k| {
                    let mut k = k.borrow_mut();
                    let (whole, begun) = (k.whole, k.spent + more > 0);
                    let over = k.slice.as_mut().is_some_and(|s| s.1.get_or_insert_with(|| timing::job_of(SLICES)).out_of_time());
                    k.late = k.late || begun && !whole && over;
                    k.late
                })
        };
        let columns: Vec<Vec<f64>> = (0..coords).map(|c| open.iter().map(|&i| ats[i][c]).collect()).collect();
        let columns: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        let whole = |p: &Program| -> Vec<Option<i64>> {
            let mut v = vec![C::default(); open.len()];
            p.eval_batch(&columns, &mut v);
            v.iter().map(|v| Some(v.re).filter(|_| v.im == 0.0 && !v.re.is_nan()).and_then(rounded)).collect()
        };
        let mut fits = vec![true; open.len()];
        for p in &self.whole {
            whole(p).iter().zip(&mut fits).for_each(|(v, f)| *f &= v.is_some());
        }
        let ends = |p: &Option<Program>, none: i64| p.as_ref().map_or_else(|| vec![Some(none); open.len()], &whole);
        let (los, his) = (ends(&self.lo, i64::MIN), ends(&self.hi, i64::MAX));
        // 項と条件が使う座標と下の端が同じ点を、1 組に
        let used: Vec<usize> = (0..coords).filter(|&c| std::iter::once(&self.term).chain(self.rest.iter().flat_map(|(_, l, r)| [l, r])).any(|p| p.uses_var_index(c))).collect();
        let mut chains: Vec<Chain> = Vec::new();
        let mut known: HashMap<(Key, i64), usize> = Default::default();
        for (j, &i) in open.iter().enumerate() {
            let (true, Some(lo), Some(hi)) = (fits[j], los[j], his[j]) else {
                out[i] = Point::NotReal;
                continue;
            };
            if hi.saturating_sub(lo) > DENSE {
                crate::expand::add_note(&format!("項が {} 個を超える所は描いていません", crate::primes::grouped(DENSE as u64)));
                continue;
            }
            if hi < lo {
                out[i] = finite(Total::new(self.kind).value());
                continue;
            }
            if coords > super::super::MEMO_ARGS {
                chains.push(Chain { at: i, lo, ends: vec![(hi, i)] });
                continue;
            }
            let mut key: Key = [0; super::super::MEMO_ARGS];
            used.iter().for_each(|&c| key[c] = ats[i][c].to_bits());
            let at = *known.entry((key, lo)).or_insert_with(|| {
                chains.push(Chain { at: i, lo, ends: Vec::new() });
                chains.len() - 1
            });
            chains[at].ends.push((hi, i));
        }
        chains.iter_mut().for_each(|c| c.ends.sort_unstable());
        let mut at = 0;
        let mut spent = 0u64;
        let mut current: Option<Run> = None;
        while at < chains.len() {
            if late(spent) {
                break;
            }
            // 次の 1 回で足す（組, 番号の範囲）
            let mut runs: Vec<(Run, i64)> = Vec::new();
            let mut room = BATCH;
            while room > 0 && at < chains.len() {
                let c = &chains[at];
                let run = current.take().unwrap_or_else(|| Run { chain: at, next: c.lo, end: 0, total: Total::new(self.kind) });
                let last = c.ends[c.ends.len() - 1].0;
                let to = last.min(run.next + room - 1);
                room -= to - run.next + 1;
                runs.push((run, to));
                if to < last {
                    // 続きは次の回
                    break;
                }
                at += 1;
            }
            spent += (BATCH - room) as u64;
            let ats: Vec<(&[f64], i64, i64)> = runs.iter().map(|(r, to)| (ats[chains[r.chain].at].as_slice(), r.next, *to)).collect();
            let terms = self.batch(&ats);
            let mut from = 0;
            for (mut run, to) in runs {
                let c = &chains[run.chain];
                let mut broken = false;
                for (k, t) in (run.next..=to).zip(&terms[from..]) {
                    match t {
                        Term::Skip => {}
                        Term::Value(v) => run.total.add(*v),
                        Term::NotReal => broken = true,
                    }
                    if broken {
                        c.ends[run.end..].iter().for_each(|e| out[e.1] = Point::NotReal);
                        run.end = c.ends.len();
                        break;
                    }
                    while c.ends.get(run.end).is_some_and(|e| e.0 == k) {
                        out[c.ends[run.end].1] = finite(run.total.value());
                        run.end += 1;
                    }
                }
                from += (to - run.next + 1) as usize;
                if run.end < c.ends.len() {
                    run.next = to + 1;
                    current = Some(run);
                } else if at == run.chain {
                    // 途中で値が無いと分かった組は、続きを足さない
                    at += 1;
                }
            }
        }
        if at < chains.len() {
            timing::pause("曲線の点の途中まで");
            chains[at..].iter().flat_map(|c| &c.ends).for_each(|e| out[e.1] = Point::Value(super::super::PAUSED_VALUE));
        }
        if slice.is_some() {
            let left: HashSet<usize> = chains[at.min(chains.len())..].iter().flat_map(|c| c.ends.iter().map(|e| e.1)).collect();
            KEPT.with(|k| {
                let k = &mut *k.borrow_mut();
                k.spent += spent;
                if k.whole {
                    return;
                }
                if spent > 0 {
                    k.fresh.push((self.key.clone(), open.iter().filter(|i| !left.contains(i)).map(|&i| (bits(&ats[i]), out[i])).collect()));
                }
                // 初めの方の点も一緒に入れる（この呼び出しでは 1 つも足さずに区切ったときも。
                // 初めの方を毎回計算し直すと、持ち時間をそこで使い切って先へ進まない）
                if k.late || k.spent > HEAVY {
                    let count: usize = k.fresh.iter().map(|f| f.1.len()).sum();
                    if k.count + count > KEEP {
                        // 前の式・前のスライダーの値の分も、一緒に忘れる
                        k.points.clear();
                        k.fresh.clear();
                        k.count = 0;
                        k.whole = true;
                        if k.bulky.len() >= 256 {
                            k.bulky.clear();
                        }
                        k.bulky.insert(timing::request());
                        return;
                    }
                    k.count += count;
                    for (key, points) in k.fresh.drain(..) {
                        k.points.entry(key).or_default().extend(points);
                    }
                }
            });
        }
        out
    }

    /// 点と番号の範囲の並びの項を、1 回で
    fn batch(&self, runs: &[(&[f64], i64, i64)]) -> Vec<Term> {
        let coords = runs.first().map_or(0, |r| r.0.len());
        let n: usize = runs.iter().map(|r| (r.2 - r.1 + 1) as usize).sum();
        let mut columns: Vec<Vec<f64>> = vec![Vec::with_capacity(n); coords + 1];
        for (at, from, to) in runs {
            let count = (to - from + 1) as usize;
            columns.iter_mut().zip(*at).for_each(|(c, v)| c.extend(std::iter::repeat_n(*v, count)));
            columns[coords].extend((*from..=*to).map(|k| k as f64));
        }
        let mut terms = vec![Term::Skip; n];
        // 条件に合う番号だけの項を計算する
        let mut kept: Vec<usize> = Vec::new();
        for (code, l, r) in &self.rest {
            let (l, r) = (values(l, &columns), values(r, &columns));
            if kept.is_empty() {
                kept = (0..n).collect();
            }
            kept.retain(|&i| meets(*code, l[i], r[i]));
            if kept.is_empty() {
                return terms;
            }
        }
        let term = |v: C| if v.im != 0.0 || !v.re.is_finite() { Term::NotReal } else { Term::Value(v.re) };
        if self.rest.is_empty() {
            terms.iter_mut().zip(values(&self.term, &columns)).for_each(|(t, v)| *t = term(v));
        } else {
            let columns: Vec<Vec<f64>> = columns.iter().map(|c| kept.iter().map(|&i| c[i]).collect()).collect();
            kept.iter().zip(values(&self.term, &columns)).for_each(|(&i, v)| terms[i] = term(v));
        }
        terms
    }
}

/// 項 1 つ
#[derive(Clone, Copy)]
enum Term {
    /// 条件に合わない番号
    Skip,
    Value(f64),
    NotReal,
}

fn values(p: &Program, columns: &[Vec<f64>]) -> Vec<C> {
    let refs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let mut out = vec![C::default(); columns.last().map_or(0, Vec::len)];
    p.eval_batch(&refs, &mut out);
    out
}
