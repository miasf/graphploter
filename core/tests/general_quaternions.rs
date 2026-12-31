//! 値を決めていない四元数 $p,q\in\mathbb H$ の行と、$\forall q\in\mathbb H$・$\exists r\in\mathbb H$ の文
//! （`core/src/textbook/hypercomplex/any.rs`）。積の順番を変えると違う値になるので、可換な数として読まない。

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(lines: &[&str]) -> String {
    Sheet::new(lines).set("line", true).kind(lines.len() - 1)
}

fn judged(want: bool, lines: &[&str]) {
    let k = kind(lines);
    assert!(k.contains(if want { "（真）" } else { "（偽）" }), "{lines:?}: {k}");
}

const D: &str = "p,q∈ {vec_H}";

#[test]
fn declared_letters_do_not_commute() {
    judged(false, &[D, "pq=qp"]);
    judged(true, &[D, "conj(pq)=conj(q) conj(p)"]);
    judged(false, &[D, "conj(pq)=conj(p) conj(q)"]);
    judged(true, &[D, "abs(pq)=abs(p) abs(q)"]);
    judged(true, &[D, "(pq)^(-1)=q^(-1) p^(-1)"]);
    judged(false, &[D, "(pq)^(-1)=p^(-1) q^(-1)"]);
    judged(true, &[D, "(p+q)^(2)=p^(2)+pq+qp+q^(2)"]);
    judged(false, &[D, "(p+q)^(2)=p^(2)+2pq+q^(2)"]);
    judged(true, &[D, " Re (pq)= Re (qp)"]);
    judged(true, &["u,v,w∈ {vec_H}", "(uv)w=u(vw)"]);
    let k = kind(&[D, "pq=qp"]);
    assert!(k.contains("反例: p = ") && k.contains("q = "), "{k}");
}

#[test]
fn the_declaration_says_what_it_means() {
    for line in [D, "q∈ {vec_H}"] {
        let k = kind(&[line]);
        assert!(k.contains("四元数 a + bi + cj + dk") && !k.contains("は実数）"), "{line}: {k}");
    }
    // 値を決めた名前は、今までどおりその値
    judged(false, &[D, "p=1+2i+3j", "q=2-k", "pq=qp"]);
    // 片方だけ決めた
    judged(false, &["p∈ {vec_H}", "q=(1+j)∈ {vec_H}", "pq=qp"]);
    judged(true, &["p∈ {vec_H}", "q=(1+j)∈ {vec_H}", "conj(pq)=conj(q) conj(p)"]);
    // 決めていない文字だけで作った名前
    judged(true, &[D, "r=pq", "conj(r)=conj(q) conj(p)"]);
    judged(false, &[D, "r=pq", "r=qp"]);
}

#[test]
fn quantified_statements() {
    judged(false, &["@forall(p∈{vec_H}) @forall(q∈{vec_H}) pq=qp"]);
    judged(true, &["@exists(p∈{vec_H}) @exists(q∈{vec_H}) pq≠qp"]);
    judged(true, &["@forall(p∈{vec_H}) @forall(q∈{vec_H}) abs(pq)= abs(p) abs(q)"]);
    judged(true, &["@forall(q∈{vec_H}) q≠0⇒qq^(-1)=1"]);
    judged(true, &["@forall(q∈{vec_H}∖⦃0⦄) q^(-1)=((conj(q))/(abs(q)^(2)))"]);
    judged(false, &["@forall(q∈{vec_H}∖⦃0⦄) q^(-1)=((q)/(abs(q)^(2)))"]);
    judged(true, &["@forall(q∈{vec_H}) abs(q)=1⇒q^(-1)= conj(q)"]);
    judged(false, &["@forall(q∈{vec_H}) q≠0⇒q^(-1)= conj(q)"]);
    judged(true, &["@forall(q∈{vec_H}) Re(q)=0⇒q^(2)=-abs(q)^(2)"]);
    judged(false, &["@forall(q∈{vec_H}) q^(2)=-abs(q)^(2)"]);
    judged(true, &["@forall(a∈ℝ) @forall(q∈{vec_H}) aq=qa"]);
    judged(false, &["@forall(q∈{vec_H}) iq=qi"]);
}

/// 0 では逆元が無いので、条件の無い ∀ は偽
#[test]
fn zero_has_no_inverse() {
    judged(false, &["@forall(q∈{vec_H}) qq^(-1)=1"]);
    judged(false, &["@forall(q∈{vec_H}) @exists(r∈{vec_H}) qr=1"]);
    judged(true, &["@forall(q∈{vec_H}∖⦃0⦄) @exists(r∈{vec_H}) qr=1"]);
    judged(true, &["@exists(r∈{vec_H}) @forall(q∈{vec_H}) rq=q"]);
    // 例は、いちばん外の文字の値
    let k = kind(&["@forall(q∈{vec_H}) @exists(r∈{vec_H}) qr=1"]);
    assert!(k.contains("反例: q = 0") && !k.contains("r = "), "{k}");
    let k = kind(&["@exists(r∈{vec_H}) @forall(q∈{vec_H}) rq=q"]);
    assert!(k.contains("例: r = 1") && !k.contains("q = "), "{k}");
}

/// 0 でない 2 つの積は 0 でない
#[test]
fn there_are_no_zero_divisors() {
    judged(true, &["@forall(p∈{vec_H}) @forall(q∈{vec_H}) pq=0⇒p=0∨q=0"]);
    judged(false, &["@forall(p∈{vec_H}) @forall(q∈{vec_H}) pq=0⇒p=0"]);
    judged(false, &["@exists(p∈{vec_H}) @exists(q∈{vec_H}) p≠0∧q≠0∧pq=0"]);
    judged(true, &["@exists(p∈{vec_H}) @exists(q∈{vec_H}) p≠0∧pq=0"]);
}

#[test]
fn existence_with_an_example() {
    let k = kind(&["@exists(q∈{vec_H}) q^(2)=-1"]);
    assert!(k.contains("（真）") && k.contains("例: q = i"), "{k}");
    judged(true, &["@exists(p∈{vec_H}) @exists(q∈{vec_H}) p≠0∧q≠0∧pq=-qp"]);
    // 見つからないだけでは、偽と言わない
    let k = kind(&["@exists(q∈{vec_H}) q^(2)=-7"]);
    assert!(!k.contains("（偽）"), "{k}");
}

/// 長さの不等式は ℝ⁴ のベクトルとして。大小の無い q ≤ 1 には真偽を言わない
#[test]
fn lengths_and_unordered_values() {
    judged(true, &["@forall(p∈{vec_H}) @forall(q∈{vec_H}) abs(p+q)<= abs(p)+ abs(q)"]);
    judged(false, &["@forall(p∈{vec_H}) @forall(q∈{vec_H}) abs(p+q)>= abs(p)+ abs(q)"]);
    let k = Sheet::new(&["@forall(q∈{vec_H}) q<=1"]).set("line", true).read(0).map_or_else(|e| e, |l| l.kind);
    assert!(!k.contains("（真）"), "{k}");
}

/// z が動く ℍ は、今までどおり上半平面（球面 $q\in\mathbb H,\ |q|=1$ の行は high_rows.rs）
#[test]
fn the_upper_half_plane_stays() {
    judged(true, &["@forall(z∈{vec_H}) Im (z)>0"]);
}
