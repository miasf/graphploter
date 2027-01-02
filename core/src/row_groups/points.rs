//! 座標 $x,y,z$ の値か条件を上の行に書いた、座標の等式・不等式。図はそのままで、注だけを足す。
//!
//! - $x=\sqrt5+\sqrt3,\ y=\sqrt5-\sqrt3$ の下の $x^2+y^2=16$: 値を入れた、数だけの式の真偽
//! - $\frac x2=\frac y3=\frac z4,\ xyz\ne0$ の下の $\frac{xy+yz+zx}{x^2+y^2+z^2}=\frac{26}{29}$: 今までの段（[`crate::first_sight::forms`]）が、条件を満たす
//!   所ではいつでも成り立つと言うときだけ。並べて描いた 2 つの曲線（$x+y=3$ と $x^2+y^2=5$）には、何も言わない

use super::{ask, constant, filled, names, valued, Group, Told};

const AXES: [&str; 3] = ["x", "y", "z"];

pub(super) fn read(group: &Group) -> Option<Told> {
    let own = names(group.row);
    let used: Vec<&String> = own.iter().filter(|n| AXES.contains(&n.as_str())).collect();
    if used.is_empty() || !group.row.contains(['=', '<', '>', '≤', '≥', '≠']) || group.row.contains(['⇒', '⇔', '⦃', '⟦', '∈', '\'']) {
        return None;
    }
    let values: Vec<(String, String)> = group.above.iter().filter_map(|l| valued(l)).filter(|(n, _)| AXES.contains(&n.as_str())).collect();
    if used.iter().all(|n| values.iter().any(|(m, _)| m == *n)) {
        // 同じ座標に 2 つの値（直線を並べた図）なら、どれのことか分からない
        if values.iter().enumerate().any(|(k, v)| values[..k].iter().any(|w| w.0 == v.0)) {
            return None;
        }
        let row = filled(group.row, &values)?;
        if names(&row).iter().any(|n| n != "e") {
            return None;
        }
        let truth = constant(&row, group.space)?;
        let list = used.iter().map(|n| n.as_str()).collect::<Vec<_>>().join("、");
        return Some(Told::new(truth, format!("上の行の {list} の値では、{}", if truth { "成り立つ（真）" } else { "成り立たない（偽）" })));
    }
    let conditions: Vec<String> = group.above.iter().filter(|l| valued(l).is_none()).cloned().collect();
    if conditions.is_empty() || !values.is_empty() {
        return None;
    }
    let lines: Vec<String> = group.lines.iter().chain(&conditions).cloned().collect();
    const ALWAYS: &str = "上の行の条件を満たす所では、いつでも成り立つ（真）";
    let said = ask(&lines, group.row, group.params, group.space)?;
    said.text.contains(ALWAYS).then(|| Told::new(true, ALWAYS.into()))
}
