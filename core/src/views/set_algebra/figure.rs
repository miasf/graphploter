//! 代数の元を点、順序 $a\land b=a$ を下から上への線にした図（ハッセ図）の部品。1 つか、横（縦長の画面なら縦）に 2 つ並べる。
//!
//! - 並べ方は `diagram.rs` の `covers`・`hasse_places`、置く枠は集合の集合の図（`set_of_sets/draw.rs` の `Place`）と同じ
//! - 塗る元は番号の集まりで渡す（[`Panel::marks`]）。色だけで分けない: 塗る元は ●、ほかは ○
//! - 札は、段ごとに、隣の点との間に入るときだけ書く（入らなければ、点を押すと出る）

use fieldnum::finite_algebra::Finite;

use super::set_of_sets::Place;
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};

/// 札の 1 文字の幅 [画素]（全角は 2 文字ぶん）
const LETTER: f64 = 8.0;
/// 題を、いちばん上の元から離す長さ [画素]
const ABOVE: f64 = 22.0;
/// 線と点を 1 つずつ描く元の数（これより多ければ、線が重なって読めない）
pub(super) const MOST: usize = 300;

/// 1 つの代数の図
pub(super) struct Panel {
    /// 元の場所（平面の座標）
    pub plane: Vec<[f64; 2]>,
    pub at: Vec<P3>,
    pub texts: Vec<String>,
    levels: Vec<usize>,
    covers: Vec<(usize, usize)>,
}

/// 札の幅 [画素]
fn width(text: &str) -> f64 {
    text.chars().map(|c| if c.is_ascii() || "∅¬∧∨⊕∩∪".contains(c) { LETTER } else { 1.6 * LETTER }).sum::<f64>() + 10.0
}

/// 順序の段（下からの、いちばん長い鎖の長さ）と、間に元の無い組。順序にならなければ、破れた律の名前
fn order(f: &Finite) -> Result<(Vec<usize>, Vec<(usize, usize)>), &'static str> {
    let below = |a: usize, b: usize| f.le(a as u32, b as u32);
    if let Some(law) = crate::diagram::partial_order_failure(f.n, &below) {
        return Err(law);
    }
    let covers = crate::diagram::covers(f.n, &below);
    let mut levels = vec![0usize; f.n];
    // 下にある元の少ない順に見れば、下の段は先に決まっている
    let mut by: Vec<usize> = (0..f.n).collect();
    let count: Vec<usize> = (0..f.n).map(|b| (0..f.n).filter(|a| below(*a, b)).count()).collect();
    by.sort_by_key(|b| count[*b]);
    let mut under = vec![Vec::new(); f.n];
    covers.iter().for_each(|(a, b)| under[*b].push(*a));
    for b in by {
        levels[b] = under[b].iter().map(|a| levels[*a] + 1).max().unwrap_or(0);
    }
    Ok((levels, covers))
}

impl Panel {
    /// 代数 `f` を枠 `frame`（[横の最小, 最大, 縦の最小, 最大]）に置く
    pub fn new(place: &Place, f: &Finite, texts: Vec<String>, frame: [f64; 4]) -> Result<Panel, String> {
        if f.n > MOST {
            return Err(format!("元が {} 個あるので、図に描けません（{MOST} 個まで）", f.n));
        }
        let (levels, covers) = order(f).map_err(|law| format!("a ∧ b = a で決めた順序が{law}をみたさないので、図に描けません"))?;
        let plane = crate::diagram::hasse_places(f.n, &covers, &levels, frame);
        let at = plane.iter().map(|p| place.at(*p)).collect();
        Ok(Panel { plane, at, texts, levels, covers })
    }

    /// 順序の無い構造（群など）: 上から時計回りに、円に並べる
    pub fn round(place: &Place, texts: Vec<String>, frame: [f64; 4]) -> Panel {
        let n = texts.len();
        let middle = [(frame[0] + frame[1]) / 2.0, (frame[2] + frame[3]) / 2.0];
        let r = 0.33 * (frame[1] - frame[0]).min(frame[3] - frame[2]);
        let plane: Vec<[f64; 2]> = (0..n)
            .map(|k| {
                let (s, c) = (std::f64::consts::TAU * k as f64 / n.max(1) as f64).sin_cos();
                [middle[0] + r * s, middle[1] + r * c]
            })
            .collect();
        // 札は、どの点も別の段として、全部書く
        Panel { at: plane.iter().map(|p| place.at(*p)).collect(), plane, texts, levels: (0..n).collect(), covers: Vec::new() }
    }

    /// 順序の線
    pub fn lines(&self, s: &mut Scene) {
        if !self.covers.is_empty() {
            let points: Vec<P3> = self.covers.iter().flat_map(|(a, b)| [self.at[*a], self.at[*b], BREAK]).collect();
            s.line(Layer::new(Role::Aux, &points));
        }
    }

    /// 元の点。`look` は（● か, 色の番号）。どの層も全部の元の点を持ち（ほかの層の点は値なし）、たたいた点の番号が元の番号になる。
    /// 返すのは層の番号
    pub fn marks(&self, s: &mut Scene, look: &dyn Fn(usize) -> (bool, u8), tags: &[String], pick: &str) -> Vec<usize> {
        let n = self.at.len();
        let mut kinds: Vec<(bool, u8)> = (0..n).map(look).collect();
        kinds.sort_unstable();
        kinds.dedup();
        let one = |kind: (bool, u8)| {
            let points: Vec<P3> = (0..n).map(|k| if look(k) == kind { self.at[k] } else { BREAK }).collect();
            Layer { pieces: (0..n as u32).collect(), tags: tags.to_vec(), pick: pick.into(), ..Layer::new(if kind.0 { Role::Closed } else { Role::Open }, &points).tone(kind.1) }
        };
        kinds.into_iter().map(|k| s.point(one(k))).collect()
    }

    /// 元の名前（段ごとに、入るときだけ）。1 つでも省いたら真
    pub fn labels(&self, place: &Place, s: &mut Scene, also: &dyn Fn(usize) -> bool) -> bool {
        let mut hidden = false;
        for l in 0..=self.levels.iter().copied().max().unwrap_or(0) {
            let mut of: Vec<usize> = (0..self.at.len()).filter(|k| self.levels[*k] == l).collect();
            of.sort_by(|a, b| self.plane[*a][0].total_cmp(&self.plane[*b][0]));
            let gap = of.windows(2).map(|w| self.plane[w[1]][0] - self.plane[w[0]][0]).fold(f64::INFINITY, f64::min);
            let longest = of.iter().map(|k| width(&self.texts[*k])).fold(0.0, f64::max);
            let fits = longest <= gap / place.px;
            hidden |= !fits;
            for k in of.into_iter().filter(|k| fits || also(*k)) {
                s.labels.push(Label { at: self.at[k], text: self.texts[k].clone(), role: Role::Main });
            }
        }
        hidden
    }

    /// 図の題（代数の名前）: いちばん上の元の札の、すぐ上
    pub fn title(&self, place: &Place, s: &mut Scene, text: &str) {
        if let Some(top) = self.plane.iter().max_by(|a, b| a[1].total_cmp(&b[1])) {
            s.labels.push(Label { at: place.at([top[0], top[1] + ABOVE * place.px]), text: text.into(), role: Role::Aux });
        }
    }
}

/// 縦長の枠か
pub(super) fn tall([a, b, c, d]: [f64; 4]) -> bool {
    d - c > 1.3 * (b - a)
}

/// 図 2 つの枠: 横に並べるか、縦長の画面なら縦に（左・上が 1 つ目）
pub(super) fn halves(frame: [f64; 4]) -> [[f64; 4]; 2] {
    let [a, b, c, d] = frame;
    if tall(frame) {
        // 縦長の画面は、上の端に押しボタンが重なる
        let d = d - 0.17 * (d - c);
        let m = (c + d) / 2.0;
        // 少し横へずらす（上の図の縦の線と、下の図へ行く矢印が重ならないように）
        let shift = 0.12 * (b - a);
        return [[a, b - shift, m, d], [a + shift, b, c, m]];
    }
    let m = (a + b) / 2.0;
    [[a, m, c, d], [m, b, c, d]]
}

pub(super) const HIDDEN: &str = "ラベルが重なる所は、名前を省いています（点を押すか、拡大すると表示します）";
