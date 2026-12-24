//! 格子の辺のビット（文書 32 の BA11）: 頂点 $(i,j)$、右と上の隣への辺の値 $e(p,q)$、四角の値（4 辺の ⊕）。
//!
//! - 辺は値 1 が太い線と字の「1」、0 が細い線。四角は値 1 を塗る。頂点は、辺の値が頂点の値の ⊕ で書けるとき ● = 1・○ = 0
//! - たたくと反転: 頂点は、集まる辺を全部（四角は変わらない）。辺は 1 本だけ（両側の四角が変わる）
//! - ▶ は、長方形の周りを 1 周して ⊕ を足していく（囲んだ四角の値の ⊕ と同じになる）。長方形の角はつかんで動かせる

use fieldnum::edge_bits::{from_vertices, potential, Grid};

use super::super::{Row, Shaped};
use crate::expand::screen_name;
use crate::scene::{Act, Action, Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};

/// つかめる角の点を、長方形の角から外へ離す幅（頂点をたたけるように）
pub(super) const AWAY: f64 = 0.35;
/// 1 周する道と、長方形の間
const BESIDE: f64 = 0.12;
/// 札と字を付ける四角の数の上限
const TAGGED: usize = 20_000;
const WORDS: usize = 64;

pub(super) fn row(row: &Row, d: &crate::generic::Info) -> Result<Shaped, String> {
    let Some((edge, vertex)) = &d.edge else { return Ok(Shaped::No) };
    let name = screen_name(&d.name);
    let size = |key: &str| row.settings.number(key, 4.0).round().clamp(1.0, 4096.0) as usize;
    let g = Grid { w: size("ebw"), h: size("ebh") };
    let ends = g.edges();
    let point = |v: usize| g.at(v).map(|c| c as f64);
    // 両方の向きの値
    let program = row.program(edge, &["x", "y", "z", "w"])?;
    let [p] = program.as_slice() else { return Err(format!("{name}(p, q) は、値が 0 か 1 の式にしてください")) };
    let read = |swap: bool| -> Result<Vec<bool>, String> {
        let cols: Vec<Vec<f64>> = (0..4).map(|c| ends.iter().map(|(a, b)| point(if (c < 2) != swap { *a } else { *b })[c % 2]).collect()).collect();
        let mut out = vec![0.0; ends.len()];
        p.eval_batch_real(&cols.iter().map(Vec::as_slice).collect::<Vec<_>>(), &mut out);
        out.iter()
            .zip(&ends)
            .map(|(v, (a, b))| match v {
                _ if *v == 0.0 => Ok(false),
                _ if *v == 1.0 => Ok(true),
                _ => {
                    let (a, b) = if swap { (*b, *a) } else { (*a, *b) };
                    let at = |v: usize| format!("({}, {})", g.at(v)[0], g.at(v)[1]);
                    let got = if v.is_finite() { format!("は {}", crate::equation::format_number(*v)) } else { "には値がありません".into() };
                    Err(format!("{name}({}, {}) {got}。辺の値は、いつも 0 か 1 になる式にしてください", at(a), at(b)))
                }
            })
            .collect()
    };
    let (base, back) = (read(false)?, read(true)?);
    let turned = base.iter().zip(&back).filter(|(a, b)| a != b).count();
    // 頂点の値: 式に使った関数で書けていればその値、なければ左下を 0 として求めたもの
    let own = vertex.as_ref().and_then(|t| {
        let program = row.program(t, &["x", "y"]).ok()?;
        let [p] = program.as_slice() else { return None };
        let cols: Vec<Vec<f64>> = (0..2).map(|c| (0..g.vertices()).map(|v| point(v)[c]).collect()).collect();
        let mut out = vec![0.0; g.vertices()];
        p.eval_batch_real(&[&cols[0], &cols[1]], &mut out);
        let bits = out.iter().map(|v| if *v == 0.0 { Some(false) } else { (*v == 1.0).then_some(true) }).collect::<Option<Vec<_>>>()?;
        (from_vertices(g, &bits) == base).then_some(bits)
    });
    let named = own.is_some();
    // 反転
    let flips = |key: &str, size: usize| {
        let mut out = vec![false; size];
        row.settings.text(key).unwrap_or("").split_whitespace().filter_map(|k| k.parse::<usize>().ok()).filter(|k| *k < size).for_each(|k| out[k] ^= true);
        out
    };
    let (points, lines) = (flips("ebflipv", g.vertices()), flips("ebflipe", ends.len()));
    let bits: Vec<bool> = ends.iter().enumerate().map(|(k, (a, b))| base[k] ^ points[*a] ^ points[*b] ^ lines[k]).collect();
    let values = match own {
        Some(v) => Some(v.iter().zip(&points).map(|(a, b)| a ^ b).collect()),
        None => potential(g, &bits),
    };
    let squares = g.squares(&bits);
    let ones = squares.iter().filter(|v| **v).count();
    let mut s = Scene::new(format!("{} × {} の格子の辺の 0・1", g.w, g.h));
    crate::expand::mark_def_line(&d.name, Some(s.kind.clone()));
    crate::expand::note_used(&d.name);
    // たたいて数が変わっても、文の折り返しが変わらないように、けたをそろえる
    let digits = squares.len().to_string().len();
    let pad = |k: usize| format!("{k:\u{2007}>digits$}");
    let turned_now = points.iter().chain(&lines).filter(|v| **v).count();
    s.note(if ones == 0 {
        format!("塗った四角（4 辺の ⊕ が 1）は {} 個のうち {} 個。どの閉じた道でも ⊕ は 0", squares.len(), pad(0))
    } else {
        format!("塗った四角（4 辺の ⊕ が 1）は {} 個のうち {} 個。奇数個を囲む道では ⊕ は 1", squares.len(), pad(ones))
    });
    s.note(match (&values, named) {
        (Some(_), true) => format!("太い辺と ● が 1、細い辺と ○ が 0。たたくと反転（反転中 {} か所）", pad(turned_now)),
        (Some(_), false) => format!("頂点の値 ●・○（左下は 0）の ⊕ で書ける。たたくと反転（反転中 {} か所）", pad(turned_now)),
        (None, _) => format!("頂点の値（●・○）の ⊕ では書けない。たたくと反転（反転中 {} か所）", pad(turned_now)),
    });
    if turned > 0 {
        s.note(format!("{name}(p, q) と {name}(q, p) が違う辺が {turned} 本あります。図は、左か下の頂点を p とした値"));
    }
    if row.draw {
        Picture { row, g, ends: &ends, bits: &bits, squares: &squares, values: values.as_deref() }.draw(&mut s);
    }
    Ok(Shaped::Scene(s))
}

struct Picture<'a> {
    row: &'a Row<'a>,
    g: Grid,
    ends: &'a [(usize, usize)],
    bits: &'a [bool],
    squares: &'a [bool],
    values: Option<&'a [bool]>,
}

impl Picture<'_> {
    fn at(&self, v: usize) -> P3 {
        let [i, j] = self.g.at(v);
        self.row.place(&[i as f64, j as f64, 0.0])
    }

    fn pair(&self, v: usize) -> String {
        let [i, j] = self.g.at(v);
        format!("({i}, {j})")
    }

    fn draw(&self, s: &mut Scene) {
        let g = self.g;
        let tagged = g.w * g.h <= TAGGED;
        // 四角（1 の所だけ塗る）
        let mut fill = Layer::new(Role::Warn, &[]);
        for (k, _) in self.squares.iter().enumerate().filter(|(_, v)| **v) {
            let (i, j) = (k % g.w, k / g.w);
            let c = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| self.at(g.vertex(i, j)));
            if tagged {
                fill.pieces.push(fill.len() as u32);
                fill.tags.push(format!("({i}, {j}) の右上の四角: 4 辺の ⊕ は 1"));
            }
            fill.points.extend([c[0], c[1], c[2], c[0], c[2], c[3]].iter().flatten());
        }
        if !fill.is_empty() {
            s.fill(fill);
        }
        // 辺: 下に全部の細い線（たたける）、上に 1 の太い線
        let all: Vec<P3> = self.ends.iter().flat_map(|(a, b)| [self.at(*a), self.at(*b), BREAK]).collect();
        let mut thin = Layer::new(Role::Aux, &all);
        if tagged {
            thin.pieces = (0..self.ends.len() as u32).map(|k| 3 * k).collect();
            thin.tags = self.ends.iter().map(|(a, b)| format!("辺 {}—{} を反転", self.pair(*a), self.pair(*b))).collect();
            thin.pick = "ebflipe~".into();
        }
        s.line(thin);
        let lit: Vec<P3> = self.ends.iter().zip(self.bits).filter(|(_, v)| **v).flat_map(|((a, b), _)| [self.at(*a), self.at(*b), BREAK]).collect();
        if !lit.is_empty() {
            s.line(Layer::new(Role::Main, &lit));
        }
        if g.w * g.h <= WORDS {
            for ((a, b), _) in self.ends.iter().zip(self.bits).filter(|(_, v)| **v) {
                let (p, q) = (self.at(*a), self.at(*b));
                s.labels.push(Label { at: [0, 1, 2].map(|k| 0.5 * (p[k] + q[k])), text: "1".into(), role: Role::Aux });
            }
        }
        // 頂点
        let all: Vec<P3> = (0..g.vertices()).map(|v| self.at(v)).collect();
        let mut base = Layer::new(Role::Aux, &all);
        if tagged {
            base.pieces = (0..all.len() as u32).collect();
            // 札はたたいた後も残るので、反転する前の値は書かない
            base.tags = (0..all.len()).map(|v| format!("頂点 {} を反転（集まる辺の全部）", self.pair(v))).collect();
            base.pick = "ebflipv~".into();
        }
        s.point(base);
        if let Some(list) = self.values {
            for (role, value) in [(Role::Closed, true), (Role::Open, false)] {
                let at: Vec<P3> = (0..all.len()).filter(|v| list[*v] == value).map(|v| all[v]).collect();
                if !at.is_empty() {
                    s.point(Layer::new(role, &at));
                }
            }
        }
        self.walk(s);
        // 図の全部が入るように
        let half = 0.65 * g.w.max(g.h) as f64 + 0.5;
        let c = self.row.place(&[0.5 * g.w as f64, 0.5 * g.h as f64, 0.0]);
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([c[0], c[1], c[2], half]) });
    }

    /// 長方形の周りを 1 周する ▶
    fn walk(&self, s: &mut Scene) {
        let g = self.g;
        let corner = |key: &str, default: usize, away: f64, most: usize| (self.row.settings.number(key, default as f64 + away) - away).round().clamp(0.0, most as f64) as usize;
        let (mut x, mut y) = ([corner("ebx0", 0, -AWAY, g.w), corner("ebx1", g.w, AWAY, g.w)], [corner("eby0", 0, -AWAY, g.h), corner("eby1", g.h, AWAY, g.h)]);
        // つかめる点は、置いた所に
        for (k, away) in [(0, -AWAY), (1, AWAY)] {
            let keys = [["ebx0", "eby0"], ["ebx1", "eby1"]][k];
            s.handles.push(InputPoint {
                at: self.row.place(&[x[k] as f64 + away, y[k] as f64 + away, 0.0]),
                write: [Write::Setting(keys[0].into()), Write::Setting(keys[1].into()), Write::None],
                within: None,
            });
        }
        x.sort_unstable();
        y.sort_unstable();
        let rim = g.rim([x[0], y[0]], [x[1], y[1]]);
        let start = g.vertex(x[0], y[0]);
        let inside = (y[0]..y[1]).flat_map(|j| (x[0]..x[1]).map(move |i| j * g.w + i)).filter(|k| self.squares[*k]).count();
        // 道は、辺の太さが隠れないように、長方形の少し外を通す
        let (w, h) = (x[1] - x[0], y[1] - y[0]);
        let beside = |k: usize, v: usize| {
            let out = |low: bool, high: bool| if low { -BESIDE } else if high { BESIDE } else { 0.0 };
            // 何歩目かで、下・右・上・左のどの辺にいるか
            let (right, top, left) = (w, w + h, 2 * w + h);
            let [i, j] = self.g.at(v);
            self.row.place(&[i as f64 + out(k == 0 || k >= left, (right..=top).contains(&k)), j as f64 + out(k <= right || k == rim.len(), (top..=left).contains(&k)), 0.0])
        };
        let mut path = vec![beside(0, start)];
        let mut sum = false;
        let mut texts = vec![format!("{} から、長方形の周りを左回りに 1 周する", self.pair(start))];
        for (e, v) in &rim {
            let before = sum;
            sum ^= self.bits[*e];
            path.push(beside(path.len(), *v));
            texts.push(format!("{} へ: {} ⊕ {} = {}", self.pair(*v), u8::from(before), u8::from(self.bits[*e]), u8::from(sum)));
        }
        let end = format!("長方形の周りの ⊕ は {}。囲んだ四角のうち値が 1 のものは {inside:\u{2007}>1$} 個で、その偶奇と同じ", u8::from(sum), self.squares.len().to_string().len());
        s.note(end.clone());
        if rim.is_empty() {
            return;
        }
        if let Some(last) = texts.last_mut() {
            *last = format!("{last}。{end}");
        }
        let count = path.len();
        let line = s.line(Layer::new(Role::Result, &path));
        let dot = s.point(Layer::new(Role::Result, &path[..1]));
        s.frames = Some(Frames {
            name: "歩".into(),
            times: (0..count).map(|k| k as f64).collect(),
            at: 0,
            tracks: vec![
                Track { target: Target::Lines(line), part: Part::Shown, data: (0..count).flat_map(|k| [0.0, k as f64 + 1.0]).collect() },
                Track { target: Target::Points(dot), part: Part::All, data: path.iter().flatten().copied().collect() },
            ],
            texts,
        });
    }
}
