//! $d$ の付いていない積分 $\int_Mf$ の意味: $f$ は 0 次形式なので、範囲の次元に合わせて標準のもの $\mathrm{vol}_M$ を補う
//! （$\int_Mf:=\int_Mf\,\mathrm{vol}_M$）。
//!
//! | 範囲 $M$ | 補うもの |
//! |---|---|
//! | 点の集まり（0 次元）$\{1,2,3\}$・$\mathbb N$ | 1（値の和。数える測度） |
//! | 区間・$\mathbb R$ | $dx$ |
//! | 曲線 | 弧長 $ds$ |
//! | 平面の領域・空間の面 | $dx\,dy$・$dS$ |
//! | 立体 | $dV$ |
//!
//! 向きのついた境界 $\partial[1,2]$ は、点の集まりでなく鎖（端の差。[`super::chains`]）。次元の違うものの和（$[0,1]\cup\{2\}$）と、次元の
//! 決められない範囲は、何で積むかが決まらないので断る。$\int_Mf\,\mathrm{vol}_M$ と書いた行も、同じ道を通る

use fieldnum::trees::CollectTree as _;
use super::integral::Range;
use super::read::{Book, Text, DEEP};
use crate::parser::Tok;

const MIXED: &str = "次元の違うもの（点と区間など）を合わせた範囲なので、d の無い積分は何で積むかが決まりません。∫ … dx（長さ）か、範囲を分けて書いてください";

const POINTS: &str = "点の集まり（0 次元）なので 1 を補って、値の和と読みました（dx を書けば、点の長さは 0 なので 0）";

/// 数直線の集合の次元
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Points,
    Intervals,
    Mixed,
}

/// `{vol_M}`・`{vol}` の名前か
fn standard(name: &str) -> bool {
    name == "vol" || name.starts_with("vol_") || name == "dvol" || name.starts_with("dvol_")
}

/// 中身の因子の $\mathrm{vol}_M$ を外した文（無ければ None）
pub(super) fn stripped(body: &str) -> Option<String> {
    if !body.contains("vol") {
        return None;
    }
    let t = Text::read(body)?;
    let n = t.toks.len();
    let k = (0..n).find(|k| t.var(*k).is_some_and(standard))?;
    // 最後の因子だけ（途中の vol は、利用者の文字）
    if k + 1 != n || !t.signs(1.min(n), n).is_empty() {
        return None;
    }
    let rest = t.slice(0, k);
    let rest = rest.trim_end_matches(['*', ' ']);
    Some(if rest.is_empty() { "1".into() } else { rest.into() })
}

impl Book<'_> {
    /// 数直線の集合の文の次元（分からなければ None）
    pub(super) fn line_kind(&self, set: &str, depth: usize) -> Option<Kind> {
        if depth > DEEP {
            return None;
        }
        let set = super::integral::bare(set);
        let join = |parts: Vec<Kind>| {
            let first = *parts.first()?;
            Some(if parts.iter().all(|p| *p == first) { first } else { Kind::Mixed })
        };
        for by in ['∪', '∖', '∩'] {
            let parts = crate::views::split_outside(set, by)?;
            if parts.len() < 2 {
                continue;
            }
            let kinds: Vec<Option<Kind>> = parts.iter().map(|p| self.line_kind(&p.text, depth + 1)).collect();
            return match by {
                '∪' => join(kinds.into_iter().collect::<Option<Vec<_>>>()?),
                // 取り除くだけなら、元の次元
                '∖' => kinds[0],
                _ if kinds.contains(&Some(Kind::Points)) => Some(Kind::Points),
                _ => join(kinds.into_iter().collect::<Option<Vec<_>>>()?),
            };
        }
        if let Some(inner) = set.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')) {
            let parts = crate::views::split_outside(inner, '∣')?;
            let [point, cond] = parts.as_slice() else { return (!inner.trim_start().starts_with('(')).then_some(Kind::Points) };
            // 平面・空間の点の集合は、数直線の集合でない
            if point.text.trim_start().starts_with('(') {
                return None;
            }
            let whole = crate::views::split_outside(&cond.text, '∈')?;
            if let [_, s] = whole.as_slice() {
                return self.line_kind(&s.text, depth + 1);
            }
            // {x ∣ x² = 1} は点、{x ∣ 0 ≤ x ≤ 1} は区間。混ざった条件は決めない
            let equal = cond.text.contains('=') && !cond.text.contains(['<', '>', '≤', '≥', '∨']);
            let ranged = cond.text.contains(['<', '>']) && !cond.text.replace("<=", "<").replace(">=", ">").contains(['=', '∨', '∈']);
            return if equal { Some(Kind::Points) } else if ranged { Some(Kind::Intervals) } else { None };
        }
        if matches!(set, "ℕ" | "ℤ" | "ℚ" | "∅") {
            return Some(Kind::Points);
        }
        if set == "ℝ" || self.boxes(set, depth + 1).is_some_and(|b| b.len() == 1) {
            return Some(Kind::Intervals);
        }
        let name = crate::views::unwritten(set);
        if crate::views::written(&name) != set {
            return None;
        }
        let (args, right) = self.sides(&name)?;
        if args.is_empty() { self.line_kind(right, depth + 1) } else { None }
    }

    /// `{auto}` の付いた数直線の積分: 点の集まりなら、数える測度に替えた頭
    pub(super) fn counted(&self, head: &str) -> Result<Option<String>, String> {
        let Some(at) = head.rfind("@lebint(") else { return Ok(None) };
        let set = head[at + "@lebint(".len()..].trim_end().trim_end_matches(';').trim_end();
        let Some(set) = set.strip_suffix("{dx}").map(|s| s.trim_end().trim_end_matches(';').trim_end()) else { return Ok(None) };
        match self.line_kind(set, 0) {
            Some(Kind::Points) => {
                crate::expand::add_note(POINTS);
                Ok(Some(format!("{}@lebint({set}; {{count}}; ", &head[..at])))
            }
            Some(Kind::Mixed) => Err(MIXED.into()),
            _ => Ok(None),
        }
    }

    /// 名前の点の集まり `A=⦃1,2,3⦄` と、平面・空間の点の並び `⦃(1,2),(3,4)⦄` の上の和（点の集まりでなければ None）
    pub(super) fn point_sum(&self, region: &str, body: &Text) -> Result<Option<String>, String> {
        let set = crate::views::split_args(region).and_then(|v| v.last().and_then(|c| super::integral::split_member(&c.text))).map_or(region.trim().to_string(), |(_, s)| s);
        let inner = self.sides(&crate::views::unwritten(&set)).filter(|(a, _)| a.is_empty()).map_or(set.clone(), |(_, r)| r.trim().to_string());
        let f = body.slice(0, body.toks.len());
        let list = inner.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')).filter(|s| !s.contains('∣')).and_then(crate::views::split_args);
        if let Some(points) = list.filter(|v| v.iter().all(|p| p.text.trim().starts_with('('))) {
            let mut seen: Vec<String> = Vec::new();
            let mut parts = Vec::new();
            for p in points.iter().map(|p| p.text.replace(' ', "")) {
                let comps = crate::views::split_args(super::integral::bare(&p[1..p.len() - 1])).unwrap_or_default();
                if !(2..=3).contains(&comps.len()) {
                    return Ok(None);
                }
                if seen.contains(&p) {
                    continue;
                }
                let at = ["x", "y", "z"].iter().zip(&comps).map(|(v, c)| (v.to_string(), format!("({})", c.text))).collect_tree();
                parts.push(format!("({})", self.substitute(&f, &at)?));
                seen.push(p);
            }
            crate::expand::add_note(POINTS);
            return Ok(Some(format!("({})", parts.join("+"))));
        }
        match self.line_kind(&set, 0) {
            Some(Kind::Points) => {
                let v = if self.still(&f) { "x".to_string() } else { crate::views::written(&self.letter(&f)?) };
                crate::expand::add_note(POINTS);
                Ok(Some(format!("(@lebint({set}; {{count}}; {v})({}))", self.coefficient(body, 0, body.toks.len()))))
            }
            Some(Kind::Mixed) => Err(MIXED.into()),
            _ => Ok(None),
        }
    }

    /// 平面・空間の範囲の上の、d の無い積分に補う印（[`Range::dims`] から）
    pub(super) fn standard_element(&self, region: &str, range: Option<&Range>) -> Result<(String, &'static str), String> {
        let unknown = "範囲の次元が決まらないので、d の無い積分に何を補うかが決まりません。ds（曲線）・dS（曲面）・dx dy（領域）・dV（立体）のように書いてください";
        // 条件に z のある (x,y) の範囲は、空間の点の集合
        let solid = |text: &str| region.trim_start().starts_with("(x,y),") && Text::read(text).is_some_and(|t| (0..t.toks.len()).any(|k| t.var(k) == Some("z")));
        let (region, range) = if solid(region) && !region.contains('∈') {
            let text = region.replacen("(x,y)", "(x,y,z)", 1);
            let r = self.range(&text, 0);
            (text, r)
        } else {
            (region.to_string(), range.cloned())
        };
        let r = range.ok_or(unknown)?;
        let mark = match (r.dims.ok_or(unknown)?, r.n) {
            (1, 1) => return Ok((region, "")),
            (1, _) => "{d_s}",
            (2, 2) => "{d_A}",
            (2, 3) => "{d_S}",
            (3, 3) => "{d_V}",
            (0, _) => return Err("点の集まりの上の和は、数直線の点なら ∫_{{1,2,3}} f、平面の点なら Σ で書いてください".replace("{{", "{").replace("}}", "}")),
            (k, _) => return Err(format!("{k} 次元の範囲の標準の体積は、まだ補えません。dx_1 dx_2 … と書いてください")),
        };
        let told = match mark {
            "{d_s}" => "曲線（1 次元）なので、弧長 ds を補って読みました",
            "{d_A}" => "平面の領域（2 次元）なので、面積 dx dy を補って読みました",
            "{d_S}" => "空間の面（2 次元）なので、面積 dS を補って読みました",
            _ => "立体（3 次元）なので、体積 dV を補って読みました",
        };
        crate::expand::add_note(told);
        // 名前の集合 (x,y),(x,y)∈S は、S の点の座標の数に合わせる
        let region = if r.n == 3 && region.trim_start().starts_with("(x,y),") { region.replace("(x,y)", "(x,y,z)") } else { region };
        Ok((region, mark))
    }

    /// 決めていない文字が 1 つも無い中身（∫_{{1,2}} 1）か
    pub(super) fn still(&self, body: &str) -> bool {
        Text::read(body).is_some_and(|t| {
            (0..t.toks.len()).all(|k| match t.tok(k) {
                Some(Tok::Var(v)) => self.params.contains_key(v) || self.sides(v).is_some_and(|(a, r)| a.is_empty() && self.still(r)),
                _ => true,
            })
        })
    }
}

/// 点の集まりを `dx` で積んだ行 `@lebint(⦃1,2,3⦄; {dx}; x)(x)` に、値の和との違いを書く
pub(super) fn lengthless(source: &str, book: &Book) {
    let Some(at) = source.find("@lebint(") else { return };
    let rest = &source[at + "@lebint(".len()..];
    let Some((set, tail)) = rest.split_once("; {dx};") else { return };
    if !tail.trim_start().starts_with("{auto}") && set.contains('⦃') && book.line_kind(set, 0) == Some(Kind::Points) {
        crate::expand::add_note("点の長さは 0 なので、dx で積むと 0（dx を書かなければ、点での値の和）");
    }
}
