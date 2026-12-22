//! 束縛の名前（文書 26 の 2.1）: 集合 {要素 ∣ 条件} の要素の名前のうち、どれが束縛（その集合の中だけの名前）で、どれが外の名前
//! （スライダー・外の ⋃ の番号・定義）かを、1 か所で決める。
//!
//! 今（SN1）は前からの決まりをそのまま入れてある。2.1 の決まり 1〜4 と、束縛した名前の付け替え（[`fresh`]）を使うのは SN3 から

use crate::parser::{Expr, Formula, Rel};

/// 集合 {`point` ∣ `cond`} で束縛する名前（出てくる順。要素の名前が先）。`outer` は、名前が外で決まっているか（スライダー・定義・外の番号）。
///
/// 今の決まり: 要素か条件に出てくる、外で決まっていない名前のうち、座標・媒介変数・条件が宣言した名前（[`declared`]）
pub fn names(point: &Expr, cond: &Formula, outer: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut found = Vec::new();
    point.collect_vars(&mut found);
    let mut inner = Vec::new();
    cond.collect_vars(&mut inner);
    for v in inner {
        if !found.contains(&v) {
            found.push(v);
        }
    }
    let known = |e: &Expr| {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        vars.iter().all(|v| outer(v))
    };
    let mut given = Vec::new();
    declared(cond, &known, &mut given);
    found.retain(|n| !outer(n) && (crate::equation::coord_index(n).is_some() || crate::equation::is_param_var(n) || given.contains(n)));
    found
}

/// 条件が宣言している名前を `out` に足す（2.1 の決まり 1。要素の無い式の族 {方程式 ∣ 条件} でも使える）:
/// 所属 v ∈ S・(v, w) ∈ S と、連鎖 a ≤ v ≤ b の真ん中（端のどちらかが `known`: 数とスライダーだけの式）。
/// 片側だけの条件 v ≥ 0・等式 v = 2 は、まだ宣言とみなさない（SN3）
pub(crate) fn declared(cond: &Formula, known: &dyn Fn(&Expr) -> bool, out: &mut Vec<String>) {
    match cond {
        Formula::In(point @ Expr::Var(_), _) => point.collect_vars(out),
        Formula::In(Expr::Tuple(items), _) if items.iter().all(|e| matches!(e, Expr::Var(_))) => {
            items.iter().for_each(|e| e.collect_vars(out));
        }
        Formula::Chain(chain) => {
            for (terms, rels) in chain.exprs.windows(3).zip(chain.rels.windows(2)) {
                let ascending = |&r| matches!(r, Rel::Lt | Rel::Le);
                let descending = |&r| matches!(r, Rel::Gt | Rel::Ge);
                if (rels.iter().all(ascending) || rels.iter().all(descending))
                    && matches!(terms[1], Expr::Var(_))
                    && [&terms[0], &terms[2]].iter().any(|e| known(e))
                {
                    terms[1].collect_vars(out);
                }
            }
        }
        Formula::And(parts) | Formula::Or(parts) => parts.iter().for_each(|p| declared(p, known, out)),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
            declared(a, known, out);
            declared(b, known, out);
        }
        Formula::Not(inner) => declared(inner, known, out),
        _ => {}
    }
}

/// 束縛した名前の付け替え先 ` 3:t`（空白で始まるので、利用者の書く名前・座標・スライダー・定義とぶつからない）。後ろに元の名前を残す
pub fn fresh(k: usize, name: &str) -> String {
    format!(" {k}:{}", shown(name))
}

/// 説明の文・誤りの文に出す名前: 付け替えた名前（[`fresh`]）なら元の名前、ほかはそのまま
pub fn shown(name: &str) -> &str {
    match name.strip_prefix(' ').and_then(|r| r.split_once(':')) {
        Some((k, original)) if !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) => original,
        _ => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{parse_formula, SetE};

    /// {…} の束縛の名前。`outer` は外の名前
    fn bound(src: &str, outer: &[&str]) -> Vec<String> {
        let Ok(Formula::Set(SetE::Builder { point, cond })) = parse_formula(src, &[]) else { panic!("{src} が集合にならない") };
        names(&point, &cond, &|n| outer.contains(&n))
    }

    #[test]
    fn present_rules() {
        assert_eq!(bound("⦃(x,y)∣x^2+y^2<1⦄", &[]), ["x", "y"]);
        assert_eq!(bound("⦃(k,k^2)∣k∈⦃1,2⦄⦄", &[]), ["k"]);
        assert_eq!(bound("⦃(s,a s)∣0≤s≤1⦄", &["a"]), ["s"]);
        // 外の番号 n は、条件が宣言していないので束縛でない
        assert_eq!(bound("⦃(n,k)∣k∈⦃0,1⦄⦄", &["n"]), ["k"]);
        assert_eq!(bound("⦃(n,k)∣k∈⦃0,1⦄⦄", &[]), ["k"]);
        // 条件だけに出てくる名前も
        assert_eq!(bound("⦃t^2∣t=s,0≤s≤1⦄", &[]), ["t", "s"]);
        // 量化した名前は外へ出ない
        assert_eq!(bound("⦃x∣@exists(s∈(0,1)) x=s^2⦄", &[]), ["x"]);
        // 今は、同じ名前のスライダーがあれば外の名前（SN3 が束縛に変える。D9）
        assert_eq!(bound("⦃(s,s^2)∣0≤s≤1⦄", &["s"]), Vec::<String>::new());
    }

    #[test]
    fn fresh_names_keep_the_original() {
        assert_eq!(fresh(3, "t"), " 3:t");
        assert_eq!(shown(" 3:t"), "t");
        assert_eq!(fresh(12, " 3:t"), " 12:t");
        assert_eq!(shown("t"), "t");
        assert_eq!(shown(" set planar first"), " set planar first");
        assert_eq!(crate::equation::coord_index(&fresh(0, "y")), None);
        assert!(!crate::equation::is_param_var(&fresh(0, "t")));
    }
}
