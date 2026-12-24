//! 立方体の絵（文書 32 の BA3）: 頂点・光る辺・面・感度・色の表・点を選んだ展開の ▶。
//!
//! - 置き場所は `fieldnum::cube::place`（n ≤ 3 は本当の座標、n = 4 は大小 2 つの立方体、n ≥ 5 は 1 の個数の段）。
//!   3D 表示の 2 変数の関数だけは、値を高さにした 4 点と、床の正方形
//! - 色だけで分けない: 値 1 は ●、0 は ○。光る辺は太さも違う
//! - 頂点・辺・面は、たたくと値の札が出る（層の `pieces`・`tags`）。頂点の番号は、いちばん下の薄い点の層が受ける

use fieldnum::cube::{anf, bit, changes, edges, expansion, members, monomials, place, sensitivity, subsets};

use super::change::Change;
use super::share_text;
use crate::expand::screen_name;
use crate::parser::Expr;
use crate::raster::{Raster, RasterKind};
use crate::scene::{Act, Action, CellIndex, Cells, Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::value_logic::table::Table;
use crate::views::Row;

/// これより多い変数は、線が重なって読めないので、始めから色の表にする（⚙ で段の図にも戻せる）
const DENSE: usize = 9;
/// 色の表の 1 辺のマスの上限（変数がこれより多ければ、いくつかの組の 1 の割合を 1 マスに）
const SIDE: usize = 1 << 10;
/// 文に書く代数標準形の項の数
const TERMS: usize = 12;

/// 光らせる辺
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Lit {
    None,
    /// この変数の向き
    One(usize),
    All,
}

pub(super) struct Picture<'a> {
    pub row: &'a Row<'a>,
    /// 画面に出す名前
    pub name: String,
    pub t: &'a Table,
    /// 差分の行なら、その向き（`t` は差分の値）
    pub change: Option<&'a Change>,
}

/// 代数標準形の項の文（多ければ初めの項だけ）
fn sum_text(terms: &[Vec<usize>], write: &dyn Fn(usize) -> String) -> String {
    if terms.is_empty() {
        return "0".into();
    }
    let shown: Vec<String> = terms.iter().take(TERMS).map(|m| if m.is_empty() { "1".into() } else { m.iter().map(|k| write(*k)).collect() }).collect();
    let more = if terms.len() > TERMS { format!(" ⊕ …（全部で {} 項）", crate::timing::count_text(terms.len() as f64)) } else { String::new() };
    shown.join(" ⊕ ") + &more
}

/// 代数標準形の文 `x ⊕ z ⊕ xy`
pub(super) fn polynomial(t: &Table) -> String {
    sum_text(&monomials(t.n(), &anf(&t.values)), &|k| screen_name(&t.vars[k]))
}

/// 代数標準形の LaTeX（全部の項。0・1 の演算の行と読まれるように、演算が 1 つも無い式には ⊕0 を付ける）
pub(super) fn polynomial_latex(t: &Table) -> String {
    let terms = monomials(t.n(), &anf(&t.values));
    let term = |m: &Vec<usize>| if m.is_empty() { "1".into() } else { m.iter().map(|k| crate::ellipsis::tex_of(&Expr::Var(t.vars[*k].clone()))).collect::<Vec<_>>().join("\\land ") };
    match terms.as_slice() {
        [] => "0\\oplus0".into(),
        [one] if one.len() < 2 => format!("{}\\oplus0", term(one)),
        many => many.iter().map(term).collect::<Vec<_>>().join("\\oplus "),
    }
}

impl Picture<'_> {
    fn n(&self) -> usize {
        self.t.n()
    }

    fn var(&self, k: usize) -> String {
        screen_name(&self.t.vars[k])
    }

    /// 組の文 `(1, 0, 1)`
    fn tuple(&self, code: usize) -> String {
        let bits: Vec<&str> = (0..self.n()).map(|k| if code & bit(self.n(), k) != 0 { "1" } else { "0" }).collect();
        format!("({})", bits.join(", "))
    }

    fn digit(&self, code: usize) -> u8 {
        u8::from(self.t.values[code])
    }

    /// 値を高さにするか（3D の 2 変数の関数）
    fn raised(&self) -> bool {
        self.n() == 2 && !self.row.flat
    }

    /// 頂点の、床での場所
    fn floor(&self, code: usize) -> P3 {
        self.row.place(&place(self.n(), code, self.row.flat))
    }

    /// 頂点の印の場所
    fn at(&self, code: usize) -> P3 {
        if self.raised() {
            let p = place(2, code, false);
            return self.row.place(&[p[0], p[1], f64::from(self.digit(code))]);
        }
        self.floor(code)
    }

    /// 隣の頂点との間隔（印の大きさの元）
    fn gap(&self) -> f64 {
        match self.n() {
            0..=3 => 1.0,
            4 => 0.4,
            n => {
                let (a, b) = (place(n, 1 << (n - 1), true), place(n, 1 << (n - 2), true));
                (b[0] - a[0]).abs().min(1.0)
            }
        }
    }

    fn head(&self) -> String {
        format!("0・1 の値の {} 点（{} 変数の立方体）", crate::timing::count_text(self.t.values.len() as f64), self.n())
    }

    fn table_form(&self) -> bool {
        match self.row.settings.text("cubeform") {
            Some("table") => self.n() >= 2,
            Some("cube") => self.n() > 14,
            _ => self.n() >= DENSE,
        }
    }

    /// 関数の絵（⚙ の光らせる向き・感度・展開も）
    pub fn function(&self) -> Scene {
        let lit = match self.row.settings.text("cubelit") {
            Some("all") => Lit::All,
            Some(k) => k.trim().parse::<usize>().ok().filter(|k| (1..=self.n()).contains(k)).map_or(Lit::None, |k| Lit::One(k - 1)),
            None => Lit::None,
        };
        self.lit(lit)
    }

    /// 辺を光らせた関数の絵
    pub fn lit(&self, lit: Lit) -> Scene {
        let mut s = Scene::new(self.head());
        self.numbers(&mut s);
        self.layout_note(&mut s);
        if !self.row.draw {
            return s;
        }
        if self.table_form() {
            self.colors(&mut s);
            return s;
        }
        if self.row.settings.on("cubesens", false) {
            self.sensitivities(&mut s);
        }
        let on = |a: usize, b: usize, k: usize| (lit == Lit::All || lit == Lit::One(k)) && self.t.values[a] != self.t.values[b];
        self.edges(&mut s, &on, &|a, b, k| {
            let (p, q) = (self.digit(a), self.digit(b));
            format!("{0}{1} = {p}、{0}{2} = {q}。{3} の微分は {4}", self.name, self.tuple(a), self.tuple(b), self.var(k), p ^ q)
        });
        let play = self.row.settings.on("cubeplay", false);
        self.vertices(&mut s, play);
        self.zoom(&mut s);
        if play {
            self.expansion(&mut s);
        }
        s
    }

    /// 差分の行の絵: 向きの線・面・立体を光らせる。2 変数は、値の点（●・○）も
    pub fn change(&self) -> Scene {
        let n = self.n();
        let Some(change) = self.change else { return self.function() };
        let names = |mask: usize| members(n, mask).into_iter().map(|k| self.var(k)).collect::<Vec<_>>().join(", ");
        let (mask, what, unit) = match *change {
            Change::Along(0) => (0, "向き 0 の差分（どこも反転しないので、いつも 0）".to_string(), "組"),
            Change::Along(m) if m.count_ones() == 1 => (m, format!("ブール微分（{} を反転すると値が変わる辺）", names(m)), "本"),
            Change::Along(m) => (m, format!("向き {} の差分（{} を同時に反転すると値が変わる組）", self.tuple(m), names(m)), "組"),
            Change::Group(m) if m.count_ones() == 2 => (m, format!("2 階のブール微分（{} の面で、角の値の ⊕ が 1 の所）", names(m)), "枚"),
            Change::Group(m) => (m, format!("{} 階のブール微分（{} の立体で、角の値の ⊕ が 1 の所）", m.count_ones(), names(m)), "個"),
        };
        // 1 つの線・面・立体に入る頂点の数
        let each = if matches!(change, Change::Along(_)) { 2 } else { 1 << mask.count_ones() };
        let (all, on) = (self.t.values.len() / each, self.t.values.iter().filter(|v| **v).count() / each);
        let mut s = Scene::new(format!("{what}: {all} {unit}のうち {on} {unit}"));
        s.note(format!("差分の代数標準形: {}", polynomial(self.t)));
        self.layout_note(&mut s);
        if !self.row.draw {
            return s;
        }
        if self.table_form() {
            self.colors(&mut s);
            return s;
        }
        let start = |c: &usize| if each == 2 && matches!(change, Change::Along(_)) { *c < c ^ mask } else { c & mask == 0 };
        let starts: Vec<usize> = (0..self.t.values.len()).filter(start).collect();
        match change {
            Change::Along(m) if m.count_ones() == 1 => self.edges(&mut s, &|a, b, _| a ^ b == mask && self.t.values[a], &|a, b, k| {
                let differs = a ^ b != mask || self.t.values[a];
                if a ^ b == mask {
                    format!("{} と {}: 値が{}", self.tuple(a), self.tuple(b), if differs { "変わる" } else { "変わらない" })
                } else {
                    format!("{} の向きの辺 {} と {}", self.var(k), self.tuple(a), self.tuple(b))
                }
            }),
            Change::Along(_) => {
                self.edges(&mut s, &|_, _, _| false, &|a, b, _| format!("{} と {}", self.tuple(a), self.tuple(b)));
                let lit: Vec<(usize, usize)> = starts.iter().filter(|c| self.t.values[**c]).map(|c| (*c, c ^ mask)).collect();
                self.segments(&mut s, Role::Main, &lit, &|a, b| format!("{} と {}: 値が変わる", self.tuple(a), self.tuple(b)));
            }
            Change::Group(_) => {
                self.edges(&mut s, &|_, _, _| false, &|a, b, _| format!("{} と {}", self.tuple(a), self.tuple(b)));
                if mask.count_ones() <= 3 {
                    self.faces(&mut s, &starts, mask);
                }
            }
        }
        self.vertices(&mut s, false);
        self.zoom(&mut s);
        s
    }

    /// 右辺が変数 k による `∂f/∂x = g`: 解が無い理由と、食い違う辺
    pub fn unsolvable(&self, k: usize, at: usize) -> Scene {
        let (x, other) = (self.var(k), at | bit(self.n(), k));
        let mut s = Scene::new(format!("解 {} はありません（右辺が {x} で変わるため）", self.name));
        s.note(format!("∂{0}/∂{x} は {x} = 0 と {x} = 1 の値の ⊕ なので、{x} によりません。右辺は {1} で {2}、{3} で {4} です", self.name, self.tuple(at), self.digit(at), self.tuple(other), self.digit(other)));
        self.layout_note(&mut s);
        if self.row.draw && !self.table_form() {
            self.edges(&mut s, &|_, _, _| false, &|a, b, _| format!("{} と {}", self.tuple(a), self.tuple(b)));
            let wrong: Vec<(usize, usize)> = edges(self.n()).into_iter().filter(|(a, b, j)| *j == k && self.t.values[*a] != self.t.values[*b]).map(|e| (e.0, e.1)).collect();
            self.segments(&mut s, Role::Warn, &wrong, &|a, b| format!("右辺が {} で {}、{} で {}", self.tuple(a), self.digit(a), self.tuple(b), self.digit(b)));
            self.vertices(&mut s, false);
        }
        s
    }

    /// 影響度と代数標準形
    fn numbers(&self, s: &mut Scene) {
        let n = self.n();
        let count: Vec<usize> = (0..n).map(|k| changes(n, &self.t.values, k)).collect();
        let list: Vec<String> = count.iter().enumerate().take(TERMS).map(|(k, c)| format!("{} {}", self.var(k), share_text(*c, n))).collect();
        let more = if n > TERMS { "・…" } else { "" };
        s.note(format!("影響度（反転で値が変わる割合）: {}{more}、合計 {}", list.join("・"), share_text(count.iter().sum(), n)));
        s.note(format!("代数標準形: {}", polynomial(self.t)));
    }

    /// 図の読み方
    fn layout_note(&self, s: &mut Scene) {
        let n = self.n();
        if self.table_form() {
            let half = n.div_ceil(2);
            let names = |r: std::ops::Range<usize>| r.map(|k| self.var(k)).collect::<Vec<_>>().join("");
            s.note(format!("横は {}、縦は {} を 2 進の数と見た番号。明るいマスが 1、暗いマスが 0", names(half..n), names(0..half)));
            return;
        }
        match n {
            3 if self.row.flat => s.note(format!("横が {}、縦が {}、右奥が {}（立方体を斜めから見た形）", self.var(0), self.var(1), self.var(2))),
            4 => s.note(format!("外の立方体が {0} = 0、内が {0} = 1", self.var(3))),
            5.. => s.note(format!("下から順に、1 の個数が 0, 1, …, {n} の段。線は 1 つの変数だけが違う組")),
            _ => {}
        }
    }

    /// 点を結ぶ線の層
    fn segments(&self, s: &mut Scene, role: Role, list: &[(usize, usize)], tag: &dyn Fn(usize, usize) -> String) {
        if list.is_empty() {
            return;
        }
        let points: Vec<P3> = list.iter().flat_map(|(a, b)| [self.floor(*a), self.floor(*b), BREAK]).collect();
        let mut l = Layer::new(role, &points);
        l.pieces = (0..list.len() as u32).map(|k| 3 * k).collect();
        l.tags = list.iter().map(|(a, b)| tag(*a, *b)).collect();
        s.line(l);
    }

    /// 立方体の辺。`on` なら光らせる
    fn edges(&self, s: &mut Scene, on: &dyn Fn(usize, usize, usize) -> bool, tag: &dyn Fn(usize, usize, usize) -> String) {
        let n = self.n();
        let (lit, plain): (Vec<_>, Vec<_>) = edges(n).into_iter().partition(|(a, b, k)| on(*a, *b, *k));
        // 差分の行は行の色で（2 つの向きの行を見分けられるように）、関数の行は目立つ色で
        let (dim, bright) = if self.change.is_some() { (Role::Faint, Role::Main) } else { (Role::Aux, Role::Result) };
        for (role, list) in [(dim, plain), (bright, lit)] {
            let list: Vec<(usize, usize)> = list.into_iter().map(|e| (e.0, e.1)).collect();
            self.segments(s, role, &list, &|a, b| tag(a, b, (0..n).find(|&k| a ^ b == bit(n, k)).unwrap_or(0)));
        }
        // 値を高さにした点から、床まで
        if self.raised() {
            let stems: Vec<P3> = (0..4).filter(|c| self.t.values[*c]).flat_map(|c| [self.floor(c), self.at(c), BREAK]).collect();
            if !stems.is_empty() {
                s.line(Layer::new(Role::Aux, &stems));
            }
        }
    }

    /// 変数の組 `mask` の面（3 つなら立体の 6 枚）
    fn faces(&self, s: &mut Scene, starts: &[usize], mask: usize) {
        let pairs: Vec<(usize, usize, usize)> = {
            // (足す頂点, 面の 2 つの向き)
            let m: Vec<usize> = members(self.n(), mask).into_iter().map(|k| bit(self.n(), k)).collect();
            match m.as_slice() {
                [a, b] => vec![(0, *a, *b)],
                [a, b, c] => vec![(0, *a, *b), (*c, *a, *b), (0, *a, *c), (*b, *a, *c), (0, *b, *c), (*a, *b, *c)],
                _ => return,
            }
        };
        let mut layer = Layer::new(Role::Main, &[]);
        for &c in starts.iter().filter(|c| self.t.values[**c]) {
            layer.pieces.push(layer.len() as u32);
            let corners: Vec<String> = subsets(mask).iter().map(|h| self.tuple(c | h)).collect();
            layer.tags.push(format!("角 {} の値の ⊕ は 1", corners.join("・")));
            for (add, a, b) in &pairs {
                let q = [0, *a, a | b, *b].map(|d| self.floor(c | add | d));
                layer.points.extend([q[0], q[1], q[2], q[0], q[2], q[3]].iter().flatten());
            }
        }
        if !layer.is_empty() {
            s.fill(layer);
        }
    }

    /// 頂点の印。`choose` なら、たたいた頂点を展開の点にする
    fn vertices(&self, s: &mut Scene, choose: bool) {
        let n = self.n();
        let all: Vec<P3> = (0..self.t.values.len()).map(|c| self.at(c)).collect();
        let mut base = Layer::new(Role::Faint, &all);
        base.pieces = (0..all.len() as u32).collect();
        base.tags = (0..all.len())
            .map(|c| match self.change {
                Some(_) => format!("{} での差分は {}", self.tuple(c), self.digit(c)),
                None => format!("{}{} = {}（感度 {}: 反転で値が変わる変数の数）", self.name, self.tuple(c), self.digit(c), sensitivity(n, &self.t.values, c)),
            })
            .collect();
        if choose {
            base.pick = "cubeat".into();
        }
        s.point(base);
        // 差分の行は、線・面が値を表す（関数の行と重ねて見られるように、大きな印は置かない）
        if n <= 2 || self.change.is_none() {
            for (role, value) in [(Role::Closed, true), (Role::Open, false)] {
                let at: Vec<P3> = (0..all.len()).filter(|c| self.t.values[*c] == value).map(|c| all[c]).collect();
                if !at.is_empty() {
                    s.point(Layer::new(role, &at));
                }
            }
        }
        // 2 変数までは値、3・4 変数は 0・1 の並び（引いて見て、字が重なる間は出さない）
        let wide = self.row.view[1] - self.row.view[0];
        if n <= 2 || self.change.is_none() && (n == 3 && wide <= 8.0 || n == 4 && wide <= 6.0) {
            let text = |c: usize| if n <= 2 { self.digit(c).to_string() } else { format!("{c:0n$b}") };
            // 4 変数は外の立方体だけ（狭い画面で、内の角の字が重なる。たたけば札で分かる）
            s.labels = (0..all.len()).filter(|c| n < 4 || c & 1 == 0).map(|c| Label { at: all[c], text: text(c), role: Role::Main }).collect();
        }
    }

    /// 図が画面の 1/4 より小さければ、合わせて拡大するボタン
    fn zoom(&self, s: &mut Scene) {
        let all: Vec<P3> = (0..self.t.values.len()).map(|c| self.at(c)).collect();
        let side = |k: usize| all.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
        let ends = [side(0), side(1), side(2)];
        let half = ends.iter().map(|(a, b)| (b - a) / 2.0).fold(0.0, f64::max);
        if half > 0.0 && self.row.view[1] - self.row.view[0] > 8.0 * half {
            let c = ends.map(|(a, b)| (a + b) / 2.0);
            s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([c[0], c[1], c[2], 1.4 * half]) });
        }
    }

    /// 感度: 値が変わる向きの数だけ大きい、うすい丸（3D は八面体）
    fn sensitivities(&self, s: &mut Scene) {
        let n = self.n();
        let mut l = Layer::new(Role::Main, &[]).tone(1).named("感度（反転で値が変わる変数の数）");
        let unit = self.gap() * 0.3 / n as f64;
        for c in 0..self.t.values.len() {
            let v = sensitivity(n, &self.t.values, c);
            if v == 0 {
                continue;
            }
            let (p, r) = (self.at(c), unit * v as f64);
            l.pieces.push(l.len() as u32);
            l.tags.push(format!("{} の感度 {v}", self.tuple(c)));
            let on = |d: [f64; 3]| [p[0] + r * d[0], p[1] + r * d[1], p[2] + r * d[2]];
            if self.row.flat {
                let spot = |k: usize| {
                    let a = k as f64 * std::f64::consts::TAU / 24.0;
                    on([a.cos(), a.sin(), 0.0])
                };
                (0..24).for_each(|k| l.points.extend([p, spot(k), spot(k + 1)].iter().flatten()));
            } else {
                for i in 0..8 {
                    let sign = |b: usize| if i >> b & 1 == 1 { -1.0 } else { 1.0 };
                    l.points.extend([on([sign(0), 0.0, 0.0]), on([0.0, sign(1), 0.0]), on([0.0, 0.0, sign(2)])].iter().flatten());
                }
            }
        }
        if !l.is_empty() {
            s.fill(l);
        }
    }

    /// 色の表: 縦が前の半分の変数、横が後ろの半分の変数
    fn colors(&self, s: &mut Scene) {
        let n = self.n();
        let (h, w) = (1usize << n.div_ceil(2), 1usize << (n / 2));
        // 1 マスに入れる組
        let (bh, bw) = ((h / SIDE).max(1), (w / SIDE).max(1));
        let (rows, cols) = (h / bh, w / bw);
        let size = n.max(2) as f64;
        let mut raster = Raster::new(RasterKind::Value, [0.0, size, 0.0, size], cols, rows, 1);
        for j in 0..rows {
            for i in 0..cols {
                let ones = (0..bh * bw).filter(|c| self.t.values[(j * bh + c / bw) * w + i * bw + c % bw]).count();
                raster.data[j * cols + i] = ones as f32 / (bh * bw) as f32;
            }
        }
        if bh * bw > 1 {
            s.note(format!("1 マスは {} 個の組の、値が 1 の割合", bh * bw));
        }
        s.cell_style.range = Some((0.0, 1.0));
        let index = (bh * bw == 1).then_some(CellIndex { first: [0, 0], right: [1, 0], up: [0, 1] });
        s.cells = Some(Cells { raster, numbers: bh * bw == 1, texts: Vec::new(), index });
    }

    /// 点を選んだ展開 f(a⊕h) = ⊕_S D_S f(a) ∏ h_i と、h を 1 つずつ入れる ▶
    fn expansion(&self, s: &mut Scene) {
        let n = self.n();
        let all = self.t.values.len();
        let code = |key: &str, default: usize| (self.row.settings.number(key, default as f64).max(0.0) as usize).min(all - 1);
        let (a, to) = (code("cubeat", 0), code("cubeto", all - 1));
        let c = expansion(&self.t.values, a);
        let h = |k: usize| format!("h{}", (k + 1).to_string().chars().filter_map(|d| char::from_u32('₀' as u32 + d.to_digit(10)?)).collect::<String>());
        s.notes.insert(0, format!("{0}({1} ⊕ h) = {2}（{1} の頂点での展開。係数は、そこでの微分の値）", self.name, self.tuple(a), sum_text(&monomials(n, &c), &h)));
        let steps = members(n, to);
        let mut path = vec![a];
        let mut texts = vec![format!("{}{} = {}", self.name, self.tuple(a), self.digit(a))];
        let mut now = 0;
        for &k in &steps {
            let b = bit(n, k);
            // h_k を 1 にして増える項
            let mut new: Vec<Vec<usize>> = subsets(now).into_iter().map(|r| r | b).filter(|r| c[*r]).map(|r| members(n, r)).collect();
            new.sort_by(|p, q| p.len().cmp(&q.len()).then_with(|| p.cmp(q)));
            let before = self.digit(a ^ now);
            now |= b;
            let added = if new.is_empty() { "増える項は無い".into() } else { format!("増える項 {}", sum_text(&new, &h)) };
            texts.push(format!("{} = 1: {added}。{before} ⊕ {} = {}", h(k), new.len() % 2, self.digit(a ^ now)));
            path.push(a ^ now);
        }
        let points: Vec<P3> = path.iter().map(|c| self.at(*c)).collect();
        let line = s.line(Layer::new(Role::Result, &points));
        let dot = s.point(Layer::new(Role::Result, &points[points.len() - 1..]));
        let count = path.len();
        s.frames = Some(Frames {
            name: "h の数".into(),
            times: (0..count).map(|k| k as f64).collect(),
            at: count - 1,
            tracks: vec![
                Track { target: Target::Lines(line), part: Part::Shown, data: (0..count).flat_map(|k| [0.0, k as f64 + 1.0]).collect() },
                Track { target: Target::Points(dot), part: Part::All, data: points.iter().flatten().copied().collect() },
            ],
            texts,
        });
        if a != 0 {
            s.actions.push(Action { label: "展開の点を (0, …, 0) に戻す".into(), what: Act::Set("cubeat".into(), "0".into()) });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table(bits: &str, vars: &[&str]) -> Table {
        Table { vars: vars.iter().map(|v| v.to_string()).collect(), values: bits.chars().map(|c| c == '1').collect() }
    }

    #[test]
    fn polynomials() {
        assert_eq!(polynomial(&table("01011101", &["x", "y", "z"])), "x ⊕ z ⊕ xy ⊕ xz ⊕ xyz");
        assert_eq!(polynomial(&table("0000", &["x", "y"])), "0");
        assert_eq!(polynomial(&table("1101", &["p", "q"])), "1 ⊕ p ⊕ pq");
        assert_eq!(polynomial_latex(&table("0111", &["x", "y"])), "x\\oplus y\\oplus x\\land y");
        // 演算の無い式は、⊕0 で 0・1 の関数のままにする
        assert_eq!(polynomial_latex(&table("0011", &["x", "y"])), "x\\oplus0");
        assert_eq!(polynomial_latex(&table("1111", &["x", "y"])), "1\\oplus0");
        assert_eq!(polynomial_latex(&table("0000", &["x", "y"])), "0\\oplus0");
    }
}
