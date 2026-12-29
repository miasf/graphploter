//! 4 つの展開の絵: 立方体（座標の本当の所。押す前と同じ場所）と、右に真理値表・係数の表。
//!
//! - 2D は (横, 縦)、3D は表を y = 0 の縦の面に立てる。3D の 2 変数は、図の値を高さにする
//! - 値の色は、表も立方体も同じ 1 つの帯（0 が真ん中。範囲は出ている数の大きさの最大）。4 変数までは数も書くので、色だけに頼らない
//! - 効く頂点は、足す所が丸、引く所が四角の囲み。同じ頂点の真理値表の行も同じ色で囲む

use fieldnum::cube::{bit, edges, place};
use fieldnum::truth_forms::{slope, Form};

use super::super::walsh::draw::{bar, place_at};
use super::{text, Sheet, Show, Side};
use crate::equation::format_number;
use crate::scene::{Act, Action, Arrow, Label, Layer, Palette, Role, Scene, BREAK, P3};

/// マスの幅・高さと、2 つの表の間
const WIDE: f64 = 0.44;
const HIGH: f64 = 0.2;
const GAP: f64 = 0.16;
/// 表の下の端の高さ
const FOOT: f64 = 0.08;
/// 立方体と表の間
const APART: f64 = 0.45;
/// 数を書く変数の数
const WRITTEN: usize = 4;

impl Sheet<'_> {
    /// 立方体の右の端・表の真ん中の高さ・マスの高さ
    fn layout(&self) -> (f64, f64, f64) {
        // 表の下の端は、横軸の目盛りの数と重ならない高さ
        let middle = FOOT + 0.5 * HIGH * self.values.len() as f64;
        match self.n {
            1 | 2 => (1.0 + APART, middle, HIGH),
            3 | 4 => (1.6 + APART, middle, HIGH),
            n => (0.5 * n as f64 + APART, 0.5 * n as f64, n as f64 / ((1 << n) + 2) as f64),
        }
    }

    /// 列 j（0〜2 は真理値表、3〜7 は係数の表）の左の端
    fn left(&self, j: usize) -> f64 {
        self.layout().0 + WIDE * j as f64 + if j > 2 { GAP } else { 0.0 }
    }

    /// 行 r の下の端（上から 0, 1, …。見出しは −1）
    fn bottom(&self, r: f64) -> f64 {
        let (_, middle, h) = self.layout();
        middle + h * (0.5 * self.values.len() as f64 - r - 1.0)
    }

    fn cell(&self, j: usize, r: usize) -> [P3; 6] {
        let (_, _, h) = self.layout();
        let y = self.bottom(r as f64);
        bar(self.row, self.left(j) + 0.5 * WIDE, 0.5 * WIDE, y, y + h)
    }

    /// 列 a から b まで、行 r の囲み
    fn frame(&self, a: usize, b: usize, r: usize, inside: f64) -> [P3; 6] {
        let (x0, x1) = (self.left(a) + inside, self.left(b) + WIDE - inside);
        let (y0, y1) = (self.bottom(r as f64) + inside, self.bottom(r as f64) + self.layout().2 - inside);
        let p = |x, y| place_at(self.row, x, y);
        [p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1), p(x0, y0), BREAK]
    }

    fn write(&self, s: &mut Scene, j: usize, r: f64, text: String, role: Role) {
        let (_, _, h) = self.layout();
        s.labels.push(Label { at: place_at(self.row, self.left(j) + 0.5 * WIDE, self.bottom(r) + 0.5 * h), text, role });
    }

    /// 頂点の場所
    fn at(&self, x: usize) -> P3 {
        let mut p = place(self.n, x, self.row.flat);
        if self.raised() {
            p[2] = self.shown(x).unwrap_or(0.0);
        }
        self.row.place(&p)
    }

    /// 値を高さにするか（3D の 2 変数）
    fn raised(&self) -> bool {
        self.n == 2 && !self.row.flat
    }

    pub(super) fn draw(&self, s: &mut Scene) {
        let most = self.columns.iter().flat_map(|c| c.c.iter()).chain(&(0..self.values.len()).map(|x| self.shown(x)).collect::<Vec<_>>()).flatten().fold(1.0f64, |a, v| a.max(v.abs()));
        // 字は、マスより大きくならない間だけ（渡される範囲は、見えている幅より広いことがある）
        let written = self.n <= WRITTEN && self.row.view[1] - self.row.view[0] <= 18.0;
        self.coefficients(s, most, written);
        self.truth(s, most, written);
        self.cube(s, most, written);
        self.zoom(s);
    }

    /// 係数の表（たたくと、その係数が選ばれる）
    fn coefficients(&self, s: &mut Scene, most: f64, written: bool) {
        let rows = self.values.len();
        let (mut points, mut values, mut tags) = (Vec::new(), Vec::new(), Vec::new());
        let mut lost = Vec::new();
        for r in 0..rows {
            for (j, column) in self.columns.iter().enumerate() {
                let c = column.c[r];
                let cell = self.cell(3 + j + 1, r);
                points.extend(cell);
                values.extend([c.unwrap_or(0.0) as f32; 6]);
                let set = self.product(r);
                tags.push(match (column.form, c) {
                    (Form::Split(_), Some(v)) => format!("{}({}) = {}（{} の値）", self.name, self.code(r), format_number(v), self.term_name(0, r)),
                    (Form::Split(_), None) => format!("{}({}) は決めていない", self.name, self.code(r)),
                    (_, Some(v)) => format!("{} の{}の係数 {}", set, COLUMNS[j].1, text(v)),
                    (_, None) => format!("{} の{}の係数は決まらない（決めていない行の値が要る）", set, COLUMNS[j].1),
                });
                if c.is_none() {
                    // 決まらないマスは、0 のマスと色が同じなので、斜めの線で分ける
                    lost.extend([cell[0], cell[2], BREAK]);
                }
                if written {
                    self.write(s, 4 + j, r as f64, c.map_or(if j == 0 { "×" } else { "?" }.into(), text), Role::Main);
                }
            }
            if written && self.product(r).chars().count() <= 4 {
                self.write(s, 3, r as f64, self.product(r), Role::Aux);
            }
        }
        let pieces = (0..tags.len() as u32).map(|k| 6 * k).collect();
        s.fill(Layer { pieces, tags, pick: "tfpick".into(), range: Some((-most, most)), ..Layer::new(Role::Main, &points).colored(values, Palette::Diverging) });
        if !lost.is_empty() && !written {
            s.line(Layer::new(Role::Aux, &lost));
        }
        if written {
            self.write(s, 3, -1.0, "項".into(), Role::Aux);
            for (j, (head, _)) in COLUMNS.iter().enumerate() {
                self.write(s, 4 + j, -1.0, (*head).into(), if j == self.column { Role::Result } else { Role::Aux });
            }
        }
        // 足しているマスと、選んだマス
        if self.show != Show::Whole {
            let used: Vec<P3> = (0..rows).filter(|r| self.keeps(self.now().form.term_of(self.n, *r))).flat_map(|r| self.frame(4 + self.column, 4 + self.column, r, 0.012)).collect();
            if !used.is_empty() {
                s.line(Layer::new(Role::Main, &used).named("図の値に足した係数"));
            }
        }
        let picked: Vec<P3> = (0..rows).filter(|r| self.now().form.term_of(self.n, *r) == self.term()).flat_map(|r| self.frame(4 + self.column, 4 + self.column, r, 0.03)).collect();
        s.line(Layer::new(Role::Result, &picked).named("選んだ項"));
    }

    /// 真理値表: 組・元の値・図の値
    fn truth(&self, s: &mut Scene, most: f64, written: bool) {
        let rows = self.values.len();
        let (mut points, mut values, mut tags) = (Vec::new(), Vec::new(), Vec::new());
        let mut lost = Vec::new();
        let mut frames = [Vec::new(), Vec::new()];
        for r in 0..rows {
            let whole = self.values[r].map(|v| f64::from(u8::from(v)));
            for (j, v) in [(1, whole), (2, self.shown(r))] {
                let cell = self.cell(j, r);
                points.extend(cell);
                values.extend([v.unwrap_or(0.0) as f32; 6]);
                let what = if j == 1 { format!("{}({})", self.name, self.code(r)) } else { format!("({}) での図の値", self.code(r)) };
                tags.push(v.map_or(format!("{what} は{}", if j == 1 { "決めていない" } else { "決まらない" }), |v| format!("{what} = {}", text(v))));
                if v.is_none() {
                    lost.extend([cell[0], cell[2], BREAK]);
                }
                if written {
                    self.write(s, j, r as f64, v.map_or(if j == 1 { "×" } else { "?" }.into(), text), Role::Main);
                }
            }
            if written {
                self.write(s, 0, r as f64, self.code(r), Role::Main);
            }
            if let Some(v) = self.effect(r).filter(|v| *v != 0.0) {
                frames[usize::from(v < 0.0)].extend(self.frame(0, 2, r, 0.02));
            }
        }
        let pieces = (0..tags.len() as u32).map(|k| 6 * k).collect();
        s.fill(Layer { pieces, tags, range: Some((-most, most)), ..Layer::new(Role::Main, &points).colored(values, Palette::Diverging) });
        if !lost.is_empty() && !written {
            s.line(Layer::new(Role::Aux, &lost));
        }
        if written {
            let names: Vec<String> = (0..self.n).map(|k| self.var_name(k)).collect();
            let head = names.concat();
            let short = |t: String, other: &str| if t.chars().count() <= 5 { t } else { other.into() };
            self.write(s, 0, -1.0, short(head, "組"), Role::Aux);
            self.write(s, 1, -1.0, short(self.name.clone(), "元"), Role::Aux);
            self.write(s, 2, -1.0, "図".into(), Role::Aux);
        }
        let [plus, minus] = frames;
        for (role, points) in [(Role::Result, plus), (Role::Warn, minus)] {
            if !points.is_empty() {
                s.line(Layer::new(role, &points));
            }
        }
    }

    fn cube(&self, s: &mut Scene, most: f64, written: bool) {
        let n = self.n;
        let at: Vec<P3> = (0..self.values.len()).map(|x| self.at(x)).collect();
        // 高さにした値の、床の正方形
        let floor = |x: usize| self.row.place(&place(n, x, self.row.flat));
        let all = edges(n);
        let points: Vec<P3> = all.iter().flat_map(|(a, b, _)| [floor(*a), floor(*b), BREAK]).collect();
        let d = slope(&self.values, self.var);
        let tags = all.iter().map(|(a, b, k)| format!("{} — {}（{} だけが違う）", self.code(*a), self.code(*b), self.var_name(*k))).collect();
        s.line(Layer { pieces: (0..all.len() as u32).map(|k| 3 * k).collect(), tags, ..Layer::new(Role::Aux, &points) });
        if self.raised() {
            let stems: Vec<P3> = (0..4).flat_map(|x| [floor(x), at[x], BREAK]).collect();
            s.line(Layer::new(Role::Aux, &stems));
        }
        let b = bit(n, self.var);
        match self.side {
            // 0 → 1 は変数の増える向き、1 → 0 は逆向きの矢印。字は実数の多項式の偏微分
            Side::Slope => {
                for (low, high, v) in all.iter().filter(|e| e.2 == self.var).filter_map(|(a, b, _)| d[*a].filter(|v| *v != 0.0).map(|v| (floor(*a), floor(*b), v))) {
                    let on = |t: f64| [0, 1, 2].map(|k| low[k] + t * (high[k] - low[k]));
                    let (from, to, role) = if v > 0.0 { (on(0.16), on(0.72), Role::Result) } else { (on(0.84), on(0.28), Role::Warn) };
                    let tag = if n <= WRITTEN { if v > 0.0 { "+1" } else { "−1" }.into() } else { String::new() };
                    s.arrows.push(Arrow { role, tone: 0, from, to, tag });
                }
            }
            // もとの表のままの側
            Side::Fixed(one) => {
                let kept: Vec<P3> = all.iter().filter(|(p, q, k)| *k != self.var && (p & b != 0) == one && (q & b != 0) == one).flat_map(|(p, q, _)| [floor(*p), floor(*q), BREAK]).collect();
                if !kept.is_empty() {
                    s.line(Layer::new(Role::Main, &kept).named("止めた値の側（元の表のまま）"));
                }
            }
            Side::None => {}
        }
        self.marks(s, &at);
        let shown: Vec<Option<f64>> = (0..at.len()).map(|x| self.shown(x)).collect();
        let known: Vec<usize> = (0..at.len()).filter(|x| shown[*x].is_some()).collect();
        let tag = |x: usize| {
            let whole = self.values[x].map_or("決めていない".to_string(), |v| u8::from(v).to_string());
            let effect = self.effect(x).map_or("決まらない".into(), text);
            format!("({}) 元 {whole}・選んだ項 {effect}・図の値 {}", self.code(x), shown[x].map_or("決まらない".into(), text))
        };
        // 0・1 の値だけの展開は ●・○、実数の値は色
        let groups: Vec<(Role, Vec<usize>)> = if self.now().form.is_bits() {
            vec![(Role::Closed, known.iter().copied().filter(|x| shown[*x] == Some(1.0)).collect()), (Role::Open, known.iter().copied().filter(|x| shown[*x] == Some(0.0)).collect())]
        } else {
            vec![(Role::Main, known)]
        };
        for (role, list) in groups.into_iter().filter(|g| !g.1.is_empty()) {
            let points: Vec<P3> = list.iter().map(|x| at[*x]).collect();
            let mut l = Layer { pieces: (0..list.len() as u32).collect(), tags: list.iter().map(|x| tag(*x)).collect(), ..Layer::new(role, &points) };
            if role == Role::Main {
                l = l.colored(list.iter().map(|x| shown[*x].unwrap_or(0.0) as f32).collect(), Palette::Diverging);
                l.range = Some((-most, most));
            }
            s.point(l);
        }
        // 決まらない頂点は ×
        let lost: Vec<usize> = (0..at.len()).filter(|x| shown[*x].is_none()).collect();
        if !lost.is_empty() {
            let r = 0.6 * self.around();
            let up = self.up();
            let points: Vec<P3> = lost
                .iter()
                .flat_map(|x| {
                    let p = |a: f64, b: f64| shifted(at[*x], up, a * r, b * r);
                    [p(-1.0, -1.0), p(1.0, 1.0), BREAK, p(-1.0, 1.0), p(1.0, -1.0), BREAK]
                })
                .collect();
            s.line(Layer { pieces: (0..lost.len() as u32).map(|k| 6 * k).collect(), tags: lost.iter().map(|x| tag(*x)).collect(), ..Layer::new(Role::Main, &points) }.named("決まらない頂点"));
        }
        // 頂点の番号と図の値（4 変数は外の立方体だけ。値は表にもある）
        if written {
            for x in (0..at.len()).filter(|x| n < 4 || x & 1 == 0) {
                let value = shown[x].map_or("?".into(), text);
                s.labels.push(Label { at: shifted(at[x], self.up(), 0.0, 1.75 * self.around()), text: format!("{}: {value}", self.code(x)), role: Role::Main });
            }
        }
    }

    /// 効く頂点の囲みの大きさ
    fn around(&self) -> f64 {
        match self.n {
            1..=3 => 0.075,
            4 => 0.055,
            n => {
                let (a, b) = (place(n, 1 << (n - 1), true), place(n, 1 << (n - 2), true));
                0.3 * (b[0] - a[0]).abs().min(0.6)
            }
        }
    }

    fn up(&self) -> usize {
        if self.row.flat { 1 } else { 2 }
    }

    /// 選んだ項が足す頂点（丸）・引く頂点（四角）
    fn marks(&self, s: &mut Scene, at: &[P3]) {
        let r = self.around();
        for (minus, role, name, sides) in [(false, Role::Result, "選んだ項が足す頂点", 24), (true, Role::Warn, "選んだ項が引く頂点", 4)] {
            let on: Vec<usize> = (0..at.len()).filter(|x| self.effect(*x).is_some_and(|v| v != 0.0 && (v < 0.0) == minus)).collect();
            if on.is_empty() {
                continue;
            }
            let points: Vec<P3> = on
                .iter()
                .flat_map(|x| {
                    let turn = |k: usize| std::f64::consts::TAU * (k as f64 + 0.5) / sides as f64;
                    (0..=sides).map(move |k| shifted(at[*x], self.up(), r * turn(k).cos(), r * turn(k).sin())).chain([BREAK])
                })
                .collect();
            s.line(Layer::new(role, &points).named(name));
        }
    }

    /// 図が表示範囲からはみ出すか、小さすぎるときの「図に合わせて拡大」
    fn zoom(&self, s: &mut Scene) {
        let (_, middle, h) = self.layout();
        let tall = 0.5 * h * (self.values.len() + 2) as f64;
        let (x0, x1) = (if self.n > 4 { -0.5 * self.n as f64 } else { 0.0 } - 0.2, self.left(7) + WIDE + 0.1);
        let (y0, y1) = ((middle - tall).min(-0.2), (middle + tall).max(1.45));
        let v = &self.row.view;
        let up = 2 * self.up();
        let half = (0.52 * (x1 - x0)).max(0.55 * (y1 - y0));
        let inside = v[0] <= x0 && v[1] >= x1 && v[up] <= y0 && v[up + 1] >= y1;
        if !inside || v[1] - v[0] > 4.5 * half {
            let (x, y) = (0.5 * (x0 + x1), 0.5 * (y0 + y1));
            s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom(if self.row.flat { [x, y, 0.0, half] } else { [x, 0.0, y, half] }) });
        }
    }
}

/// 係数の列の見出しと、札の中の呼び名
const COLUMNS: [(&str, &str); 4] = [("割る", "値"), ("⊕", " ⊕ の多項式"), ("実数", "実数の多項式"), ("波", "波")];

/// 画面の横と縦（`up` の成分）にずらした点
fn shifted(p: P3, up: usize, x: f64, y: f64) -> P3 {
    let mut q = p;
    q[0] += x;
    q[up] += y;
    q
}
