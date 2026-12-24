//! 2 次の形式の図: 点 $p$ に付いた 2 本の矢印 $u,v$ の平行四辺形と、値 $\beta_p(u,v)$。符号は、色と、$u$ から $v$ へ回る矢印と、札の ± の 3 つで見せる。
//! 入れ替えると（⚙「2 本を入れ替える」か、矢先をつかんで反対側へ回すと）3 つとも反転する

use super::{add, by, signed_term, vector, Board};
use crate::exact::term::Term;
use crate::forms::picture::{Measured, Slot};
use crate::forms::{Book, Coord, Form};
use crate::scene::{Label, Role, Scene};

/// 入れ替えの設定の鍵
const SWAP: &str = "fpswap";

/// 形式の行 $f\,dx\wedge dy$ の図
pub(super) fn form(board: &Board, book: &Book, f: &Form, names: &[Coord], out: &mut Scene) {
    let (point, mut arrows) = board.held(out, names.len(), 2);
    let mut keys = ["fv", "fw"];
    if board.row.settings.on(SWAP, false) {
        arrows.swap(0, 1);
        keys.swap(0, 1);
    }
    let read = |s: &[Slot]| s.iter().map(|s| s.value).collect::<Vec<_>>();
    match book.measure(f, names, &read(&point), &[read(&arrows[0]), read(&arrows[1])]) {
        Some((value, size)) => draw(board, &point, &arrows, &value, size, Some(keys), out),
        None => {
            out.note("つかんだ点では、係数が決まりません（点を動かしてください）");
            out.handles.extend(board.hold(vector(&point), &point, Some("fp")));
        }
    }
    board.axes(names, out);
}

/// 値の行 $\beta_p(u,v)$ の図
pub(super) fn value(board: &Board, x: &Measured, out: &mut Scene) {
    draw(board, &x.point, &x.vectors, &x.value, x.size, None, out);
    board.axes(&x.names, out);
}

fn draw(board: &Board, point: &[Slot], arrows: &[Vec<Slot>], value: &Term, size: f64, keys: Option<[&str; 2]>, out: &mut Scene) {
    let (p, u, v) = (vector(point), vector(&arrows[0]), vector(&arrows[1]));
    let corners = [p, add(p, u), add(add(p, u), v), add(p, v)];
    let role = if size < 0.0 { Role::Warn } else { Role::Main };
    // 正と負の層をいつも両方置く（凡例の行の数を変えない）
    for (r, name, here) in [(Role::Main, "正の値", size >= 0.0), (Role::Warn, "負の値", size < 0.0)] {
        out.fill(board.faces(r, &[if here { corners } else { [p; 4] }]).named(name));
    }
    out.line(board.line(role, &[vec![corners[0], corners[1], corners[2], corners[3], corners[0]]]));
    out.arrows.push(board.arrow(Role::Result, p, add(p, u), "u"));
    out.arrows.push(board.arrow(Role::Result, p, add(p, v), "v"));
    board.turn(out, role, p, u, v);
    out.labels.push(Label { at: board.at(add(p, by(add(u, v), 0.45))), text: signed_term(value, size), role: Role::Result });
    out.note("値は、u（1 本目）と v（2 本目）の平行四辺形の、向きつきの面積（と係数の積）。u から v へ回る向きが逆になると、符号も逆になる");
    for (k, (slots, d)) in arrows.iter().zip([u, v]).enumerate() {
        out.handles.extend(board.hold(add(p, d), slots, keys.map(|x| x[k])));
    }
    out.handles.extend(board.hold(p, point, keys.map(|_| "fp")));
}
