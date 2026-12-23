//! 平面の領域を流れで運ぶ計算（`views/transport.rs` から）。
//!
//! 領域の縁の点を 1 つずつ流す。隣どうしの真ん中を流した所が、両端を流した所の真ん中から離れる所だけに点を足し、どのコマでも
//! 形が合うまで繰り返す（まっすぐのまま写る場 — 回転・ずり・一様な広がり — では足さない）。塗りはコマごとに縁から作る（[`Carried::spans`]）。
//! 中を三角形に分けて流すと、鞍点の近くで三角形が際限なく増えるので、中は流さない。ただし、中の点が先に止まる場（1 点へ吸い込む場）が
//! あるので、中の何点かも流して、止まる時刻だけを見る。
//! 面積は、隣どうしの間を真ん中の点を通る放物線とみて足す（間隔の 4 乗で誤差が減る）

use std::collections::VecDeque;

use super::flow::{Flow, Stop, V};
use crate::timing::Job;

/// 縁の点の数の目安。全部のコマの所を覚えて画面へ渡すので、これを超えたら足すのをやめて、いつまで正しいかを言う
const ROOM: usize = 12_000;

pub type P = [f64; 2];

/// 運ぶ頼み
pub struct Task<'a> {
    pub flow: &'a Flow,
    pub times: &'a [f64],
    /// 縁のずれの許し
    pub tol: f64,
    /// 隣との、初めの間の上限（これより長ければ、ずれが見えなくても割る。S 字に曲がる所を見落とさないため）
    pub long: f64,
    /// 縁の点の数の上限
    pub room: usize,
    /// 画面の真ん中と対角線。画面から遠い所は、遠さに合わせて許しをゆるめる（指数で伸びる所を、遠くまで細かくしない）
    pub home: P,
    pub wide: f64,
}

impl Task<'_> {
    pub fn room(coarse: bool) -> usize {
        if coarse { ROOM / 6 } else { ROOM }
    }
}

/// 縁の点 1 つ
#[derive(Clone)]
struct Node {
    /// 全部のコマの所
    path: Vec<V>,
    /// 次の点の番号
    next: usize,
    /// 次の点との真ん中を流した所（調べ終わった所だけ）
    middle: Option<Vec<V>>,
}

/// 途中で止められる計算の状態
#[derive(Clone)]
pub struct Carried {
    nodes: Vec<Node>,
    /// 縁の線ごとの、始まりの点
    starts: Vec<usize>,
    /// 次の点との間を、まだ調べていない点
    open: VecDeque<usize>,
    /// 中の点の、全部のコマの所
    pub inner: Vec<Vec<V>>,
    /// 初めに止まった点
    pub stop: Option<Stop>,
    /// 正しい所のあるコマの数
    pub life: usize,
    /// 点を足すのをやめたときの、形が粗くなる初めのコマ
    pub rough: Option<usize>,
    /// 初めの縁の点の数（長い辺を割った分も）
    pub first: usize,
}

fn mid(a: V, b: V) -> V {
    [0, 1, 2].map(|k| 0.5 * (a[k] + b[k]))
}

fn cross(a: V, b: V) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn minus(a: V, b: V) -> V {
    [0, 1, 2].map(|k| a[k] - b[k])
}

/// 点が、縁の線（閉じた折れ線）の中か
fn within(p: P, ring: &[P]) -> bool {
    ring.windows(2).filter(|e| (e[0][1] > p[1]) != (e[1][1] > p[1]) && p[0] < e[0][0] + (e[1][0] - e[0][0]) * (p[1] - e[0][1]) / (e[1][1] - e[0][1])).count() % 2 == 1
}

/// 縁の線の向きを、領域を左に見る向きにそろえる（外側は左回り、穴は右回り）
pub fn turned(loops: Vec<Vec<P>>) -> Vec<Vec<P>> {
    let hole: Vec<bool> = (0..loops.len())
        .map(|i| {
            let m = [0, 1].map(|k| 0.5 * (loops[i][0][k] + loops[i][1][k]));
            loops.iter().enumerate().filter(|(j, l)| *j != i && within(m, l)).count() % 2 == 1
        })
        .collect();
    let left = |l: &[P]| l.windows(2).map(|e| e[0][0] * e[1][1] - e[0][1] * e[1][0]).sum::<f64>() > 0.0;
    loops.into_iter().zip(hole).map(|(l, h)| if left(&l) == h { l.into_iter().rev().collect() } else { l }).collect()
}

impl Carried {
    /// `loops` は閉じた縁の線（始まりと終わりが同じ点）、`inner` は中の点
    pub fn new(loops: &[Vec<P>], inner: &[P], task: &Task) -> Carried {
        let mut out = Carried {
            nodes: Vec::new(),
            starts: Vec::new(),
            open: VecDeque::new(),
            inner: Vec::new(),
            stop: None,
            life: task.times.len(),
            rough: None,
            first: 0,
        };
        for l in loops {
            let start = out.nodes.len();
            let n = l.len() - 1;
            for (k, p) in l[..n].iter().enumerate() {
                let path = out.follow([p[0], p[1], 0.0], task);
                out.nodes.push(Node { path, next: start + (k + 1) % n, middle: None });
            }
            out.starts.push(start);
        }
        out.first = out.nodes.len();
        out.open = (0..out.first).collect();
        for p in inner {
            let path = out.follow([p[0], p[1], 0.0], task);
            out.inner.push(path);
        }
        out
    }

    pub fn done(&self) -> bool {
        self.open.is_empty()
    }

    /// 縁の点の数
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    fn follow(&mut self, p: V, task: &Task) -> Vec<V> {
        let (path, stop) = task.flow.sampled(task.times[0], p, task.times);
        if let Some(s) = stop {
            if self.stop.is_none_or(|old| s.t < old.t) {
                self.stop = Some(s);
            }
            // 初めの時刻に動けない点があれば、1 コマも運べない
            let life = if s.t <= task.times[0] { 0 } else { path.iter().take_while(|p| p[0].is_finite()).count() };
            self.life = self.life.min(life);
        }
        path
    }

    /// 形が合うまで縁の点を足す。時間が来たら途中で戻る
    pub fn refine(&mut self, task: &Task, job: &Job) {
        while let Some(a) = self.open.pop_front() {
            let b = self.nodes[a].next;
            let path = self.follow(mid(self.nodes[a].path[0], self.nodes[b].path[0]), task);
            let (p, q) = (&self.nodes[a].path, &self.nodes[b].path);
            let off = (0..self.life).find(|&k| {
                let d = minus(path[k], mid(p[k], q[k]));
                let far = (path[k][0] - task.home[0]).hypot(path[k][1] - task.home[1]) / task.wide;
                d[0].hypot(d[1]) > task.tol * far.max(1.0)
            });
            let d = minus(q[0], p[0]);
            // 数の細かさの限りまで近い 2 点は、もう割れない
            let apart = d[0].hypot(d[1]) > 1e-13 * task.wide;
            if (off.is_some() || d[0].hypot(d[1]) > task.long) && apart && self.nodes.len() < task.room {
                let m = self.nodes.len();
                self.nodes.push(Node { path, next: b, middle: None });
                self.nodes[a].next = m;
                self.open.extend([a, m]);
                // 長い辺を初めに割った分は、曲がって足した点に数えない
                self.first += usize::from(off.is_none());
            } else {
                if let Some(k) = off {
                    self.rough = Some(self.rough.map_or(k, |r| r.min(k)));
                }
                self.nodes[a].middle = Some(path);
            }
            if job.out_of_time() {
                return;
            }
        }
    }

    /// 縁の線ごとの点の番号（始まりに戻る所まで）
    fn rings(&self) -> Vec<Vec<usize>> {
        let one = |s: &usize| {
            let mut out = vec![*s];
            let mut at = self.nodes[*s].next;
            while at != *s {
                out.push(at);
                at = self.nodes[at].next;
            }
            out
        };
        self.starts.iter().map(one).collect()
    }

    /// 次の点との間の真ん中の所（まだ調べていなければ、両端の真ん中）
    fn middle(&self, a: usize, k: usize) -> V {
        let n = &self.nodes[a];
        n.middle.as_ref().map(|m| m[k]).filter(|m| m[0].is_finite()).unwrap_or_else(|| mid(n.path[k], self.nodes[n.next].path[k]))
    }

    /// コマごとの面積（止まった後は NaN）
    pub fn areas(&self) -> Vec<f64> {
        let area = |k: usize| -> f64 {
            // 丸めが積もらないように、縁の 1 点から測る
            let o = self.nodes[0].path[k];
            let edge = |(a, n): (usize, &Node)| {
                let (p, q) = (minus(n.path[k], o), minus(self.nodes[n.next].path[k], o));
                let m = minus(minus(self.middle(a, k), o), mid(p, q));
                // 弦の三角形 + 放物線と弦の間（外へふくらめば足す）
                0.5 * cross(p, q) + 2.0 / 3.0 * cross(m, minus(q, p))
            };
            self.nodes.iter().enumerate().map(edge).sum()
        };
        (0..self.nodes[0].path.len()).map(|k| if k < self.life { area(k) } else { f64::NAN }).collect()
    }

    /// 縁の線（コマ k。閉じた折れ線）。点の数はどのコマでも同じ
    pub fn loops(&self, k: usize) -> Vec<Vec<V>> {
        let one = |r: Vec<usize>| {
            let mut out: Vec<V> = r.iter().flat_map(|a| [self.nodes[*a].path[k], self.middle(*a, k)]).collect();
            out.push(out[0]);
            out
        };
        self.rings().into_iter().map(one).collect()
    }
}

/// 縁の中を、`strips` 本の横の帯に分けて塗る四角形（左下・右下・右上・左上）。`area` は塗る範囲（横の下端・上端・縦の下端・上端）。
/// 帯の中を通り抜けない縁の所（いちばん上と下）は、帯の高さほど粗くなるが、縁の線に隠れる
pub fn spans(loops: &[Vec<V>], area: [f64; 4], strips: usize) -> Vec<[P; 4]> {
    let (lo, hi) = loops.iter().flatten().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
    let (lo, hi) = (lo.max(area[2]), hi.min(area[3]));
    if !(lo < hi) {
        return Vec::new();
    }
    let h = (hi - lo) / strips as f64;
    // 帯ごとの、真ん中の高さで縁を横切る所（横の座標と、上へ進むときの横のずれ）
    let mut hits: Vec<Vec<[f64; 3]>> = vec![Vec::new(); strips];
    for e in loops.iter().flat_map(|l| l.windows(2)) {
        let (a, b) = if e[0][1] <= e[1][1] { (e[0], e[1]) } else { (e[1], e[0]) };
        let first = (((a[1] - lo) / h - 0.5).ceil()).max(0.0) as usize;
        for (k, row) in hits.iter_mut().enumerate().skip(first) {
            let y = lo + (k as f64 + 0.5) * h;
            if y >= b[1] {
                break;
            }
            if y < a[1] {
                continue;
            }
            let at = |y: f64| (a[0] + (b[0] - a[0]) * ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0)).clamp(area[0], area[1]);
            row.push([at(y), at(y - 0.5 * h), at(y + 0.5 * h)]);
        }
    }
    let mut out = Vec::new();
    for (k, row) in hits.iter_mut().enumerate() {
        row.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let (y0, y1) = (lo + k as f64 * h, lo + (k + 1) as f64 * h);
        out.extend(row.chunks_exact(2).filter(|p| p[1][0] > p[0][0]).map(|p| [[p[0][1], y0], [p[1][1], y0], [p[1][2], y1], [p[0][2], y1]]));
    }
    out
}
