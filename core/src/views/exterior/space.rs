//! 空間の中の図: 2 本の平行四辺形の 3 枚の壁への影、3 本の平行六面体と「残りの 2 本の平面」からの高さ

use super::board::{add, by, dot, factor, norm, number, role_of, round_up, signed, Board, Stages, V, ZERO};
use super::{area_text, grab, name_of, vector, Look, PICK};
use crate::exterior::picture::{below, Block};
use crate::scene::{Role, Scene, Target};
use crate::views::unfold;

/// 壁までの距離の設定の鍵
const WALL: &str = "extwall";

/// 平行四辺形の角（0・u・u+v・v）
fn corners(u: V, v: V) -> [V; 4] {
    [ZERO, u, add(u, v), v]
}

/// 角を、番号の組 `key` の座標平面に平行な壁へ落とす。壁は、始めの向きから見て奥の 3 枚
fn onto(p: V, key: &[usize], far: f64) -> V {
    let mut out = p;
    for m in (0..3).filter(|m| !key.contains(m)) {
        out[m] = if m == 1 { far } else { -far };
    }
    out
}

/// 2 本の平行四辺形と、3 枚の壁への影
pub(super) fn shadows(board: &Board, b: &Block, out: &mut Scene) {
    let (u, v) = (vector(&b.arms[0]), vector(&b.arms[1]));
    let c = corners(u, v);
    let area = area_text(board, b);
    if board.row.flat {
        // 2D の表示は、床への影をちょうど上から見たもの
        let (key, own) = &b.coefs[0];
        board.sided(out, &[(c, own.value)], ["床への射影（正の向き）", "床への射影（負の向き）"], None);
        out.line(board.line(role_of(own.value), &[vec![c[0], c[1], c[2], c[3], c[0]]]));
        arms(board, b, out);
        board.turn(out, role_of(own.value), ZERO, [u[0], u[1], 0.0], [v[0], v[1], 0.0]);
        out.labels.push(board.label(Role::Result, by(c[2], 0.5), format!("{} {}", signed(own), name_of(key))));
        out.note(format!("上から見た図（床への射影）。3D の表示にすると、もとの平行四辺形（面積 {area}）と 3 枚の壁への射影が見える"));
        return;
    }
    let most = c.iter().flatten().fold(0.0, |a: f64, x| a.max(x.abs()));
    // 表示範囲の箱の中に収める（外に出ると、切り取られて見えない）
    let inside = board.row.view.iter().fold(f64::INFINITY, |a, x| a.min(x.abs()));
    let far = board.kept(out, WALL, round_up(1.3 * most).min(0.96 * inside)).abs().max(1e-6);
    let picked = (board.row.settings.number(PICK, 0.0).max(0.0) as usize).min(2);
    out.fill(board.quads(Role::Result, &[c]).named("もとの平行四辺形"));
    out.line(board.line(Role::Result, &[vec![c[0], c[1], c[2], c[3], c[0]]]));
    let walls: Vec<([V; 4], f64)> = b.coefs.iter().map(|(key, x)| (c.map(|p| onto(p, key, far)), x.value)).collect();
    board.sided(out, &walls, ["壁への射影（正の向き）", "壁への射影（負の向き）"], Some(PICK));
    for ((key, x), (w, _)) in b.coefs.iter().zip(&walls) {
        let role = role_of(x.value);
        out.line(board.line(role, &[vec![w[0], w[1], w[2], w[3], w[0]]]));
        let flat = |p: V| { let mut q = ZERO; key.iter().for_each(|m| q[*m] = p[*m]); q };
        board.turn(out, role, w[0], flat(u), flat(v));
        let low = by(add(w[1], w[3]), 0.5);
        out.labels.push(board.label(Role::Main, low, format!("{} {}", signed(x), name_of(key))));
    }
    // 選んだ射影へ下ろす垂線
    let drop: Vec<Vec<V>> = c.iter().zip(&walls[picked].0).map(|(p, q)| vec![*p, *q]).collect();
    out.line(board.line(Role::Aux, &drop).named("選んだ射影へ下ろす垂線"));
    // 壁の枠
    let frame = |key: &[usize]| {
        let (i, j) = (key[0], key[1]);
        let at = |a: f64, b: f64| { let mut p = ZERO; p[i] = a * far; p[j] = b * far; onto(p, key, far) };
        vec![at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0), at(-1.0, -1.0)]
    };
    out.line(board.line(Role::Faint, &b.coefs.iter().map(|(k, _)| frame(k)).collect::<Vec<_>>()));
    arms(board, b, out);
    board.turn(out, Role::Result, ZERO, u, v);
    out.labels.push(board.label(Role::Result, by(c[2], 0.5), format!("面積 {area}")));
    // ▶: もとの平行四辺形を、壁へ 1 枚ずつ落とす
    let copy = out.fill(board.quads(Role::Result, &[c]));
    let place = |c: [V; 4]| [c[0], c[1], c[2], c[0], c[2], c[3]].map(|p| board.at(p)).to_vec();
    let mut steps = vec![place(c)];
    let mut texts = vec!["▶ で、平行四辺形を壁へ 1 枚ずつ落とす".to_string()];
    for ((key, x), (w, _)) in b.coefs.iter().zip(&walls) {
        texts.push(format!("{} の壁へ: 射影の符号付き面積は {}", name_of(key), signed(x)));
        steps.push(place(*w));
        texts.push("もとの場所へ戻す".into());
        steps.push(place(c));
    }
    let squares: Vec<String> = b.coefs.iter().map(|(_, x)| format!("{}²", factor(x))).collect();
    let sum = format!("{} = 面積²（面積 {area}）", squares.join(" + "));
    *texts.last_mut().unwrap() = sum.clone();
    Stages { name: "落とす順", texts, layers: vec![(Target::Fills(copy), steps)], words: Vec::new() }.put(out);
    out.note(format!("3 つの係数は、3 枚の壁への射影の符号付き面積。{sum}"));
    let (key, x) = &b.coefs[picked];
    out.note(format!("選んだ射影 {}（射影を押すと選べる）: 使うのは {} 番目と {} 番目の成分だけで、値は {}", name_of(key), key[0] + 1, key[1] + 1, signed(x)));
}

/// 矢印と、矢先のつかめる点
pub(super) fn arms(board: &Board, b: &Block, out: &mut Scene) {
    for a in &b.arms {
        out.arrows.push(board.arrow(Role::Main, ZERO, vector(a), &a.name));
    }
    out.handles.extend((0..b.arms.len()).filter_map(|k| grab(board, b, k)));
}

/// 3 本の平行六面体（6 項の ▶ は `views/unfold.rs`）と、選んだ 1 本の、残りの 2 本の平面からの高さ
pub(super) fn solid(board: &Board, b: &Block, look: &Look, out: &mut Scene) {
    let v: Vec<V> = b.arms.iter().map(vector).collect();
    let handles = (0..3).filter_map(|k| grab(board, b, k)).collect();
    let names = [0, 1, 2].map(|k| b.arms[k].name.clone());
    unfold::volume(board.row, unfold::Solid { columns: [v[0], v[1], v[2]], names: names.clone(), value: look.value.clone(), handles }, out);
    // 選んだ 1 本 w と、残りの 2 本の平面
    let k = (board.row.settings.number("extone", 3.0).round().clamp(1.0, 3.0) as usize) - 1;
    let (p, q) = (v[(k + 1) % 3], v[(k + 2) % 3]);
    let base = [p, q];
    let e = by(p, 1.0 / norm(p).max(1e-300));
    let across = add(q, by(e, -dot(e, q)));
    let f = by(across, 1.0 / norm(across).max(1e-300));
    let thin = norm(p) == 0.0 || norm(across) < 1e-9 * norm(q).max(1e-300);
    // w の足: 平面への正射影（2 本が平行なら、平面が決まらない）
    let foot = if thin { v[k] } else { add(by(e, dot(e, v[k])), by(f, dot(f, v[k]))) };
    let far = 1.6;
    let sheet = if thin { [ZERO; 4] } else { [[-0.6, -0.6], [far, -0.6], [far, far], [-0.6, far]].map(|[s, t]| add(by(base[0], s), by(base[1], t))) };
    let others: Vec<&str> = [(k + 1) % 3, (k + 2) % 3].iter().map(|j| names[*j].as_str()).collect();
    out.fill(board.quads(Role::Aux, &[sheet]).named(&format!("{} と {} の平面", others[0], others[1])));
    out.line(board.line(Role::Result, &[vec![v[k], foot]]).named(&format!("{} の、平面からの高さ", names[k])));
    // 高さの符号は、体積の符号（芯の値）と同じ
    let total = b.coefs[0].1.value;
    let floor = norm(across) * norm(p);
    let height = if thin || floor == 0.0 { 0.0 } else { total / floor };
    out.labels.push(board.label(Role::Result, sheet[1], format!("{} の高さ {}", names[k], number(height))));
    out.note(match (thin, (total * 1e9).round()) {
        // どの文も同じくらいの長さに（つかんでいる間に、行の高さを変えない）
        (true, _) => format!("{} と {} が平行なので、平面が決まらない。{} をどこへ動かしても、体積は 0 のまま", others[0], others[1], names[k]),
        (_, 0.0) => format!("{} は {} と {} の平面に乗っているので、体積は 0。平面から離すと体積ができ、越えると符号が変わる", names[k], others[0], others[1]),
        (_, x) => format!("{}・{}・{} は{}の並び。{} を {} と {} の平面へ近づけると 0 になり、越えると符号が変わる", names[0], names[1], names[2], if x > 0.0 { "右手" } else { "左手" }, names[k], others[0], others[1]),
    });
}

/// 番号の下付きの付いた名前（`u₁`）
pub(super) fn part(name: &str, k: usize) -> String {
    if name.chars().count() > 1 { format!("({name}){}", below(k + 1)) } else { format!("{name}{}", below(k + 1)) }
}
