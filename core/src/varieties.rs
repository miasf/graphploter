//! 複素数の座標が 2 つ以上ある零点の集合を、代数と幾何の両方から調べる行。
//!
//! | 書き方 | 中身 |
//! |---|---|
//! | $f$ は $\mathbb R[z,w]$ で既約・可約 | [`irreducible`]（因数分解は [`factor`]） |
//! | $\{(z,w)\in\mathbb C^2\mid F=0\}=\{(t,t)\mid t\in\mathbb C\}\cup\dots$・$\subset$・$\ne$ | [`sets`]（部分への分け方は [`pieces`]） |
//! | $\{(\theta,\phi)\in[0,2\pi]^2\mid1+e^{i\theta}+e^{i\phi}=0\}$・範囲を条件に書いた行 | [`angles`] |
//! | 文字の入った行列の $\ker A$・$\operatorname{rank}A$・$\dim\ker A$ | [`kernels`] |
//! | $\iint_D\det D\varphi$・$\iint_D\lvert\det D\varphi\rvert$・$\operatorname{Area}(\varphi(D))$ | [`folds`] |
//! | $\nabla\operatorname{Re}F(p)$・$\nabla\operatorname{Im}F(p)$・$\lim_{\varepsilon\to0}\varepsilon^{-k}F(\varepsilon z,\varepsilon w)$ | [`normals`] |
//! | $\operatorname{ord}_{z=a}f$・$f(z)=z^kg(z),\ g(a)\ne0$・$\min\{k\mid f^{(k)}(a)\ne0\}$ | [`orders`] |
//! | $\{v\in\mathbb C^2\mid dF_p(v)=0\}$・$\ker dF_p$・$\forall v\in V\ (iv\in V)$・$\max_{\lvert v\rvert=1}\lvert D\varphi(p)v\rvert$ | [`tangents`] |
//! | $\exists s,t\,(s\ne t\land\gamma(s)=\gamma(t))$・$\pi\circ\gamma$ の同じ文・「$\gamma$ は $I$ で単射」 | [`crossings`] |
//! | $\{(z,w)\mid f=0,\ \lvert z\rvert^2+\lvert w\rvert^2=\rho^2\}$（$\rho$ を決めていない行。決めた行の注も） | [`shells`] |
//!
//! - 決めるのは、恒等式・割り切れる・連立 1 次方程式で厳密に分かるときだけ。標本の点で「真」と言わない
//! - 読めない行は None で返し、今までの道のまま
//! - 計算の数は有理数か、平方根の数の複素数（[`field`]）

pub(crate) mod angles;
mod crossings;
pub(crate) mod factor;
pub(crate) mod field;
mod folds;
mod irreducible;
mod kernels;
mod normals;
pub(crate) mod order_sums;
mod orders;
pub(crate) mod pieces;
pub(crate) mod sets;
pub(crate) mod shells;
mod tangents;

use crate::complex_rows::{said, Page, Told};

fn verdict(truth: bool, why: &str) -> String {
    said(format!("{}（{why}）", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), String::new())
}

/// 定義の行を、正確に決まる形に: 解が有限個の偏角の方程式の集合・$\{t(1,i)\mid t\in\mathbb C\}$ の成分
pub(crate) fn definition(page: &Page, line: &str) -> Option<String> {
    if let Some(t) = orders::definition(page, line) {
        return Some(t);
    }
    let set = line.split_once('=').filter(|(h, r)| r.trim_start().starts_with('⦃') && crate::views::set_of_sets::name_of(h).is_some());
    set?;
    sets::opened(line).or_else(|| angles::definition(page, line))
}

/// 行を、答えの印か、今までの道が読める文に。注と、使った名前を添える
pub(crate) fn row(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    let line = line.trim();
    // ∃ s ≠ t ∈ I（今までは読めなかった）
    if let Some(t) = crossings::distinct(line) {
        return Ok(Some(row(page, &t)?.unwrap_or((t, Told::default()))));
    }
    if let Some(r) = irreducible::claim(page, line) {
        return r.map(Some);
    }
    if let Some(r) = orders::answer(page, line) {
        return r.map(|(t, told)| kept(line, t, told));
    }
    if let Some((t, told)) = tangents::answer(page, line).or_else(|| crossings::answer(page, line)) {
        return Ok(kept(line, t, told));
    }
    if line.contains('ℂ') || line.contains('⦃') || page.lines.iter().any(|l| l.contains('ℂ')) {
        if let Some(r) = sets::claim(page, line) {
            return Ok(Some(r));
        }
    }
    // 所属の行 (1,i)∈{t(1,i) ∣ t∈ℂ}
    let member = crate::views::set_of_sets::split(line, |c| matches!(c, '∈' | '∉')).len() == 2;
    if let Some(text) = sets::opened(line).filter(|_| member) {
        return Ok(Some((text, Told::default())));
    }
    let found = kernels::answer(page, line).or_else(|| angles::opened(page, line)).or_else(|| normals::answer(page, line)).or_else(|| folds::answer(page, line)).or_else(|| shells::answer(page, line));
    Ok(found.and_then(|(text, told)| kept(line, text, told)))
}

fn kept(line: &str, text: String, mut told: Told) -> Option<(String, Told)> {
    // 後の段が行をさらに書き直しても、注を引き継ぐ
    told.notes.iter_mut().for_each(|n| n.insert(0, crate::textbook::OWN));
    // 文は同じで、注だけを足す行。もう注があれば、直してある
    if text.trim() == line && crate::complex_rows::told(line).is_some_and(|t| told.notes.iter().all(|n| t.notes.contains(n))) {
        return None;
    }
    Some((text, told))
}
