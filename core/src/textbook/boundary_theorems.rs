//! 領域も場も決めていない積分の定理: グリーン $\oint_{\partial D}P\,dx+Q\,dy=\iint_D(Q_x-P_y)\,dxdy$、ガウス
//! $\iint_{\partial V}\mathbf F\cdot\mathbf n\,dS=\iiint_V\nabla\cdot\mathbf F\,dV$、ストークス $\oint_{\partial S}\mathbf F\cdot d\mathbf r=\iint_S(\nabla\times\mathbf F)\cdot\mathbf n\,dS$、
//! グリーンの公式 $\iiint_V(u\Delta v-v\Delta u)\,dV=\iint_{\partial V}(u\frac{\partial v}{\partial n}-v\frac{\partial u}{\partial n})\,dS$、面積 $\frac12\oint_{\partial D}x\,dy-y\,dx=|D|$。
//!
//! 境界の上の積分を、3 つの定理で中の積分に直し、左右の中身（被積分関数）が同じかを [`super::motions`] で確かめる。
//!
//! | 境界の積分 | 中の積分の中身 |
//! |---|---|
//! | $\oint_{\partial D}P\,dx$・$\oint_{\partial D}Q\,dy$ | $-P_y$・$Q_x$ |
//! | $\oint_{\partial D}\mathbf F\cdot\mathbf n\,ds$ | $\nabla\cdot\mathbf F$ |
//! | $\iint_{\partial V}\mathbf F\cdot d\mathbf S$・法線 $\mathbf n$ の 1 次式 $g(\mathbf n)\,dS$ | $\nabla\cdot\mathbf F$・$\sum_k\partial_kg(\mathbf e_k)$ |
//! | $\oint_{\partial S}\mathbf F\cdot d\mathbf r$ | 流束の中身 $\nabla\times\mathbf F$ |
//!
//! 領域はどれでもよいので、中身がどこかの点で違えば、その点の近くの小さい領域で左右が違う。領域を決める行が一覧にあれば、今までの道で計算する

use super::motions::{judged, Ask};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::{bare, matching, split};
use crate::views::unwritten;

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Kind {
    Plane,
    Volume,
    /// 面を通る流束（中身はベクトル）
    Flux,
}

/// 中の積分 1 つ: 領域・種類・中身の文（係数つき）
struct Piece {
    region: String,
    kind: Kind,
    body: String,
}

pub(super) struct World<'a> {
    sheet: &'a Sheet<'a>,
    line: &'a str,
    notes: Vec<String>,
    flat: bool,
    /// 平面の領域の名前
    planes: Vec<String>,
}

/// 法線 n に入れる単位ベクトルの名前と、その行
pub(super) const UNITS: [(&str, &str); 3] = [("{unita}", "{unita}=(1,0,0)"), ("{unitb}", "{unitb}=(0,1,0)"), ("{unitc}", "{unitc}=(0,0,1)")];

const CURVES: [&str; 4] = ["C", "Gamma", "gamma", "L"];

/// 括弧の外の + − で分けた項
pub(super) fn terms(text: &str) -> Vec<(bool, String)> {
    let Some(s) = Scan::new(text) else { return Vec::new() };
    let mut out = Vec::new();
    let (mut plus, mut from, mut depth) = (true, 0, 0i32);
    for k in 0..s.len_tokens() {
        let t = s.tok(k);
        match t {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sub) => depth += 1,
            Some(Tok::RParen | Tok::RBracket | Tok::RMat) => depth -= 1,
            Some(Tok::Plus | Tok::Minus) if depth == 0 => {
                let before = s.chars(from, s.start(k));
                let unary = before.trim().is_empty() || matches!(s.tok(k - 1), Some(Tok::Star | Tok::Slash | Tok::Caret));
                if unary && !before.trim().is_empty() {
                    continue;
                }
                if !before.trim().is_empty() {
                    out.push((plus, before.trim().to_string()));
                    plus = true;
                }
                plus = plus == (t == Some(&Tok::Plus));
                from = s.end(k);
            }
            _ => {}
        }
    }
    let last = s.chars(from, s.len());
    if !last.trim().is_empty() {
        out.push((plus, last.trim().to_string()));
    }
    out
}

impl<'a> World<'a> {
    pub(super) fn new(sheet: &'a Sheet<'a>, line: &'a str, flat: bool) -> World<'a> {
        World { sheet, line, notes: Vec::new(), flat, planes: Vec::new() }
    }

    fn undefined(&self, name: &str) -> bool {
        !self.sheet.params.contains_key(name) && !self.sheet.lines.iter().any(|l| l.trim() != self.line && crate::generic::left_name(l).as_deref() == Some(name))
    }

    /// 領域の文を、中の領域の名前と、境界かに
    fn region(&mut self, text: &str) -> Option<(String, bool)> {
        let t = text.trim();
        let inner = t.strip_prefix("∂(").and_then(|t| t.strip_suffix(')')).or_else(|| t.strip_prefix('∂'));
        if let Some(r) = inner {
            let r = unwritten(r.trim());
            return (Scan::new(&r)?.len_tokens() == 1 && self.undefined(&r)).then_some((r, true));
        }
        let n = unwritten(t);
        if Scan::new(&n)?.len_tokens() != 1 {
            return None;
        }
        // C=∂D の行
        for l in self.sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != self.line) {
            let Some((_, b)) = l.split_once('=').filter(|(a, _)| unwritten(a.trim()) == n) else { continue };
            return if b.trim().starts_with('∂') { self.region(b) } else { None };
        }
        if !self.undefined(&n) {
            return None;
        }
        // 領域 D・S と並んだ曲線 C は、その境界
        let has = |r: &str| self.line.contains(&format!("∈{r};")) && self.undefined(r);
        let of = if CURVES.contains(&n.as_str()) { ["D", "S", "R", "A"].into_iter().find(|r| has(r)) } else if n == "S" && !self.line.contains("∂(S)") && !CURVES.iter().any(|c| has(c)) { ["V", "D", "B"].into_iter().find(|r| has(r) && self.line.contains(&format!("(x,y,z)∈{r};"))) } else { None };
        if let Some(r) = of {
            let note = format!("{} は {r} の境界（正の向き）と読みました", crate::expand::screen_name(&n));
            if !self.notes.contains(&note) {
                self.notes.push(note);
            }
            return Some((r.to_string(), true));
        }
        Some((n, false))
    }

    /// 1 次結合を、中の積分の並びに。0 の項は落とす
    fn linear(&mut self, text: &str, factor: &str, out: &mut Vec<Piece>) -> Option<()> {
        for (plus, t) in terms(bare(text)) {
            let sign = if plus { "" } else { "-" };
            if t == "0" {
                continue;
            }
            let at = t.find("@intset(").or_else(|| t.find("abs("))?;
            // 前に括弧が開いていれば、その括弧の前までが係数
            let mut depth = 0usize;
            let mut first = None;
            for (k, c) in t[..at].char_indices() {
                match c {
                    '(' => {
                        if depth == 0 {
                            first = Some(k);
                        }
                        depth += 1;
                    }
                    ')' => depth = depth.checked_sub(1)?,
                    _ => {}
                }
            }
            if depth > 0 {
                let open = first?;
                let end = open + matching(&t[open..])?;
                let after = t[end + 1..].trim();
                let scale = self.scale(&t[..open], after)?;
                self.linear(&t[open..=end], &format!("{factor}*({sign}{scale})"), out)?;
                continue;
            }
            let size = !t[at..].starts_with('@');
            let open = at + if size { "abs".len() } else { "@intset".len() };
            let end = open + matching(&t[open..])?;
            let inside = &t[open + 1..end];
            if size {
                // 領域の大きさ |D|・|V|
                let (region, edge) = self.region(inside)?;
                if edge || region.len() != 1 || !region.starts_with(|c: char| c.is_ascii_uppercase()) {
                    return None;
                }
                let scale = self.scale(&t[..at], &t[end + 1..])?;
                let kind = if self.planes.contains(&region) { Kind::Plane } else { Kind::Volume };
                out.push(Piece { region, kind, body: format!("{factor}*({sign}{scale})") });
                continue;
            }
            let rest = t[end + 1..].trim_start();
            let last = matching(rest).filter(|_| rest.starts_with('('))?;
            let body = bare(&rest[..=last]).to_string();
            let scale = self.scale(&t[..at], &rest[last + 1..])?;
            let piece = self.inner(inside, &body)?;
            out.push(Piece { body: format!("{factor}*({sign}{scale})*({})", piece.body), ..piece });
        }
        Some(())
    }

    /// 積分の前後の係数（場や座標の無い式だけ）
    fn scale(&self, before: &str, after: &str) -> Option<String> {
        let (before, after) = (before.trim().trim_end_matches('*'), after.trim());
        if !after.is_empty() && !after.starts_with('/') {
            return None;
        }
        let t = format!("{}{after}", if before.trim().is_empty() { "1" } else { before });
        let moving = Scan::new(&t)?.names().iter().any(|n| matches!(n.as_str(), "x" | "y" | "z" | "f" | "g" | "u" | "v") || n.starts_with("vec_"));
        (!moving).then_some(t)
    }

    /// `(x,y),(x,y)∈∂(D); {d_x}` の積分を、中の積分に
    fn inner(&mut self, inside: &str, body: &str) -> Option<Piece> {
        let (place, marks) = inside.rsplit_once(';')?;
        let (_, region) = place.rsplit_once('∈')?;
        let (region, edge) = self.region(region)?;
        if self.planes.contains(&region) {
            self.flat = true;
        }
        let (kind, body) = self.opened(edge, marks, body)?;
        Some(Piece { region, kind, body })
    }

    /// 領域の境界（`edge`）か中の積分の、中の積分の種類と中身
    pub(super) fn opened(&mut self, edge: bool, marks: &str, body: &str) -> Option<(Kind, String)> {
        let marks: Vec<&str> = marks.split(',').map(str::trim).collect();
        let plain = format!("({body})");
        let normal = Scan::new(body)?.names().iter().any(|n| n == "vec_n") || body.contains("@diff(n)");
        Some(match (edge, marks.as_slice()) {
            (true, ["{d_x}"]) if !normal => (Kind::Plane, format!("(-(@diff(y) {plain}))")),
            (true, ["{d_y}"]) if !normal => (Kind::Plane, format!("(@diff(x) {plain})")),
            (true, ["{vec}", "{d_n}"]) => (Kind::Plane, format!("(@div {plain})")),
            (true, ["{vec}", "{d_r}" | "{d_s}"]) => (Kind::Flux, format!("(@rot {plain})")),
            (true, ["{vec}", "{d_S}"]) => (Kind::Volume, format!("(@div {plain})")),
            (true, ["{d_S}" | "{d_s}"]) if normal => {
                let flat = marks == ["{d_s}"] || self.flat;
                let axes: &[&str] = if flat { &["x", "y"] } else { &["x", "y", "z"] };
                let sum: Vec<String> = axes.iter().enumerate().map(|(k, a)| {
                    let unit = UNITS[k].0;
                    format!("(@diff({a}) ({}))", body.replace("@diff(n)", &format!("@diff({a})")).replace("{vec_n}", unit))
                }).collect();
                (if flat { Kind::Plane } else { Kind::Volume }, format!("({})", sum.join("+")))
            }
            (false, ["{d_V}"] | ["{d_x}", "{d_y}", "{d_z}"]) if !normal => (Kind::Volume, plain),
            (false, ["{d_A}"] | ["{d_x}", "{d_y}"]) if !normal => (Kind::Plane, plain),
            (false, ["{vec}", "{d_S}"]) => (Kind::Flux, plain),
            _ => return None,
        })
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    if !line.contains("@intset(") || !line.contains('=') || line.contains(['⇒', '⇔', '∨', '∧', '¬', '≠', '<', '>', '≤', '≥', '⦃', '[', '∪', '∩', '∖']) {
        return Ok(None);
    }
    Ok(crate::expand::isolated(|| told(line, sheet, notes)))
}

fn told(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(line)?;
    let at = s.find_outside(|t| *t == Tok::Rel(Rel::Eq))?;
    let (l, r) = (s.until(at), s.from(at + 1));
    if r.contains('=') {
        return None;
    }
    // 平面の領域: 線素 dx・dy と、面積 dA・dxdy
    let mut planes = Vec::new();
    for part in line.split("@intset(").skip(1) {
        let Some((place, marks)) = part.split_once(')').and(part.split_once(';')) else { continue };
        let marks = marks.trim_start();
        let flat = ["{d_x})", "{d_y})", "{d_A})", "{d_x},{d_y})", "{vec},{d_n})"].iter().any(|m| marks.starts_with(m));
        if let Some((_, region)) = place.rsplit_once('∈').filter(|_| flat) {
            planes.push(unwritten(region.trim().trim_start_matches("∂(").trim_start_matches('∂').trim_end_matches(')').trim()));
        }
    }
    let flat = !planes.is_empty();
    let mut w = World { sheet, line, notes: Vec::new(), flat, planes };
    let (mut left, mut right) = (Vec::new(), Vec::new());
    w.linear(&l, "1", &mut left)?;
    w.linear(&r, "1", &mut right)?;
    let first = left.iter().chain(&right).next()?;
    let region = first.region.clone();
    if left.iter().chain(&right).any(|p| p.region != region) {
        return None;
    }
    // 平面の上の循環 ∮F·dr は、∇×F の 3 番目の成分
    let kinds: Vec<Kind> = left.iter().chain(&right).map(|p| p.kind).collect();
    let mixed = kinds.contains(&Kind::Flux) && kinds.contains(&Kind::Plane);
    if kinds.contains(&Kind::Volume) && kinds.iter().any(|k| *k != Kind::Volume) {
        return None;
    }
    let side = |v: &[Piece]| -> String {
        if v.is_empty() {
            return "0".into();
        }
        v.iter().map(|p| if mixed && p.kind == Kind::Flux { format!("(({})*(0,0,1))", p.body) } else { p.body.clone() }).collect::<Vec<_>>().join("+")
    };
    let claim = format!("{}={}", side(&left), side(&right));
    let v = judged(&Ask { row: line, before: UNITS.iter().filter(|u| claim.contains(u.0)).map(|u| u.1.to_string()).collect(), claims: vec![claim], poisson: false, space: true, flat: w.flat && !mixed, alone: true, raw: false }, sheet).filter(|v| v.unknown.is_none())?;
    let name = match kinds[0] {
        _ if mixed => "ストークスの定理",
        Kind::Plane => "グリーンの定理",
        Kind::Volume => "ガウスの発散定理",
        Kind::Flux => "ストークスの定理",
    };
    let inside = split(line, |c| c == '=').iter().any(|t| t.contains("∂(")) || !w.notes.is_empty() || sheet.lines.iter().any(|l| l.contains("=∂"));
    notes.extend(w.notes);
    if inside {
        notes.push(format!("境界の上の積分を、{name}で {region} の中の積分に直して比べました"));
    }
    let kind = match v.broken {
        None => format!("成り立つ（真）。境界がなめらかな（区分的でもよい）どの {region} と、微分できるどの関数でも、左右の中身が等しくなります"),
        Some(why) => format!("一般には成り立たない（偽）。{region} の中の積分に直した中身が違います: {why}（この点の近くの小さい {region} で、左右の積分が違います）"),
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
