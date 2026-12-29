//! 素数を動く文（`core/src/judge/primes.rs`）と、ベータ関数の厳密値。真と偽を対で

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(row: &str) -> String {
    Sheet::new(&[row]).read(0).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn check(yes: &[&str], no: &[&str]) {
    let mut bad = Vec::new();
    for (rows, mark) in [(yes, "（真）"), (no, "（偽）")] {
        for row in rows {
            let k = kind(row);
            if !k.contains(mark) {
                bad.push(format!("{mark}のはず {row}: {k}"));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn every_prime() {
    check(
        &[
            "@forall(p∈{vec_P}) p>=2",
            "@forall(p∈{vec_P}) p>2⇒mod((p)-(1),2)=0",
            "@forall(p∈{vec_P}) p>3⇒24∣p^(2)-1",
            "@forall(q∈{vec_P}) q>=5⇒mod((q)-(1),6)=0∨mod((q)-(5),6)=0",
            "@forall(p∈{vec_P}) p≠2⇒2∤p",
            "@forall(p∈{vec_P}) p>5⇒240∣p^(4)-1",
            "@exists(p∈{vec_P}) p=2",
            "@exists(p∈{vec_P}) p>10^(6)",
        ],
        &[
            "@forall(p∈{vec_P}) p>2⇒mod((p)-(1),4)=0",
            "@forall(p∈{vec_P}) 24∣p^(2)-1",
            "@forall(p∈{vec_P}) p>3⇒48∣p^(2)-1",
            "@forall(p∈{vec_P}) p<1000",
            "@exists(p∈{vec_P}) p>2∧2∣p",
            "@exists(p∈{vec_P}) p<2",
        ],
    );
}

#[test]
fn beta_function() {
    check(
        &["beta (2,3)=((1)/(12))", "beta (((1)/(2)),((1)/(2)))= pi", "beta (2,3)=@int(x,0,1) x (1-x)^(2)"],
        &["beta (2,3)=((1)/(11))", "beta (((1)/(2)),((1)/(2)))=3"],
    );
}
