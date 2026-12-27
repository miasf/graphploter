//! 四元数のスカラー部とベクトル部: $(s,\mathbf u)(t,\mathbf v)=(st-\mathbf u\cdot\mathbf v,\ s\mathbf v+t\mathbf u+\mathbf u\times\mathbf v)$
//! （`core/src/textbook/hypercomplex.rs`）。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

const LETTERS: &str = "u=(a,b,c) ; v=(p,q,r)";
const NUMBERS: &str = "{vec_u}=(2,1,0) ; {vec_v}=(1,0,-3)";

fn read(def: &str, row: &str) -> String {
    def.split(" ; ").filter(|d| !d.is_empty()).fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| e)
}

#[track_caller]
fn starts(def: &str, row: &str, want: &str) {
    let said = read(def, row);
    assert!(said.starts_with(want), "{def} ; {row}: {said}");
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

/// 成分を文字にした公式と、符号や順番を変えた偽の式
#[test]
fn the_product_is_minus_dot_plus_cross() {
    for (row, want) in [
        ("(0,u)(0,v)=(-u*v,u×v) in {vec_H}", TRUE),
        ("(0,u)(0,v)=(u*v,u×v) in {vec_H}", FALSE),
        ("uv=-u*v+u×v in {vec_H}", TRUE),
        ("uv=u*v+u×v in {vec_H}", FALSE),
        ("uv=vu in {vec_H}", FALSE),
        ("(s,u)(t,v)=(st-u*v,sv+tu+u×v) in {vec_H}", TRUE),
        ("(s,u)(t,v)=(st-u*v,sv+tu-u×v) in {vec_H}", FALSE),
        ("u×v=((uv-vu)/(2)) in {vec_H}", TRUE),
        ("u*v=-((uv+vu)/(2)) in {vec_H}", TRUE),
        ("u*v=((uv+vu)/(2)) in {vec_H}", FALSE),
    ] {
        starts(LETTERS, row, want);
    }
}

#[test]
fn numbers_and_parts() {
    starts(NUMBERS, "(0,{vec_u})(0,{vec_v}) in {vec_H}", "値 −2 − 3i + 6j − k（数 −2 と矢印 (−3, 6, −1)）");
    let pq = "p=2i+j∈{vec_H} ; q=i-3k∈{vec_H}";
    starts(pq, "Im(pq)", "値 −3i + 6j − k");
    starts(pq, "Re(pq)", "値 −2");
    starts("p=(1,2,3,4)∈{vec_H}", "p", "値 1 + 2i + 3j + 4k");
    starts("{vec_v}=(1,2,3) ; p=4+{vec_v}∈{vec_H}", "abs(p)^(2)=30", TRUE);
    // 四元数と書いていない行の内積は、今までどおり
    starts(NUMBERS, "{vec_u}*{vec_v}=2", TRUE);
}

/// 組の順番・個数の違いは断る
#[test]
fn wrong_pairs_are_refused() {
    for row in ["({vec_v},1) in {vec_H}", "(1,2){vec_v} in {vec_H}"] {
        let said = read(NUMBERS, row);
        assert!(said.contains("組 (s, v)"), "{row}: {said}");
    }
}

/// $e^{s+\mathbf v}=e^s(\cos|\mathbf v|+\frac{\mathbf v}{|\mathbf v|}\sin|\mathbf v|)$ と、$q\mathbf vq^{-1}$ の回転（角は 2 倍）
#[test]
fn exponentials_rotate() {
    starts("", "e^(pi i)=-1 in {vec_H}", TRUE);
    starts("", "e^(((pi)/(sqrt(3)))(i+j+k))=-1 in {vec_H}", TRUE);
    starts("", "e^(pi j)=1 in {vec_H}", FALSE);
    starts("q=e^(((pi)/(6))k)∈{vec_H}", "qiq^(-1)", "値 (1/2)i + ((√3)/2)j");
    // ロドリゲスの回転の公式（s = 1 のまま、厳密に）と、向きを逆にした偽の式
    let turn = "{vec_n}=((1)/(sqrt(3)))(1,1,1) ; {vec_v}=(3,0,0) ; q=e^(((1)/(2)){vec_n})∈{vec_H}";
    let row = |sign: &str| format!("q{{vec_v}}q^(-1)=(cos 1){{vec_v}}{sign}(sin 1)({{vec_n}}×{{vec_v}})+(1-cos 1)({{vec_n}}*{{vec_v}}){{vec_n}} in {{vec_H}}");
    starts(turn, &row("+"), TRUE);
    starts(turn, &row("-"), FALSE);
    starts(turn, "(-q){vec_v}(-q)^(-1)=q{vec_v}q^(-1) in {vec_H}", TRUE);
    // e^i e^j ≠ e^{i+j}（積の順番で変わる）
    starts("", "e^(pi i)e^(pi j)=1 in {vec_H}", TRUE);
    starts("", "e^(((pi)/(2))i)e^(((pi)/(2))j)=k in {vec_H}", TRUE);
    starts("", "e^(((pi)/(2))j)e^(((pi)/(2))i)=k in {vec_H}", FALSE);
}
