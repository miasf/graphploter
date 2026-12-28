//! 4 次元から上の平行四辺形・平行六面体を、その空間の中の図のまま描く: 張る形・座標ごとの影の向きつきの大きさの棒・選んだ 1 枚の影。
//!
//! - 形も影も、軸と同じ変換（[`crate::equation::Space::view`]。世界の回転と透視）で写す。棒は図の中の表なので、画面に固定する
//! - 塗った棒は、元の座標の成分。世界を回しても変えない。枠の棒は、見る向きに回した座標で読んだ成分（回した点から計算し直した小行列式）で、
//!   2 乗の和はどちらも同じ
//! - 画面に写った四角の大きさは、本当の面積と分けて書く

use super::board::{factor, hold, number, role_of, signed, Board};
use super::{area_text, name_of, PICK};
use crate::areas::blade::chosen;
use crate::areas::chart::{self, Chart, Column, WRITTEN};
use crate::exterior::picture::Block;
use crate::mesh::View;
use crate::scene::{Arrow, Knob, Label, Layer, Role, Scene, BREAK, P3};

/// ⚙ に渡す、影の名前の並びの鍵
const KEYS: &str = "extkeys";

/// 画面に写す道具
struct Lens<'a, 'b> {
    board: &'a Board<'a, 'b>,
    view: View,
    dims: usize,
}

impl Lens<'_, '_> {
    /// n 次元の点の像（表示の次元より先の成分は落ちる）
    fn at(&self, p: &[f64]) -> P3 {
        let own: Vec<f64> = (0..self.dims).map(|k| p.get(k).copied().unwrap_or(0.0)).collect();
        let mut q = self.view.apply(&own);
        if self.board.row.flat {
            q[2] = 0.0;
        }
        q
    }

    fn runs(&self, role: Role, runs: &[Vec<Vec<f64>>]) -> Layer {
        Layer::new(role, &runs.iter().flat_map(|r| r.iter().map(|p| self.at(p)).chain([BREAK])).collect::<Vec<_>>())
    }

    fn faces(&self, role: Role, faces: &[[Vec<f64>; 4]]) -> Layer {
        Layer::new(role, &faces.iter().flat_map(|c| [&c[0], &c[1], &c[2], &c[0], &c[2], &c[3]]).map(|p| self.at(p)).collect::<Vec<_>>())
    }
}

/// 張る形の角: `set` の番目のビットが立っているベクトルの和
fn corner(arms: &[Vec<f64>], set: usize) -> Vec<f64> {
    (0..arms[0].len()).map(|c| arms.iter().enumerate().filter(|(k, _)| set >> k & 1 == 1).map(|(_, a)| a[c]).sum()).collect()
}

/// 張る形の、面（4 点ずつ）と辺
type Shape = (Vec<[Vec<f64>; 4]>, Vec<Vec<Vec<f64>>>);

fn shape(arms: &[Vec<f64>]) -> Shape {
    let k = arms.len();
    let without = |used: usize| (0..1usize << k).filter(move |s| s & used == 0);
    let (mut faces, mut edges) = (Vec::new(), Vec::new());
    for i in 0..k {
        edges.extend(without(1 << i).map(|s| vec![corner(arms, s), corner(arms, s | 1 << i)]));
        for j in i + 1..k {
            let (p, q) = (1 << i, 1 << j);
            faces.extend(without(p | q).map(|s| [corner(arms, s), corner(arms, s | p), corner(arms, s | p | q), corner(arms, s | q)]));
        }
    }
    (faces, edges)
}

/// 番号の組 `key` の座標だけを残した点（座標面への影）
fn dropped(p: &[f64], key: &[usize]) -> Vec<f64> {
    p.iter().enumerate().map(|(k, x)| if key.contains(&k) { *x } else { 0.0 }).collect()
}

/// ベクトルを並べた行列の、行 `key` の小行列式
fn minor(arms: &[Vec<f64>], key: &[usize]) -> f64 {
    let k = key.len();
    let mut m: Vec<Vec<f64>> = arms.iter().map(|a| key.iter().map(|i| a.get(*i).copied().unwrap_or(0.0)).collect()).collect();
    let mut out = 1.0;
    for c in 0..k {
        let p = (c..k).max_by(|a, b| m[*a][c].abs().total_cmp(&m[*b][c].abs())).unwrap_or(c);
        if m[p][c] == 0.0 {
            return 0.0;
        }
        if p != c {
            m.swap(p, c);
            out = -out;
        }
        out *= m[c][c];
        for r in c + 1..k {
            let by = m[r][c] / m[c][c];
            let own = m[c].clone();
            m[r].iter_mut().zip(own).for_each(|(x, y)| *x -= by * y);
        }
    }
    out
}

/// 回転 `turn` の後の成分: 回した点から計算し直した小行列式
pub(super) fn turned(arms: &[Vec<f64>], turn: &[Vec<f64>], keys: &[Vec<usize>]) -> Vec<f64> {
    let moved: Vec<Vec<f64>> = arms.iter().map(|a| turn.iter().map(|r| r.iter().zip(a).map(|(x, y)| x * y).sum()).collect()).collect();
    keys.iter().map(|k| minor(&moved, k)).collect()
}

/// 成分 `own`（全部の組の、辞書の順）を、回転の k 次の小行列式で直接動かしたもの（$\Lambda^kR$）。因子の無い元にも使える
pub(super) fn carried(own: &[f64], turn: &[Vec<f64>], k: usize) -> Vec<f64> {
    let all = chosen(turn.len(), k);
    all.iter().map(|to| all.iter().zip(own).map(|(from, x)| x * minor(&to.iter().map(|i| from.iter().map(|j| turn[*i][*j]).collect()).collect::<Vec<_>>(), &(0..k).collect::<Vec<_>>())).sum()).collect()
}

pub(super) fn draw(board: &Board, b: &Block, out: &mut Scene) {
    let row = board.row;
    let count = b.coefs.len();
    let picked = (row.settings.number(PICK, 0.0).max(0.0) as usize).min(count.saturating_sub(1));
    let lens = Lens { board, view: row.space.view(0.0), dims: row.space.dims };
    crate::mesh::note_placed(&lens.view);
    out.knobs.push(Knob { key: KEYS, name: b.coefs.iter().map(|c| name_of(&c.0)).collect::<Vec<_>>().join(","), value: picked as f64, slider: None });
    let arms: Vec<Vec<f64>> = b.arms.iter().map(|a| a.parts.iter().map(|p| p.value).collect()).collect();
    let simple = arms.len() == b.k;
    let (key, top) = &b.coefs[picked];
    let (what, thing) = if b.k == 2 { ("面積", "平行四辺形") } else { ("体積", "平行六面体") };
    let size = area_text(board, b);
    if simple {
        figure(&lens, b, &arms, (key, top.value), (what, &size), out);
    }
    bars(&lens, b, (&arms, simple), picked, (what, &size), out);
    // 説明の行の数は、値や見る向きが変わっても同じ
    let squares: Vec<String> = b.coefs.iter().map(|(_, x)| format!("{}²", factor(x))).collect();
    let sum = if count <= WRITTEN { format!("影の 2 乗の和 {}", squares.join(" + ")) } else { format!("{count} 枚の影の 2 乗の和") };
    if simple {
        out.note(format!("{thing}の本当の{what}は {size}。{sum} = {what}²"));
    } else {
        match &b.mixed {
            Some((relation, value)) => out.note(format!("1 つの{thing}には戻せない: {relation} = {value}（戻せる元では 0）。{sum} の平方根は {size}")),
            None => out.note(format!("1 つの{thing}に戻せるかは、今の値では決められません。{sum} の平方根は {size}")),
        }
    }
    out.note(format!("選んだ影 {}（棒をたたくと選べる）: {} 番目の成分だけを使う。向きつきの大きさは {}", name_of(key), key.iter().map(|k| (k + 1).to_string()).collect::<Vec<_>>().join("・"), signed(top)));
    if row.space.dims < b.n {
        out.note(format!("図は {} 番目までの座標だけの形。次元を {} にすると、{} 次元の中で回せる", row.space.dims, b.n, b.n));
    }
}

/// 張る形と、選んだ座標面への影
fn figure(lens: &Lens, b: &Block, arms: &[Vec<f64>], (key, value): (&[usize], f64), (what, size): (&str, &str), out: &mut Scene) {
    let (faces, edges) = shape(arms);
    let down: Vec<Vec<f64>> = arms.iter().map(|a| dropped(a, key)).collect();
    let (low, rims) = shape(&down);
    let thing = if b.k == 2 { "平行四辺形" } else { "平行六面体" };
    out.fill(lens.faces(Role::Result, &faces).named(&format!("張る{thing}（{what} {size}）")));
    out.line(lens.runs(Role::Result, &edges));
    // 正と負の層をいつも両方置く（つぶれても裏返っても、凡例の行が変わらない）
    let zero = [vec![0.0; b.n], vec![0.0; b.n], vec![0.0; b.n], vec![0.0; b.n]];
    for (role, sign, name) in [(Role::Main, 1.0, "選んだ座標面への影（正の向き）"), (Role::Warn, -1.0, "選んだ座標面への影（負の向き）")] {
        let own: Vec<[Vec<f64>; 4]> = low.iter().map(|f| if value * sign > 0.0 { f.clone() } else { zero.clone() }).collect();
        out.fill(lens.faces(role, &own).named(name));
    }
    out.line(lens.runs(role_of(value), &rims));
    let drops: Vec<Vec<Vec<f64>>> = (1..1usize << arms.len()).map(|s| corner(arms, s)).map(|p| { let q = dropped(&p, key); vec![p, q] }).collect();
    out.line(lens.runs(Role::Aux, &drops).named("影へ落とす線"));
    let zero = lens.at(&vec![0.0; b.n]);
    for (a, own) in b.arms.iter().zip(arms) {
        let tip = lens.at(own);
        out.arrows.push(Arrow { role: Role::Main, tone: 0, from: zero, to: tip, tag: a.name.clone() });
        // 画面の軸が元の座標軸そのもの（回していない・透視なし）なら、矢先をつかめる
        let plain = lens.view.hidden.is_empty();
        let axes = lens.view.rows.each_ref().map(|(c, r)| {
            let on: Vec<usize> = (0..r.len()).filter(|k| r[*k].abs() > 1e-12).collect();
            (plain && *c == 0.0 && on.len() == 1 && r[on[0]] == 1.0 && on[0] < b.n).then(|| (on[0], 1.0))
        });
        let axes = [axes[0], axes[1], axes[2].filter(|_| !lens.board.row.flat)];
        if let Some(mut h) = b.written.then(|| hold(lens.board, a, [0.0; 3], axes)).flatten() {
            h.at = tip;
            out.handles.push(h);
        }
    }
    let far: Vec<f64> = corner(arms, (1 << arms.len()) - 1);
    out.labels.push(Label { at: lens.at(&far), text: format!("本当の{what} {size}"), role: Role::Result });
    let middle: Vec<f64> = corner(&down, (1 << arms.len()) - 1).iter().map(|x| 0.5 * x).collect();
    out.labels.push(Label { at: lens.at(&middle), text: format!("{} への影 {}", name_of(key), number(value)), role: role_of(value) });
    if b.k == 2 {
        // 写った四角の面積（3D では 3 次元の図の中の面積）。本当の面積と混ぜない
        let c = [0, 1, 3, 2].map(|s| lens.at(&corner(arms, s)));
        let half = |p: P3, q: P3, r: P3| {
            let (u, v) = (super::board::sub(q, p), super::board::sub(r, p));
            0.5 * (super::board::dot(u, u) * super::board::dot(v, v) - super::board::dot(u, v).powi(2)).max(0.0).sqrt()
        };
        let seen = half(c[0], c[1], c[2]) + half(c[0], c[2], c[3]);
        let text = if seen.is_finite() { format!("約 {}", crate::limit::number_text((seen * 1e3).round() / 1e3)) } else { "（視点の後ろに入る）".into() };
        out.note(format!("図に写った四角の大きさは {text} で、見る向きで変わる。本当の面積は、どこから見ても {size}"));
    }
}

/// 成分の棒と、大きさの棒
fn bars(lens: &Lens, b: &Block, (arms, simple): (&[Vec<f64>], bool), picked: usize, (what, size): (&str, &str), out: &mut Scene) {
    let row = lens.board.row;
    let own: Vec<f64> = b.coefs.iter().map(|c| c.1.value).collect();
    // 見る向きに回した座標での成分。全部の座標が並んでいないとき（出てくる座標だけの表）・表示の次元が足りないときは、元のまま
    let turn = row.space.turn().filter(|m| m.len() == b.n && b.axes.len() == b.n);
    let keys: Vec<Vec<usize>> = b.coefs.iter().map(|c| c.0.clone()).collect();
    let seen = match &turn {
        Some(m) if simple => turned(arms, m, &keys),
        Some(m) => carried(&own, m, b.k),
        None => own.clone(),
    };
    let columns: Vec<Column> = b.coefs.iter().zip(&seen).map(|((key, c), v)| Column { name: name_of(key), text: signed(c), value: c.value, outline: Some(*v) }).collect();
    let total = own.iter().map(|x| x * x).sum::<f64>().sqrt();
    let chart = Chart { columns: &columns, total: (what, size, total), picked, pick: PICK, keep: "extb", signed: true, names: ["成分（正）", "成分（負）", "見る向きに回した座標での成分"] };
    chart::draw(row, &chart, out);
    let written = |v: f64| crate::limit::number_text((v * 1e3).round() / 1e3);
    let list = if keys.len() <= WRITTEN { format!("（{}）", seen.iter().map(|v| written(*v)).collect::<Vec<_>>().join(", ")) } else { String::new() };
    let after = seen.iter().map(|x| x * x).sum::<f64>();
    out.note(format!("枠の棒は、見る向きに回した座標で読んだ成分{list}。2 乗の和は {} のまま。塗った棒は元の成分で、回しても変わらない", written(after)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 番号 i, j の平面の回転を順に掛けた行列
    fn rotation(n: usize, turns: &[(usize, usize, f64)]) -> Vec<Vec<f64>> {
        let mut m: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect();
        for (i, j, a) in turns {
            let (p, q) = (m[*i].clone(), m[*j].clone());
            m[*i] = p.iter().zip(&q).map(|(x, y)| a.cos() * x - a.sin() * y).collect();
            m[*j] = p.iter().zip(&q).map(|(x, y)| a.sin() * x + a.cos() * y).collect();
        }
        m
    }

    /// 回した点から計算し直した成分と、回転の小行列式で直接動かした成分が同じ。2 乗の和は変わらない
    #[test]
    fn two_ways_to_turn_the_components() {
        let cases: [(Vec<Vec<f64>>, usize); 3] = [
            (vec![vec![1.0, 2.0, 0.0, 1.0], vec![0.0, 1.0, 1.0, -1.0]], 4),
            (vec![vec![3.0, -1.0, 0.5, 2.0, 1.0], vec![0.0, 1.0, 4.0, -1.0, 2.0]], 5),
            (vec![vec![1.0, 0.0, 2.0, 0.0, 1.0], vec![0.0, 1.0, 1.0, 1.0, 0.0], vec![1.0, 1.0, 0.0, 0.0, 2.0]], 5),
        ];
        for (arms, n) in cases {
            let (k, keys) = (arms.len(), chosen(n, arms.len()));
            let own: Vec<f64> = keys.iter().map(|i| minor(&arms, i)).collect();
            let square = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>();
            for turns in [vec![(0, 3, 0.7)], vec![(0, 1, 1.1), (2, 3, -0.4), (1, 3, 2.0)], vec![(0, n - 1, 3.0), (1, 2, 0.2)]] {
                let r = rotation(n, &turns);
                let (a, b) = (turned(&arms, &r, &keys), carried(&own, &r, k));
                assert!(a.iter().zip(&b).all(|(x, y)| (x - y).abs() < 1e-12 * square(&own)), "{turns:?}: {a:?} / {b:?}");
                assert!((square(&a) - square(&own)).abs() < 1e-12 * square(&own));
            }
        }
    }

    /// 5 次元の 3 本は 6 枚の面と 12 本の辺
    #[test]
    fn shapes() {
        let e = |k: usize| (0..5).map(|j| f64::from(u8::from(j == k))).collect::<Vec<f64>>();
        let (faces, edges) = shape(&[e(0), e(1), e(4)]);
        assert_eq!((faces.len(), edges.len()), (6, 12));
        let (faces, edges) = shape(&[e(0), e(1)]);
        assert_eq!((faces.len(), edges.len()), (1, 4));
        assert_eq!(dropped(&[1.0, 2.0, 3.0, 4.0], &[1, 3]), [0.0, 2.0, 0.0, 4.0]);
    }
}
