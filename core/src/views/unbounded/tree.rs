//! 整数を $p$ で割った余りで分けていく木（文書 42 の ST9）。上から $k$ 段目の節は $\mathbb Z/p^k\mathbb Z$ の類で、2 つの数の道が何段目まで
//! 同じ枝かが $\lvert x-y\rvert_p$ を決める。段の数は ⚙（`ubdepth`）、2 点は図の上でつかめる（`uba`・`ubb`）。
//! 描くのは有限の段だけなので、いつも行に段の数を書く（文書 42 の D6）

use crate::exact::num::Int;
use crate::scene::{Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};
use crate::views::Row;

/// 図の大きさ
const WIDE: f64 = 10.0;
const TALL: f64 = 5.0;
/// いちばん下の節の、数の限りと、名前を書く数の限り
const LEAVES: u64 = 2_100;
const NAMED: u64 = 32;

pub(super) struct Tree {
    pub p: u64,
    pub depth: u32,
}

/// 木の上の道 1 本（余りと、名前）
pub(super) struct Path {
    pub leaf: u64,
    pub name: String,
}

impl Tree {
    /// ⚙ の段の数（無ければ、葉が 32 個ほどまで。`need` 段は見せる）
    pub(super) fn of(row: &Row, p: &Int, need: u32) -> Option<Tree> {
        let p = u64::try_from(p.clone()).ok().filter(|p| *p <= 40)?;
        let fits = |most: u64| (1..12).take_while(|k| p.checked_pow(*k).is_some_and(|n| n <= most)).last().unwrap_or(1);
        let depth = (row.settings.number("ubdepth", f64::from(fits(NAMED).max(need))).round().max(1.0) as u32).min(fits(LEAVES));
        Some(Tree { p, depth })
    }

    pub(super) fn leaves(&self) -> u64 {
        self.p.pow(self.depth)
    }

    /// `level` 段目の、余り `r` の節の横の番号（下の桁から順に枝を選ぶ）
    fn place(&self, level: u32, r: u64) -> u64 {
        let (mut r, mut at) = (r % self.p.pow(level), 0);
        for _ in 0..level {
            at = at * self.p + r % self.p;
            r /= self.p;
        }
        at
    }

    fn at(&self, level: u32, r: u64) -> [f64; 2] {
        let n = self.p.pow(level) as f64;
        [-WIDE / 2.0 + WIDE * (self.place(level, r) as f64 + 0.5) / n, TALL / 2.0 - TALL * f64::from(level) / f64::from(self.depth)]
    }

    /// つかんだ横の位置から、葉の余り
    pub(super) fn taken(&self, x: f64) -> u64 {
        let n = self.leaves();
        let mut at = ((x + WIDE / 2.0) / WIDE * n as f64).floor().clamp(0.0, n as f64 - 1.0) as u64;
        // 番号の桁を逆に並べると余り
        let mut r = 0;
        for _ in 0..self.depth {
            r = r * self.p + at % self.p;
            at /= self.p;
        }
        r
    }

    /// 2 つの余りの道が同じ枝を通る段の数
    pub(super) fn shared(&self, a: u64, b: u64) -> u32 {
        (1..=self.depth).take_while(|k| a % self.p.pow(*k) == b % self.p.pow(*k)).count() as u32
    }

    /// 木と道。`held` なら道の先をつかめる
    pub(super) fn draw(&self, row: &Row, s: &mut Scene, paths: &[Path], held: bool) {
        let put = |q: [f64; 2]| -> P3 { if row.flat { row.place(&[q[0], q[1], 0.0]) } else { row.place(&[q[0], 0.0, q[1]]) } };
        let (p, depth) = (self.p, self.depth);
        let mut edges: Vec<P3> = Vec::new();
        for k in 1..=depth {
            for r in 0..p.pow(k) {
                edges.extend([put(self.at(k - 1, r)), put(self.at(k, r)), BREAK]);
            }
        }
        s.line(Layer::new(Role::Aux, &edges));
        let ends: Vec<P3> = (0..self.leaves()).map(|r| put(self.at(depth, r))).collect();
        s.point(Layer::new(Role::Aux, &ends));
        // 道。同じ枝の所は目立つ色で、1 本にまとめる
        let common = if let [a, b] = paths { self.shared(a.leaf, b.leaf) } else { 0 };
        let mut tracks = Vec::new();
        for (k, path) in paths.iter().enumerate() {
            let walk: Vec<P3> = (1..=depth).flat_map(|l| [put(self.at(l - 1, path.leaf)), put(self.at(l, path.leaf)), BREAK]).collect();
            let layer = s.line(Layer::new(Role::Main, &walk).tone(k as u8 + 1).named(&path.name));
            tracks.push(Track { target: Target::Lines(layer), part: Part::Shown, data: (0..=depth).flat_map(|l| [0.0, f64::from(3 * l)]).collect() });
            s.point(Layer::new(Role::Closed, &[put(self.at(depth, path.leaf))]).tone(k as u8 + 1));
        }
        if common > 0 {
            let leaf = paths[0].leaf;
            let walk: Vec<P3> = (1..=common).flat_map(|l| [put(self.at(l - 1, leaf)), put(self.at(l, leaf)), BREAK]).collect();
            let layer = s.line(Layer::new(Role::Result, &walk).named("同じ枝"));
            tracks.push(Track { target: Target::Lines(layer), part: Part::Shown, data: (0..=depth).flat_map(|l| [0.0, f64::from(3 * l.min(common))]).collect() });
        }
        // 段と葉の名前
        let px = crate::views::numbers::pixel(row);
        let step = TALL / f64::from(depth);
        for l in 1..=depth {
            let text = format!("mod {}", p.pow(l));
            s.labels.push(Label { at: put([-WIDE / 2.0 - (text.len() as f64 * 8.0 + 14.0) * px, TALL / 2.0 - step * f64::from(l)]), text, role: Role::Aux });
        }
        let gap = WIDE / self.leaves() as f64;
        let digits = (self.leaves() - 1).to_string().len() as f64;
        let every = self.leaves() <= NAMED && gap > (digits * 9.0 + 4.0) * px;
        for r in 0..self.leaves() {
            if every || paths.iter().any(|q| q.leaf == r) {
                let q = self.at(depth, r);
                let role = if paths.iter().any(|q| q.leaf == r) { Role::Main } else { Role::Aux };
                s.labels.push(Label { at: put([q[0] - r.to_string().len() as f64 * 4.0 * px, q[1] - 24.0 * px]), text: r.to_string(), role });
            }
        }
        if held {
            for (path, key) in paths.iter().zip(["uba", "ubb"]) {
                s.handles.push(InputPoint { at: put(self.at(depth, path.leaf)), write: [Write::Setting(key.into()), Write::None, Write::None], within: Some([-WIDE / 2.0, WIDE / 2.0]) });
            }
        }
        if !paths.is_empty() {
            let texts = (0..=depth)
                .map(|l| {
                    if l == 0 {
                        return "まだ分けていない".into();
                    }
                    let m = p.pow(l);
                    let each: Vec<String> = paths.iter().map(|q| format!("{} ≡ {}", q.name, q.leaf % m)).collect();
                    let same = if paths.len() < 2 { "" } else if l <= common { "。同じ枝" } else { "。別の枝" };
                    format!("mod {m}: {}{same}", each.join("、"))
                })
                .collect();
            s.frames = Some(Frames { name: "段".into(), times: (0..=depth).map(f64::from).collect(), at: depth as usize, tracks, texts });
        }
        s.note(format!("図は {depth} 段目（mod {}）まで。本当の木は、下へ限りなく続きます", self.leaves()));
    }
}

/// つかんだ点の設定
pub(super) fn held(row: &Row, tree: &Tree, key: &str) -> Option<u64> {
    row.settings.text(key).and_then(|t| t.trim().parse::<f64>().ok()).map(|x| tree.taken(x))
}
