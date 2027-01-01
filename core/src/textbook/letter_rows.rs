//! 文字の残る式で決めた名前を、∀・∃ の文の中で開く。
//!
//! $\bar x=\frac{x_1+x_2+x_3}3$ の下の $\forall x_1,x_2,x_3\in\mathbb R\ (x_1-\bar x)+(x_2-\bar x)+(x_3-\bar x)=0$ や、$m=\frac{a+b}2$ の下の
//! $\forall a,b\in\mathbb R\ m-a=b-m$ の $\bar x$・$m$ は、右辺の文字で決まる量。右辺の値が決まらない行は、値を持つ定義として
//! 読まれないので、名前のままでは「決めていない定数」になる（$m$ がどの値でも成り立たない、と読むと誤り）

use super::{Read, Sheet};
use crate::views::set_of_sets::{name_of, outside};

/// 行 `名前=数の式`
fn definition(line: &str) -> Option<(String, String)> {
    let (left, right) = line.split_once('=')?;
    let name = name_of(left).filter(|n| crate::expand::definable(n) && crate::equation::coord_index(n).is_none())?;
    outside(right, |c| "=<>≤≥≠∈∉⊆⊂⊇⊃⊊⊋∧∨¬⇒⇔∼⦃,".contains(c)).is_empty().then(|| (name, right.trim().to_string()))
}

/// 式の文字
fn letters(text: &str) -> Option<Vec<String>> {
    let mut out = Vec::new();
    crate::parser::parse(text).ok()?.collect_vars(&mut out);
    Some(out)
}

/// 右辺に微分 $dx$・$d\theta$ があるか（$\alpha=dx+2dy$・$g=dr^2+r^2d\theta^2$ は、数でなく微分形式・計量）
fn differential(text: &str) -> bool {
    crate::generic::Scan::new(text).is_none_or(|s| s.names().iter().any(|n| *n == "d" || n.strip_prefix('d').is_some_and(|v| crate::equation::coord_index(v).is_some() || matches!(v, "r" | "s" | "t" | "u" | "v" | "theta" | "phi"))))
}

/// 名前を、数でなく関数・測度・形式として使っているか: $\alpha(u)$・$f(3,1)$・$\nu([0,1])$・$\nu_{ac}$
fn applied(text: &str, name: &str) -> bool {
    // `{nu}` と、波括弧の無い `nu`
    let w = crate::generic::body::written(name);
    let w = w.trim_matches(['{', '}']);
    text.match_indices(w).any(|(at, _)| {
        // `{nu}_(ac)` の波括弧
        let after = &text[at + w.len()..];
        let rest = after.strip_prefix('}').unwrap_or(after).trim_start();
        if text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
            return false;
        }
        if rest.starts_with("_(") {
            return true;
        }
        let Some(end) = rest.starts_with('(').then(|| crate::views::set_of_sets::matching(rest)).flatten() else { return false };
        let inner = rest[1..end].trim();
        // $m(a+b)$ は積
        !outside(inner, |c| c == ',').is_empty() || outside(inner, |c| "+-/".contains(c)).is_empty()
    })
}

thread_local! {
    /// 一覧に `名前=…` の行がある名前
    static WRITTEN: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 名前に行があるか。行があるのに値も式も入らなかった名前を、「決めていない定数」と読まないため（[`crate::judge`] の constants）
pub(crate) fn has_row(name: &str) -> bool {
    WRITTEN.with(|w| w.borrow().iter().any(|n| n == name))
}

/// 覚えた名前を外して `f` を動かす。一覧のほかの段より先に読む段（[`crate::derivatives`] の ahead）では、まだ前に読んだ行の名前が残っているため
pub(crate) fn aside<T>(f: impl FnOnce() -> T) -> T {
    struct Back(Vec<String>);
    impl Drop for Back {
        fn drop(&mut self) {
            WRITTEN.with(|w| std::mem::swap(&mut *w.borrow_mut(), &mut self.0));
        }
    }
    let _back = Back(WRITTEN.take());
    f()
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    // 定義だけを入れ直す仮の行 `0` では、覚えた名前を消さない
    if t != "0" {
        let rows = sheet.others.iter().filter(|l| l.trim() != t);
        let mut names: Vec<String> = rows.clone().filter_map(|l| name_of(l.split_once('=')?.0)).collect();
        // 分布の行 $X\sim N(0,1)$ の確率変数は、定数ではない
        names.extend(rows.clone().filter_map(|l| l.split_once('∼')).flat_map(|(h, _)| h.split(',').filter_map(name_of).collect::<Vec<_>>()));
        // 条件の行 $\varepsilon>0$・$p\in(0,1)$ の文字も（条件を付けて読む道がある）
        for l in rows.filter(|l| !l.contains(['@', '=']) && !outside(l, |c| "<>≤≥≠∈".contains(c)).is_empty()) {
            // 番号の文字は、辺がその文字だけの $n\ge5$ のときだけ。$1+\frac1{2^2}+\cdots+\frac1{n^2}<2$ は n の条件でなく、どの n でもの主張
            let alone = |n: &str| !matches!(n, "i" | "j" | "k" | "l" | "m" | "n") || crate::views::set_of_sets::split(l, |c| "<>=≤≥≠∈,".contains(c)).iter().any(|s| s.trim() == n);
            names.extend(crate::generic::Scan::new(l).map_or_else(Vec::new, |s| s.names()).into_iter().filter(|n| alone(n)));
        }
        WRITTEN.with(|w| *w.borrow_mut() = names);
    }
    let quantified = ["@forall(", "@exists("].iter().any(|q| t.starts_with(q));
    // ∀ の無い $(x_1-m)^2+(x_2-m)^2=\frac{(x_1-x_2)^2}2$ は、名前の定義でない等式・不等式だけ
    if !quantified && (outside(t, |c| "=<>≤≥≠".contains(c)).is_empty() || definition(t).is_some() || crate::parser::definition_head(t).is_some()) {
        return Ok(None);
    }
    // 名前を渡していない書き方の標本平均 `conj(x)=…`（z・w の共役は、いつも共役）
    let mean = |l: &String| {
        let (left, by) = l.split_once('=')?;
        let v = left.trim().strip_prefix("conj(")?.strip_suffix(')')?.trim().to_string();
        let known = letters(by)?;
        (name_of(&v).is_some() && !matches!(v.as_str(), "z" | "w" | "i") && !known.contains(&v) && known.iter().any(|k| !sheet.params.contains_key(k))).then(|| (format!("conj({v})"), format!("({})", by.trim())))
    };
    let with_means = sheet.others.iter().filter(|l| l.trim() != t).filter_map(mean).fold(t.to_string(), |s, (from, to)| s.replace(&from, &to));
    let rows: Vec<(String, String, Vec<String>)> = sheet
        .others
        .iter()
        .filter(|l| l.trim() != t)
        .filter_map(|l| definition(l))
        .filter(|(n, by)| !sheet.params.contains_key(n) && !differential(by) && !applied(t, n))
        .filter_map(|(n, by)| letters(&by).map(|v| (n, by, v)))
        .collect();
    // 右辺をたどると、値の決まっていない文字に着くか
    fn open(name: &str, rows: &[(String, String, Vec<String>)], sheet: &Sheet, depth: usize) -> bool {
        rows.iter().find(|r| r.0 == name).is_some_and(|r| depth < 8 && r.2.iter().any(|v| if rows.iter().any(|q| q.0 == *v) { open(v, rows, sheet, depth + 1) } else { !sheet.params.contains_key(v) }))
    }
    // 行列・組・集合で決めた文字の入った行 $L^T\eta L$ は開かない（右辺が数の式のときだけ）
    fn number(name: &str, rows: &[(String, String, Vec<String>)], sheet: &Sheet, depth: usize) -> bool {
        if sheet.params.contains_key(name) {
            return true;
        }
        if let Some(r) = rows.iter().find(|r| r.0 == name) {
            return depth < 8 && !r.1.contains(['⟦', '@', '∣', '[']) && r.2.iter().all(|v| number(v, rows, sheet, depth + 1));
        }
        let written = crate::generic::body::written(name);
        let told = |l: &String| [name, written.as_str()].iter().any(|n| l.trim_start().strip_prefix(n).is_some_and(|r| r.trim_start().starts_with(['=', '∈', ',', '(', '_', ':'])));
        // $V_2$ の元の行 $V_{n+1}=\dots$（集合の列かもしれない）
        let stem = name.trim_end_matches(|c: char| c.is_ascii_digit());
        let listed = |l: &String| stem.len() < name.len() && !stem.is_empty() && l.trim_start().starts_with(&format!("{stem}_("));
        // 単位行列・行列単位 $E_{21}$・基本ベクトル $e_1$
        let unit = name == "ones" || name.strip_prefix(['E', 'e', 'I']).is_some_and(|d| !d.is_empty() && d.trim_start_matches('_').bytes().all(|b| b.is_ascii_digit()));
        !matches!(name, "I" | "E" | "O") && !unit && !sheet.others.iter().any(|l| told(l) || listed(l))
    }
    let (mut out, mut used) = (with_means, Vec::new());
    for _ in 0..8 {
        let names = crate::generic::Scan::new(&out).map_or_else(Vec::new, |s| s.names());
        let Some((name, by, _)) = rows.iter().find(|r| names.contains(&r.0) && !["@forall(", "@exists("].iter().any(|q| out.contains(&format!("{q}{}", crate::generic::body::written(&r.0)))) && open(&r.0, &rows, sheet, 0) && number(&r.0, &rows, sheet, 0)) else { break };
        // 自分に戻る行 $a=b+1,\ b=a$ は開かない
        if used.contains(name) {
            return Ok(None);
        }
        let Some(next) = crate::basis::replaced(&out, name, &format!("({by})")) else { break };
        used.push(name.clone());
        out = next;
    }
    if out == t {
        return Ok(None);
    }
    // 座標の残る式は、図の描ける行のまま（開いても、決まっていない文字が残って描けない）
    if !quantified && crate::generic::Scan::new(&out).is_none_or(|s| s.names().iter().any(|n| crate::equation::coord_index(n).is_some())) {
        return Ok(None);
    }
    super::depends(&out, used);
    Ok(Some(out))
}
