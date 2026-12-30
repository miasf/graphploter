//! $\ell^2$ の作用素についての言葉の行: $T\text{ はコンパクト作用素}$・$T\text{ は有界}$。
//!
//! 帯の行列（各行に、斜めの帯が有限本）は、有限階数の作用素で近づけられるので、コンパクトなのは、どの帯の係数も 0 に近づくとき、そのときだけ

use super::coef::Growth;
use super::read::{Kind, Oper, Val, World};
use super::{said, say, Answer, Out, Shown};

/// 行の終わりの言葉: （コンパクトか・打ち消しか）と、主語
pub(crate) fn words(line: &str) -> Option<(&str, bool, bool)> {
    let (head, tail) = match line.split_once('は') {
        Some((h, t)) => (h.trim(), t.chars().filter(|c| !c.is_whitespace()).collect::<String>()),
        None => {
            let k = line.find(" is")?;
            (line[..k].trim(), line[k..].chars().filter(|c| !c.is_whitespace()).collect())
        }
    };
    let mut t = tail.as_str();
    for e in ["です", "である", "だ"] {
        t = t.strip_suffix(e).unwrap_or(t);
    }
    let (t, mut not) = ["ではありません", "ではない", "でない"].iter().find_map(|e| t.strip_suffix(e)).map_or((t, false), |r| (r, true));
    let t = match t.strip_prefix("isnot") {
        Some(r) => {
            not = !not;
            r
        }
        None => t.strip_prefix("is").unwrap_or(t),
    };
    let compact = match t {
        "コンパクト" | "コンパクト作用素" | "コンパクトな作用素" | "compact" | "acompactoperator" => true,
        "有界" | "有界作用素" | "有界線形作用素" | "有界線型作用素" | "連続" | "bounded" | "aboundedoperator" | "aboundedlinearoperator" => false,
        _ => return None,
    };
    (!head.is_empty()).then_some((head, compact, not))
}

impl World<'_> {
    pub(super) fn worded(&self, line: &str) -> Answer {
        let Some((head, compact, not)) = words(line) else { return Ok(None) };
        let name = crate::views::unwritten(head);
        // T(x_1,x_2,…)=(…) の行はあるが、「…」の規則が決まらなかったもの
        let head = format!("{head}(");
        if !self.rules.contains_key(&name) && self.lines.iter().any(|l| l.starts_with(&head) && l.split_once('=').is_some_and(|(a, b)| a.contains('…') && b.contains('…'))) {
            return Err(format!("{} の行の「…」の規則を読み取れません。項を 1 つか 2 つ増やすか、{}(a)_n = … のように n 番目の項の式で書いてください", say::name_text(&name), say::name_text(&name)));
        }
        if self.rules.get(&name).is_none_or(|r| r.kind != Kind::Seq) {
            return Ok(None);
        }
        self.used.borrow_mut().insert(name.clone());
        let Val::Seq(m) = self.shape(&Oper::Named(name.clone()), Kind::Seq).map_err(said)? else { return Ok(None) };
        let own = say::name_text(&name);
        let open = |why: &str| Ok(Some(Out::Shown(Shown { kind: format!("真偽は決められません（{why}）"), ..Shown::default() })));
        let Some(b) = m.banded("a") else { return open("各項が、元の項の有限個の 1 次式で、係数が番号の分数式の作用素だけを決められます") };
        let growth: Option<Vec<(i64, Growth)>> = b.tail.iter().map(|(j, c)| Some((*j, c.growth()?))).collect();
        let Some(growth) = growth else { return open("係数の大きさが、番号の大きい所でどうなるかが分かりません") };
        let (v, why) = if growth.iter().any(|g| matches!(g.1, Growth::Unbounded)) {
            (false, format!("係数がいくらでも大きくなるので、{own} は ℓ² で有界ではありません"))
        } else if !compact {
            (true, "どの係数も有界なので、‖Ta‖ ≤ c‖a‖ となる c があります".to_string())
        } else if growth.iter().all(|g| matches!(g.1, Growth::Vanishes)) {
            (true, if growth.is_empty() { "像が有限次元です".into() } else { "係数が 0 に近づくので、初めの n 項だけを使う有限階数の作用素で、ノルムの意味でいくらでも近づけられます".to_string() })
        } else {
            (false, format!("標準の基底 eₙ は 0 に弱収束しますが、{own}(eₙ) の長さが 0 に近づかないので、{own}(eₙ) から収束する部分列を選べません"))
        };
        let kind = if v != not { "成り立つ（真）" } else { "成り立たない（偽）" };
        Ok(Some(Out::Shown(Shown { kind: kind.into(), notes: vec![why, format!("{own} は ℓ²（Σ|aₙ|² が有限な数列）の上の作用素と読みました")], ..Shown::default() })))
    }
}
