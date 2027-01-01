//! 微分形式の積分（文書 36 の RG2・文書 39 の D2・WF2b）: `@intset(範囲; {form})(式)` を、今までの積分の和に書き直す。
//!
//! 1. 中身の型を決める: 形式・密度 $\lvert\omega\rvert$・数（区間の上なら、1 つに決まる変数の d を補う）
//! 2. 範囲を読む（[`Range`]）: 平面・空間の集合、媒介変数の集合、写像の行 $\gamma(t)=\dots$、区間の直積 $[0,1]^n$
//! 3. 座標が x, y, z の範囲は、係数ごとの今までの積分（$\int P\,dx$・$\iint f\,dx\,dy$・$\iint(P,Q,R)\cdot d\mathbf S$）の和に。
//!    ほかは、範囲を写像で表して引き戻し、媒介変数の上の普通の重積分に（$\int_\gamma\omega=\int\gamma^*\omega$）
//!
//! 次数と範囲の次元が合わなければ、そう言って断る（0 と答えない）。

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::algebra::{ordered, Coord, Form};
use super::operate::{engine_text, Map};
use super::read::{glue, step, Book, Text, DEEP};
use crate::parser::{Rel, Tok};

/// 積分の範囲
#[derive(Debug, Clone, Default)]
pub(super) struct Range {
    /// 点の成分の数（座標の空間の次元）
    pub n: usize,
    /// 範囲の次元（分からなければ None）
    pub dims: Option<usize>,
    /// 点の文字（集合 `⦃(q,p)∣…⦄` の q, p）か、媒介変数
    pub vars: Vec<String>,
    /// 点を媒介変数の式で書いた範囲の成分
    pub comps: Option<Vec<String>>,
    /// 条件の文
    pub conds: Vec<String>,
    /// 区間の直積なら、その端
    pub sides: Option<Vec<(String, String)>>,
    /// 写像の行 `γ(t)=…` を、範囲に書いた
    pub path: bool,
}

const HEAD: &str = "@intset(";
const NO_VARIABLE: &str = "積分の変数を dx のように書いてください（微分形式の名前なら、ω = x dy − y dx のように行で決めてください）";

/// 文字の並び `chars` の `(` に合う閉じ括弧
fn matching(chars: &[char], open: usize) -> Option<usize> {
    crate::views::matching(chars, open)
}

/// 全体を包む括弧を外した文
pub(super) fn bare(text: &str) -> &str {
    let t = text.trim();
    let chars: Vec<char> = t.chars().collect();
    if chars.first() == Some(&'(') && matching(&chars, 0) == Some(chars.len() - 1) {
        let inner = &t[1..t.len() - 1];
        if crate::views::split_args(inner).is_some_and(|v| v.len() == 1) {
            return bare(inner);
        }
    }
    t
}

impl Book<'_> {
    /// 微分形式の積分 `@intset(範囲; {form})(ω)`・`@intset(範囲; {d_omega})(1)` を、係数ごとの積分の和に
    pub(super) fn integrals(&self, source: &str) -> Result<Option<String>, String> {
        let mut out = String::new();
        let mut rest = source;
        let mut changed = false;
        while let Some(at) = rest.find(HEAD) {
            let (before, tail) = rest.split_at(at);
            out.push_str(before);
            let chars: Vec<char> = tail.chars().collect();
            let open = HEAD.len() - 1;
            let whole = matching(&chars, open).and_then(|close| {
                let body = (close + 1..chars.len()).find(|k| chars[*k] != ' ').filter(|k| chars[*k] == '(')?;
                Some((close, body, matching(&chars, body)?))
            });
            let Some((close, body, end)) = whole else {
                out.push_str(HEAD);
                rest = &tail[HEAD.len()..];
                continue;
            };
            let head: String = chars[open + 1..close].iter().collect();
            let inner: String = chars[body + 1..end].iter().collect();
            let len: usize = chars[..=end].iter().map(|c| c.len_utf8()).sum();
            match self.integral(&head, &inner)? {
                Some(t) => {
                    out.push_str(&t);
                    changed = true;
                }
                None => {
                    // 中身の中の積分も見る
                    out.push_str(&format!("{HEAD}{head})({})", self.integrals(&inner)?.inspect(|_| changed = true).unwrap_or(inner)));
                }
            }
            rest = &tail[len..];
        }
        out.push_str(rest);
        Ok(changed.then_some(out))
    }

    fn integral(&self, head: &str, body: &str) -> Result<Option<String>, String> {
        // 複素の形式（[`super::complex`]）: z で書いた範囲と、平面の範囲の上の f dz
        if let Some((head, body)) = self.planar(head, body)? {
            return self.integral(&head, &body);
        }
        let Some((region, marks)) = head.rsplit_once(';') else { return Ok(None) };
        let marks: Vec<&str> = marks.split(',').map(str::trim).collect();
        let rev = marks.contains(&"{rev}");
        // 鎖の和・-C・∂∂M・4 次元の箱の境界など（文書 39 の WF3）
        if let Some(text) = self.over_chain(region, &marks, body)? {
            return Ok(Some(text));
        }
        let range = self.range(region, 0).map(|r| match r.comps.as_deref() {
            Some([c]) if r.path => self.two_parts(c).map_or(r.clone(), |(x, y)| Range { n: 2, comps: Some(vec![x, y]), ..r.clone() }),
            _ => r,
        });
        let mut density = false;
        // f vol_M と書いた積分は、d の無い ∫_M f と同じ（[`super::volume`]）
        let plain = if marks.contains(&"{form}") { super::volume::stripped(body) } else { None };
        let body = plain.as_deref().unwrap_or(body);
        let form = if marks.contains(&"{form}") {
            if let Some((c, f)) = self.unsigned(body)? {
                density = true;
                f.scaled(&c)
            } else if self.is_form(body) {
                self.read(body)?
            } else {
                match range.as_ref().filter(|r| r.n == 1 && r.dims == Some(1)) {
                    Some(_) => {
                        let v = if self.still(body) { self.plainly_dx() } else { self.variable(body)? };
                        let t = Text::read(body).ok_or("積分の中身を読めません")?;
                        Form::single(Coord::named(&v)).scaled(&self.coefficient(&t, 0, t.toks.len()))
                    }
                    // 範囲の次元に合わせて、標準の長さ・面積・体積を補う
                    None => {
                        let t = Text::read(body).ok_or("積分の中身を読めません")?;
                        let names = names_of(&t);
                        // 決めていない大文字・ギリシャ文字 1 つは、決め忘れた形式の名前
                        if let ([v], 1) = (&names[..], t.toks.len()) {
                            if Coord::standard(v).is_none() && self.sides(v).is_none() && !self.params.contains_key(v) {
                                return Err(NO_VARIABLE.into());
                            }
                        }
                        if let Some(sum) = self.point_sum(region, &t)? {
                            return Ok(Some(sum));
                        }
                        let (region, mark) = self.standard_element(region, range.as_ref())?;
                        let rev = if rev && mark == "{d_S}" { ",{rev}" } else { "" };
                        return Ok(Some(format!("({HEAD}{region}; {mark}{rev})({}))", self.coefficient(&t, 0, t.toks.len()))));
                    }
                }
            }
        } else {
            let names: Vec<&str> = marks.iter().filter_map(|m| m.strip_prefix("{d_")?.strip_suffix('}')).collect();
            let [name] = names[..] else { return Ok(None) };
            // 空間の集合の名前に、体積の要素 dV を 1 つの ∫ で
            if name == "V" && self.named(name, 0).is_none() {
                let solid = range.as_ref().is_some_and(|r| r.n == 3 && r.dims == Some(3) && region.trim_start().starts_with("(x,y)"));
                return Ok(solid.then(|| format!("{HEAD}{}; {})({body})", region.replace("(x,y)", "(x,y,z)"), marks.join(","))));
            }
            let right = match self.named(name, 0) {
                Some(right) => right.to_string(),
                None => match self.function_of(name, region) {
                    // 数直線の上の 1 変数の関数の dF は、跳び・カントール関数も入る増分で積む（文書 41 の CG1）
                    Some((_, None)) if !rev && range.as_ref().is_none_or(|r| r.n == 1) && self.sides(name).is_some_and(|(args, _)| args.len() == 1) => return Ok(None),
                    Some((right, None)) => right,
                    Some((right, Some(text))) => {
                        let d = self.derivative(&self.read(&right)?)?.scaled(body);
                        let v = text.split(',').next().unwrap_or_default().trim().to_string();
                        let c = d.terms.values().next().cloned().unwrap_or_else(|| "0".into());
                        let minus = if rev { "-" } else { "" };
                        return Ok(Some(format!("({minus}{HEAD}{text}; {{d_{v}}})({c}))")));
                    }
                    None => return Ok(None),
                },
            };
            let d = self.derivative(&self.read(&right)?)?.scaled(body);
            // 面の次元と合わない dA・dS は、形式の外微分でなく面積の要素（文書 39 の D5）
            if matches!(name, "A" | "S" | "V") && range.as_ref().and_then(|r| r.dims).is_some_and(|k| k != d.degree) {
                return Ok(None);
            }
            d
        };
        if form.tensor {
            return Err("⊗ でできた式は、向きが決まらないので積分できません（∧ で書いた微分形式にしてください）".into());
        }
        if form.mixed {
            let degrees: Vec<String> = form.degrees().iter().map(usize::to_string).collect();
            return Err(format!("次数の混じった形式（{} 次）は積分できません。範囲の次元と同じ次数の項だけにしてください", degrees.join("・")));
        }
        if let Some(k) = range.as_ref().and_then(|r| r.dims).filter(|k| *k != form.degree) {
            if !(form.terms.is_empty() && form.degree > 0) {
                return Err(format!("範囲は {k} 次元なので、{k} 次の形式を積分します（中身は {} 次の形式です）", form.degree));
            }
        }
        // 複素の係数は、実部と虚部を別々に積分する
        if let Some(halves) = self.halves(&form)?.filter(|_| !density) {
            return self.by_halves(region, halves, |head, body| self.integral(head, body), rev).map(Some);
        }
        let axes = |n: usize| self.used(&form).iter().all(|c| c.axis().is_some_and(|a| a < n));
        match &range {
            Some(r) if r.path || r.n > 3 || r.n == 1 || r.comps.is_some() && !axes(r.n) || r.sides.is_some() && (!region.trim_start().starts_with("(x") || !axes(r.n)) => {
                return self.over_map(&form, r, rev, density).map(Some);
            }
            Some(r) if !axes(r.n) => {
                // 点の文字が q, p などの集合: 集合の点の並びと同じ順に、x, y, z へ
                let own: Vec<Coord> = r.vars.iter().map(|v| Coord::named(v)).collect();
                let target = if self.used(&form).iter().all(|c| own.contains(c)) { own } else { self.ambient(&form, r.n)? };
                let names: Vec<String> = ["x", "y", "z"][..r.n].iter().map(|s| s.to_string()).collect();
                let moved = self.pulled_to(&form, &Map { args: names.clone(), comps: names, conds: Vec::new() }, &target)?;
                return self.by_axes(&moved, region, rev, density).map(Some);
            }
            _ => {}
        }
        if !axes(3) {
            return Err("微分形式の積分の範囲の座標と、形式の座標の対応が決まりません（範囲を {(x, y) | …} のように、形式と同じ文字で書いてください）".into());
        }
        self.by_axes(&form, region, rev, density).map(Some)
    }

    /// 座標が x, y, z の形式の積分を、係数ごとの今までの積分に
    fn by_axes(&self, form: &Form, region: &str, rev: bool, density: bool) -> Result<String, String> {
        let points = self.region(region);
        let key = |axes: &[usize]| axes.iter().map(|k| Coord::named(["x", "y", "z"][*k])).collect::<Vec<_>>();
        let named = |k: usize| form.coords().contains(&key(&[k])[0]);
        // 範囲の座標の数。分からなければ、形式に出る文字から
        let solid = points.as_ref().map_or(named(2) || form.degree == 3, |p| p.1 == 3) || named(2);
        let region = match points {
            Some((text, _)) if solid => text.replace("(x,y)", "(x,y,z)"),
            Some((text, _)) => text,
            None => region.trim().to_string(),
        };
        let minus = if rev { ",{rev}" } else { "" };
        let get = |axes: &[usize]| form.terms.get(&key(axes)).cloned();
        let one = |marks: &str, c: &str| format!("@intset({region}; {marks})({c})");
        if density && !(form.degree == 3 || form.degree == 2 && !solid) {
            return Err("向きの無い密度 |ω| は、平面の領域か立体の上で積分してください（曲線なら ds、曲面なら dS）".into());
        }
        let signed = |c: String| if density { format!("abs({c})") } else if rev { format!("-({c})") } else { c };
        let parts: Vec<String> = match form.degree {
            1 => (0..3).filter_map(|k| Some(one(&format!("{{d_{}}}{minus}", ["x", "y", "z"][k]), &get(&[k])?))).collect(),
            2 if solid => {
                // P dy∧dz + Q dz∧dx + R dx∧dy = (P, Q, R)·dS
                let part = |key: [usize; 2], flip: bool| get(&key).map_or("0".to_string(), |c| if flip { format!("-({c})") } else { c });
                vec![one(&format!("{{vec}},{{d_S}}{minus}"), &format!("({},{},{})", part([1, 2], false), part([0, 2], true), part([0, 1], false)))]
            }
            // 平面の領域・立体は、dx∧dy・dx∧dy∧dz の向き。逆の向きなら符号を変える
            2 => get(&[0, 1]).map(|c| one("{d_x},{d_y}", &signed(c))).into_iter().collect(),
            3 => get(&[0, 1, 2]).map(|c| one("{d_x},{d_y},{d_z}", &signed(c))).into_iter().collect(),
            _ => Vec::new(),
        };
        Ok(match parts.as_slice() {
            [] => "0".to_string(),
            [p] => format!("({p})"),
            _ => format!("({})", parts.join("+")),
        })
    }

    /// 範囲を写像で表して引き戻し、媒介変数の上の重積分に
    fn over_map(&self, form: &Form, r: &Range, rev: bool, density: bool) -> Result<String, String> {
        let (names, sides, pulled) = match (&r.comps, &r.sides) {
            (Some(comps), _) => {
                let m = Map { args: r.vars.clone(), comps: comps.clone(), conds: Vec::new() };
                (r.vars.clone(), None, self.pulled(form, &m)?)
            }
            (None, Some(sides)) => {
                let names = self.ambient(form, r.n)?;
                (names.iter().map(Coord::name).collect(), Some(sides), form.clone())
            }
            (None, None) => return Err("4 次元以上の範囲は、区間の直積 [0,1]^4 か、媒介変数の式の集合で書いてください".into()),
        };
        // 範囲の向きは、媒介変数（区間の直積なら座標）を書いた順
        let order: Vec<Coord> = names.iter().map(|n| Coord::named(n)).collect();
        let Some((key, odd)) = ordered(&order, &[]) else { return Err("範囲の媒介変数の名前が重なっています".into()) };
        let Some(c) = pulled.terms.get(&key) else { return Ok("0".into()) };
        let c = if density { format!("abs({c})") } else if odd != rev { format!("-({c})") } else { c.clone() };
        let written: Vec<String> = order.iter().map(Coord::written).collect();
        let conds: Vec<String> = match sides {
            Some(s) => written.iter().zip(s).map(|(v, (a, b))| format!("{a}<={v}<={b}")).collect(),
            None => r.conds.clone(),
        };
        if names.len() <= 3 {
            let point = if let [v] = &written[..] { v.clone() } else { format!("({})", written.join(",")) };
            let marks: Vec<String> = names.iter().map(|v| format!("{{d_{v}}}")).collect();
            return Ok(format!("({HEAD}{point},{}; {})({c}))", conds.join(","), marks.join(",")));
        }
        self.nested(&written, &conds, sides, &c)
    }

    /// 4 重以上の積分: 区間の上の累次積分。式のまま計算できれば、その値
    fn nested(&self, names: &[String], conds: &[String], sides: Option<&Vec<(String, String)>>, c: &str) -> Result<String, String> {
        let ends = match sides {
            Some(s) => s.clone(),
            None => names.iter().map(|v| ends_of(v, conds)).collect::<Option<Vec<_>>>().ok_or("4 重以上の積分は、媒介変数ごとの範囲を 0 ≤ t ≤ 1 の形で書いてください")?,
        };
        let text = names.iter().zip(&ends).rev().fold(format!("({c})"), |inner, (v, (a, b))| format!("(@int({v},{a},{b}){inner})"));
        if let crate::exact::Outcome::Found(t) = crate::exact::evaluate(&text, self.params).outcome {
            if let Some(value) = engine_text(&t) {
                return Ok(format!("({value})"));
            }
        }
        // 式のまま計算できなければ、数値で
        if let Some(sides) = sides {
            let set = sides.iter().map(|(a, b)| format!("[{a},{b}]")).collect::<Vec<_>>().join("×");
            let form = Form { degree: names.len(), terms: [(names.iter().map(|n| Coord::named(&crate::views::unwritten(n))).collect::<std::collections::BTreeSet<_>>().into_iter().collect(), c.to_string())].into(), ..Default::default() };
            if let Some(value) = self.over_box(&form, &set)? {
                return Ok(value);
            }
        }
        Err(format!("{} 重の積分は、式のまま計算できる中身だけです（この中身の原始関数が見つかりません）", names.len()))
    }

    // ---- 範囲 ----

    /// 範囲の文 `(x,y),条件`・`(x,y),(x,y)∈D`・`x,1<=x<=2`・`[0,1]×[0,2]`
    pub(super) fn range(&self, text: &str, depth: usize) -> Option<Range> {
        if let Some(sides) = self.boxes(text, depth) {
            return Some(boxed(sides));
        }
        let parts = crate::views::split_args(text)?;
        let point = parts.first()?.text.clone();
        let conds: Vec<String> = parts[1..].iter().map(|p| p.text.clone()).collect();
        self.described(&point, conds, depth)
    }

    /// 点と条件の範囲
    pub(super) fn described(&self, point: &str, conds: Vec<String>, depth: usize) -> Option<Range> {
        let plain = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        if let [c] = &conds[..] {
            if let Some((left, set)) = split_member(c) {
                if plain(&left) == plain(point) {
                    let own = |r: Range| {
                        // 名前の無い点の文字は、集合の行の文字か、書いた文字
                        let written = Text::read(point).map(|t| names_of(&t)).unwrap_or_default();
                        if r.vars.is_empty() && written.len() == r.n { Range { vars: written, ..r } } else { r }
                    };
                    return self.set_range(&set, depth + 1).map(own);
                }
            }
        }
        let t = Text::read(point)?;
        let n = t.toks.len();
        let comps: Vec<String> = match t.tok(0)? {
            Tok::LParen if t.close(0) == Some(n - 1) => t.split(1, n - 1, &Tok::Comma).into_iter().map(|(a, b)| t.slice(a, b)).collect(),
            _ => vec![point.trim().to_string()],
        };
        let words: Vec<String> = comps.iter().filter_map(|c| Text::read(c).filter(|t| t.toks.len() == 1)?.var(0).map(String::from)).collect();
        let distinct = words.len() == comps.len() && (1..words.len()).all(|i| !words[..i].contains(&words[i]));
        let known = |v: &str| self.params.contains_key(v) || self.sides(v).is_some();
        let equalities = conds.iter().map(|c| equalities(c)).sum::<Option<usize>>();
        if distinct {
            let dims = equalities.and_then(|e| comps.len().checked_sub(e));
            return Some(Range { n: comps.len(), dims, vars: words, conds, ..Default::default() });
        }
        // 媒介変数: 条件に出てくる順で、点の式に出てくる文字
        let used: Vec<String> = comps.iter().filter_map(|c| Text::read(c)).flat_map(|t| names_of(&t)).collect();
        let mut vars: Vec<String> = Vec::new();
        for v in conds.iter().filter_map(|c| Text::read(c)).flat_map(|t| names_of(&t)) {
            if used.contains(&v) && !vars.contains(&v) && !known(&v) {
                vars.push(v);
            }
        }
        let dims = equalities.filter(|e| *e == 0).map(|_| vars.len());
        Some(Range { n: comps.len(), dims, vars, comps: Some(comps), conds, ..Default::default() })
    }

    /// 集合の文（名前・`⦃…∣…⦄`・`∂(D)`・区間の直積・写像の名前）の範囲
    pub(super) fn set_range(&self, set: &str, depth: usize) -> Option<Range> {
        if depth >= DEEP {
            return None;
        }
        let set = bare(set);
        if let Some(inner) = set.strip_prefix('∂') {
            let r = self.set_range(inner, depth + 1)?;
            return Some(Range { n: r.n, dims: r.dims?.checked_sub(1), vars: r.vars, ..Default::default() });
        }
        if let Some(inner) = set.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')) {
            let [point, conds] = &crate::views::split_outside(inner, '∣')?[..] else { return None };
            let conds = crate::views::split_args(&conds.text)?.into_iter().flat_map(|c| conjuncts(&c.text)).collect();
            return self.described(&point.text, conds, depth + 1);
        }
        if let Some(sides) = self.boxes(set, depth) {
            return Some(boxed(sides));
        }
        let name = crate::views::unwritten(set);
        if crate::views::written(&name) != set {
            return None;
        }
        let (args, right) = self.sides(&name)?;
        if args.is_empty() {
            return self.set_range(right, depth + 1);
        }
        let m = self.map(&name, depth)?;
        let mut conds = m.conds;
        if conds.is_empty() && m.args.len() == 1 {
            // 複素積分の経路の行 γ(t)=… と同じ約束
            crate::expand::add_note(&format!("{} は 0 ≤ {} ≤ 2π の範囲と読みました", crate::expand::screen_name(&name), crate::expand::screen_name(&m.args[0])));
            conds.push(format!("0<={}<=2*pi", crate::views::written(&m.args[0])));
        }
        (!conds.is_empty()).then(|| Range { n: m.comps.len(), dims: Some(m.args.len()), vars: m.args, comps: Some(m.comps), conds, sides: None, path: true })
    }

    /// 区間の直積 `[0,1]×[a,b]`・`[0,1]^(4)`・ℝ^(2) の端
    pub(super) fn boxes(&self, text: &str, depth: usize) -> Option<Vec<(String, String)>> {
        let text = bare(text);
        if depth >= DEEP || text.is_empty() || text.contains(['∣', '∈', ';']) {
            return None;
        }
        let factors = crate::views::split_outside(text, '×')?;
        if factors.len() > 1 {
            return factors.iter().map(|f| self.boxes(&f.text, depth + 1)).collect::<Option<Vec<_>>>().map(|v| v.concat());
        }
        let t = Text::read(text)?;
        let n = t.toks.len();
        // 冪 [0,1]^(4)
        if let [cut] = t.outside(0, n, |k| t.toks[k].tok == Tok::Caret)[..] {
            let times: usize = bare(&t.slice(cut + 1, n)).parse().ok().filter(|k| (1..=16).contains(k))?;
            let one = self.boxes(&t.slice(0, cut), depth + 1)?;
            return Some(std::iter::repeat_n(one, times).flatten().collect());
        }
        match t.tok(0)? {
            Tok::LBracket | Tok::LParen if t.close(0) == Some(n - 1) && (t.tok(0) == Some(&Tok::LBracket) || t.tok(n - 1) == Some(&Tok::RBracket) || depth > 0) => {
                let [a, b] = t.split(1, n - 1, &Tok::Comma)[..] else { return None };
                (a.0 < a.1 && b.0 < b.1).then(|| vec![(t.slice(a.0, a.1), t.slice(b.0, b.1))])
            }
            Tok::Sym('ℝ') if n == 1 => Some(vec![("-∞".into(), "∞".into())]),
            Tok::Var(v) if n == 1 && !self.params.contains_key(v) => {
                let (args, right) = self.sides(v)?;
                (args.is_empty() && (right.contains('[') || right.contains('ℝ') || right.starts_with('⦃'))).then_some(())?;
                match right.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')) {
                    // A=⦃x∣x∈[0,1]⦄（新しく打った行の区間）
                    Some(inner) => {
                        let [point, cond] = &crate::views::split_outside(inner, '∣')?[..] else { return None };
                        let (left, set) = split_member(&cond.text)?;
                        (left.replace(' ', "") == point.text.replace(' ', "")).then_some(())?;
                        self.boxes(&set, depth + 1)
                    }
                    None => self.boxes(right, depth + 1),
                }
            }
            _ => None,
        }
    }

    /// 範囲の文 `(x,y),条件` と、点の座標の数。名前の集合 `(x,y),(x,y)∈D`・`∈∂(D)` なら、その定義の点の数
    fn region(&self, text: &str) -> Option<(String, usize)> {
        let text = text.trim();
        let chars: Vec<char> = text.chars().collect();
        let end = matching(&chars, 0)?;
        let point: String = chars[..=end].iter().filter(|c| **c != ' ').collect();
        let written = point.split(',').count();
        let rest: String = chars[end + 1..].iter().collect();
        let member = rest.trim_start_matches(',').trim().strip_prefix(&point).and_then(|r| r.trim().strip_prefix('∈'));
        let count = member.and_then(|s| self.set_range(s, 0)).map(|r| r.n);
        Some((format!("{point}{rest}"), count.unwrap_or(written)))
    }

    // ---- 中身 ----

    /// 向きの無い密度 `f |ω|`: 掛ける数の文と、絶対値の中の形式
    fn unsigned(&self, body: &str) -> Result<Option<(String, Form)>, String> {
        let open = self.opened(body);
        let body = open.as_deref().unwrap_or(body);
        let Some(t) = Text::read(body).filter(|t| t.toks.iter().any(|t| t.tok == Tok::Func(crate::functions::Func::Abs))) else { return Ok(None) };
        let n = t.toks.len();
        if t.signs(0, n).iter().any(|k| *k > 0) {
            return Ok(None);
        }
        let at = t.outside(0, n, |k| t.toks[k].tok == Tok::Func(crate::functions::Func::Abs) && t.close(k + 1).is_some_and(|e| self.formal_in(&t, k + 2, e, 0)));
        let [k] = at[..] else { return Ok(None) };
        let end = t.close(k + 1).unwrap_or(n - 1);
        let f = self.sum(&t, k + 2, end, 0)?;
        let mut c = self.coefficient(&t, 0, k);
        let tail = self.coefficient(&t, end + 1, n);
        c = match (c.trim_end_matches(['*', ' ']), tail.as_str()) {
            ("", "") => "1".into(),
            ("", t) if t.starts_with('/') => format!("1{t}"),
            ("", t) => t.trim_start_matches(['*', ' ']).into(),
            (c, "") => c.into(),
            (c, t) if t.starts_with('/') => format!("({c}){t}"),
            (c, t) => format!("({c})*({})", t.trim_start_matches(['*', ' '])),
        };
        Ok(Some((c, f)))
    }

    /// d を書いていない 1 変数の積分の、積む文字（1 つに決まるときだけ）
    pub(super) fn variable(&self, body: &str) -> Result<String, String> {
        let v = self.letter(body)?;
        crate::expand::add_note(&format!("d{} を補って読みました", crate::expand::screen_name(&v)));
        Ok(v)
    }

    /// 1 つに決まる、動く文字
    pub(super) fn letter(&self, body: &str) -> Result<String, String> {
        let mut found: Vec<String> = Vec::new();
        self.moving(body, 0, &mut found);
        match &found[..] {
            [v] => Ok(v.clone()),
            [] => Err("積分の変数を dx のように書いてください".into()),
            many => {
                let shown: Vec<String> = many.iter().map(|v| crate::expand::screen_name(v)).collect();
                Err(format!("どの文字で積むかが決まりません（{} があります）。積分の変数を d{} のように書いてください", shown.join(", "), shown[shown.len() - 1]))
            }
        }
    }

    /// 文字の無い中身（∫_{[0,2]} 1）は、数直線の標準の文字 x で
    fn plainly_dx(&self) -> String {
        crate::expand::add_note("dx を補って読みました");
        "x".into()
    }

    /// 決めていない文字（スライダー・行で決めた定数・中で束縛した文字を除く。引数を書かない関数は、その引数）
    fn moving(&self, text: &str, depth: usize, out: &mut Vec<String>) {
        let Some(t) = Text::read(text).filter(|_| depth < DEEP) else { return };
        let bound = crate::generic::Scan::new(text).map(|s| s.bound(&|v| self.params.contains_key(v) || self.sides(v).is_some())).unwrap_or_default();
        let mut add = |v: &str| {
            if !out.iter().any(|o| o == v) {
                out.push(v.to_string());
            }
        };
        let mut inner = Vec::new();
        for k in 0..t.toks.len() {
            let Some(v) = t.var(k).filter(|v| !bound.contains(*v) && !self.params.contains_key(*v)) else { continue };
            match self.sides(v) {
                Some((args, right)) if args.is_empty() => inner.push(right.to_string()),
                Some((args, _)) if t.tok(k + 1) != Some(&Tok::LParen) => args.iter().for_each(|a| add(a)),
                Some(_) => {}
                None => add(v),
            }
        }
        inner.iter().for_each(|r| self.moving(r, depth + 1, out));
    }

    /// `df` の f が引数のある関数なら、その値の文。範囲が 1 変数 `f,1<=f<=2`（画面が d の文字を変数と見たもの）なら、引数の文字に直した範囲も
    pub(super) fn function_of(&self, name: &str, region: &str) -> Option<(String, Option<String>)> {
        // 面積・弧長の要素の文字は、関数の名前にあっても要素
        if matches!(name, "s" | "l" | "r" | "S" | "A" | "V" | "sigma") || self.params.contains_key(name) {
            return None;
        }
        let (args, _) = self.sides(name).filter(|(a, _)| !a.is_empty())?;
        let written = crate::views::written(name);
        let value = format!("{written}({})", args.join(","));
        let Some((head, conds)) = region.split_once(',') else { return Some((value, None)) };
        if head.trim() != written {
            return Some((value, None));
        }
        let [v] = args[..] else { return None };
        let t = Text::read(conds)?;
        let mut out = String::new();
        (0..t.toks.len()).for_each(|k| glue(&mut out, &if t.var(k) == Some(name) { v.to_string() } else { t.slice(k, k + 1) }));
        Some((value, Some(format!("{v},{}", out.trim()))))
    }

    /// 集合の文 `C_1∪C_2; {dx}; ` の名前が、どれも平面・空間の集合か
    fn of_points(&self, text: &str) -> bool {
        let Some(t) = Text::read(text.split(';').next().unwrap_or_default()) else { return false };
        let names = names_of(&t);
        !names.is_empty() && names.iter().all(|v| !self.params.contains_key(v) && self.set_range(&crate::views::written(v), 0).is_some_and(|r| r.n > 1))
    }

    /// d を書いていない積分 `@int({auto},0,1)(式)`・`@lebint(ℝ; {dx}; {auto})(式)` の変数を決める
    pub(super) fn filled(&self, source: &str) -> Result<Option<String>, String> {
        const MARK: &str = "{auto}";
        let Some(at) = source.find(MARK) else { return Ok(None) };
        let chars: Vec<char> = source.chars().collect();
        let k = source[..at].chars().count();
        let mut depth = 0;
        let close = (k..chars.len()).find(|j| {
            depth += i32::from("([".contains(chars[*j])) - i32::from(")]".contains(chars[*j]));
            depth < 0
        });
        let body = close.and_then(|c| (c + 1..chars.len()).find(|j| chars[*j] != ' ')).filter(|j| chars[*j] == '(').and_then(|j| Some((j, matching(&chars, j)?)));
        let Some((open, end)) = body else { return Err("積分の変数を dx のように書いてください".into()) };
        let inner: String = chars[open + 1..end].iter().collect();
        // ∫√((dx)²): 1 変数の計量なら、長さ ∫√g dx
        if let Some((front, q)) = length_factor(inner.trim()).and_then(|(front, g)| Some((front, self.quadratic(&Text::read(g)?, false)?))) {
            let f = q?;
            let used = self.used(&f);
            let (Some(v), 1) = (used.first(), used.len()) else { return Err("2 変数以上の √(dx²+dy²) は、曲線の上の積分として、経路を決めて書いてください（∫_C ds）".into()) };
            let c = f.terms.values().next().cloned().unwrap_or_else(|| "0".into());
            let (head, tail): (String, String) = (chars[..open].iter().collect::<String>().replacen(MARK, &v.written(), 1), chars[end + 1..].iter().collect());
            // 長さは、端の向きによらない
            let ends: String = chars[k + MARK.chars().count()..close.unwrap_or(open)].iter().collect();
            let head = match rising(&ends) {
                Some(up) => format!("{}{}{up}{}", chars[..k].iter().collect::<String>(), v.written(), chars[close.unwrap_or(open)..open].iter().collect::<String>()),
                None => head,
            };
            let c = if c.trim() == "1" { c } else { format!("sqrt({c})") };
            let c = if front.is_empty() { c } else { format!("({front})({c})") };
            let next = format!("{head}({c}){tail}");
            self.say("√((dx)²) は、長さの要素 |dx| と読みました".into());
            return Ok(Some(self.filled(&next)?.unwrap_or(next)));
        }
        if self.is_form(&inner) || Text::read(&inner).and_then(|t| self.quadratic(&t, false)).is_some() {
            // ∫_{C∪E} ω: 平面・空間の集合どうしの和（画面は、数直線の集合と区別できない）
            if let Some(set) = source[..at].rfind("@lebint(").map(|k| (k, &source[k + "@lebint(".len()..at])).filter(|(_, s)| self.of_points(s)) {
                let region = set.1.trim_end().trim_end_matches(';').trim_end().trim_end_matches("{dx}").trim_end().trim_end_matches(';').trim();
                let tail: String = chars[end + 1..].iter().collect();
                // 曲線の集合の和 C∪E は、今までの線積分に無い。鎖の和なら計算できる
                let names = Text::read(region).map(|t| names_of(&t)).unwrap_or_default();
                if names.iter().all(|v| self.set_range(&crate::views::written(v), 0).is_some_and(|r| r.dims.is_some_and(|d| d < r.n))) && region.contains(['∪', '∩', '∖']) {
                    return Err(format!("曲線・曲面の集合の和・差の上の積分は、まだ計算できません。鎖の和（重なりは 2 度数える）なら、{} と書いてください", region.replace('∪', "+").replace('∩', "+").replace('∖', "-")));
                }
                let next = format!("{}@intset((x,y),(x,y)∈{region}; {{form}})({inner}){tail}", &source[..set.0]);
                return Ok(Some(self.filled(&next)?.unwrap_or(next)));
            }
            // ∫_ℝ ω: 1 変数の 1 次の形式なら、その係数
            let f = match Text::read(&inner).and_then(|t| self.quadratic(&t, false)) {
                Some(q) => q?,
                None => self.read(&inner)?,
            };
            if f.tensor && f.degree > 1 {
                return Err(format!("{} 階のテンソルは、線に沿って積分できません（積分できるのは 1 次の形式 f(x) dx）。長さなら √((dx)²) を積分してください", f.degree));
            }
            let used = self.used(&f);
            // ∫_0^1 d(1): 0 の形式
            if f.degree == 1 && f.terms.is_empty() && !f.tensor {
                let (head, tail): (String, String) = (chars[..open].iter().collect::<String>().replacen(MARK, "x", 1), chars[end + 1..].iter().collect());
                let next = format!("{head}(0){tail}");
                return Ok(Some(self.filled(&next)?.unwrap_or(next)));
            }
            let (1, Some(v), false) = (f.degree, used.first().filter(|_| used.len() == 1), f.mixed || f.tensor) else {
                return Err("数直線の上では、1 変数の 1 次の形式 f(x) dx を積分します".into());
            };
            let c = f.terms.values().next().cloned().unwrap_or_else(|| "0".into());
            let (head, tail): (String, String) = (chars[..open].iter().collect::<String>().replacen(MARK, &v.written(), 1), chars[end + 1..].iter().collect());
            let next = format!("{head}({c}){tail}");
            return Ok(Some(self.filled(&next)?.unwrap_or(next)));
        }
        let before: String = source[..at].to_string();
        let points = self.counted(&before)?;
        let ranged = before.trim_end().ends_with(';') || chars.get(k + MARK.len()) == Some(&',');
        let v = match &points {
            _ if ranged && self.still(&inner) => if points.is_some() { "x".into() } else { self.plainly_dx() },
            Some(_) => self.letter(&inner)?,
            None => self.variable(&inner)?,
        };
        // 引数を書かない関数の名前 f は f(x)
        let t = Text::read(&inner).ok_or("積分の中身を読めません")?;
        let value = self.coefficient(&t, 0, t.toks.len());
        let head = points.unwrap_or(before);
        let between: String = chars[k + MARK.len()..open].iter().collect();
        let tail: String = chars[end + 1..].iter().collect();
        let next = format!("{head}{}{between}({value}){tail}", crate::views::written(&v));
        Ok(Some(self.filled(&next)?.unwrap_or(next)))
    }
}

/// 全直線の積分 `@lebint(ℝ; {dx}; x)(f)` で、f が奇関数で正の側も発散するなら、その説明（無ければ None）
pub(super) fn divergence(source: &str, params: &crate::eval::Params) -> Option<String> {
    let rest = source.trim().strip_prefix("@lebint(")?;
    let chars: Vec<char> = rest.chars().collect();
    let close = {
        let mut depth = 1;
        chars.iter().position(|c| {
            depth += i32::from(*c == '(') - i32::from(*c == ')');
            depth == 0
        })?
    };
    let head: String = chars[..close].iter().collect();
    let parts: Vec<&str> = head.split(';').map(str::trim).collect();
    let ["ℝ", "{dx}", v] = parts[..] else { return None };
    let body: String = chars[close + 1..].iter().collect();
    let body = body.trim();
    let whole = body.starts_with('(') && matching(&body.chars().collect::<Vec<_>>(), 0) == Some(body.chars().count() - 1);
    let name = crate::views::unwritten(v);
    let (t, a) = crate::exact::vanish::term_with(body, params, std::slice::from_ref(&name)).ok().filter(|_| whole)?;
    let back = crate::exact::diff::subst_checked(&t, &name, &crate::exact::term::neg(crate::exact::term::Term::Sym(name.clone()))).ok()?;
    let sum = crate::exact::term::add(vec![t, back]);
    if !matches!(crate::exact::vanish::decide(&sum, &a, &[], params), crate::exact::vanish::Zero::Always(_)) {
        return None;
    }
    let half = crate::exact::evaluate(&format!("@int({v},0,∞)({body})"), params);
    matches!(half.outcome, crate::exact::Outcome::NotExist(_)).then(|| "発散します（正の部分も負の部分も無限大なので、値はありません。主値は 0）".to_string())
}

fn boxed(sides: Vec<(String, String)>) -> Range {
    Range { n: sides.len(), dims: Some(sides.len()), sides: Some(sides), ..Default::default() }
}

/// 名前の字句（重なりは 1 つ）
pub(super) fn names_of(t: &Text) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in (0..t.toks.len()).filter_map(|k| t.var(k)) {
        if !out.iter().any(|o| o == v) {
            out.push(v.into());
        }
    }
    out
}

/// 所属の条件 `(x,y)∈D` の両側
pub(super) fn split_member(cond: &str) -> Option<(String, String)> {
    let parts = crate::views::split_outside(bare(cond), '∈')?;
    let [a, b] = &parts[..] else { return None };
    (!b.text.contains(['<', '>', '≤', '≥', '=', '∧', '∨']) || b.text.starts_with('⦃')).then(|| (a.text.clone(), b.text.clone()))
}

/// いちばん外の丸括弧の中（中がカンマで並んでいてもよい）
fn unwrapped(text: &str) -> &str {
    let t = text.trim();
    let chars: Vec<char> = t.chars().collect();
    if chars.first() == Some(&'(') && matching(&chars, 0) == Some(chars.len() - 1) { unwrapped(&t[1..t.len() - 1]) } else { t }
}

/// 「かつ」で並べた条件
pub(super) fn conjuncts(cond: &str) -> Vec<String> {
    match crate::views::split_outside(bare(cond), '∧') {
        Some(v) if v.len() > 1 => v.iter().flat_map(|c| conjuncts(&c.text)).collect(),
        // カンマで並べた不等式 0 ≤ Re z ≤ 1, 0 ≤ Im z ≤ 2 も「かつ」（(z, w) ∈ ℂ² のような組は分けない）
        _ => match crate::views::split_args(unwrapped(cond)) {
            Some(v) if v.len() > 1 && v.iter().all(|c| equalities(bare(&c.text)).is_some()) => v.iter().flat_map(|c| conjuncts(&c.text)).collect(),
            _ => vec![bare(cond).to_string()],
        },
    }
}

/// 条件の中の等号の数。大小と等号だけの条件でなければ None
fn equalities(cond: &str) -> Option<usize> {
    let t = Text::read(cond)?;
    let mut depth = 0;
    let mut count = 0;
    let mut related = false;
    for x in &t.toks {
        match &x.tok {
            Tok::Rel(r) if depth == 0 => {
                related = true;
                count += usize::from(*r == Rel::Eq);
            }
            Tok::Sym(_) => return None,
            _ => {}
        }
        depth += step(&x.tok);
    }
    related.then_some(count)
}

/// 条件の並びから、文字 v だけの範囲 `a<=v<=b` の端
fn ends_of(v: &str, conds: &[String]) -> Option<(String, String)> {
    conds.iter().find_map(|c| {
        let t = Text::read(c)?;
        let n = t.toks.len();
        let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(Rel::Le | Rel::Lt)));
        let [a, b] = cuts[..] else { return None };
        (t.slice(a + 1, b) == v).then(|| (t.slice(0, a), t.slice(b + 1, n)))
    })
}

/// 外冪の次元 `@dim @wedgepow(k) ℝ^(n)`・双対 `(ℝ^(n))^(∗)` を、二項係数に（無ければ None）
pub(super) fn exterior_dimension(source: &str) -> Option<String> {
    if !source.contains("@wedgepow") || !source.contains("@dim") {
        return None;
    }
    let t = Text::read(source)?;
    let n = t.toks.len();
    let op = |k: usize, name: &str| matches!(t.tok(k), Some(Tok::Op(o)) if o == name);
    let k = (0..n).find(|k| op(*k, "dim") && (op(k + 1, "wedgepow") || t.tok(k + 1) == Some(&Tok::LParen) && op(k + 2, "wedgepow")))?;
    let wrapped = !op(k + 1, "wedgepow");
    let at = k + 1 + usize::from(wrapped);
    let close = t.close(at + 1)?;
    let degree = t.slice(at + 2, close);
    // ℝ^(n)・(ℝ^(n))^(∗)・(ℝ^(n))
    let mut from = close + 1;
    let paren = t.tok(from) == Some(&Tok::LParen);
    from += usize::from(paren);
    if t.tok(from) != Some(&Tok::Sym('ℝ')) || t.tok(from + 1) != Some(&Tok::Caret) {
        return None;
    }
    let (size, mut end) = if t.tok(from + 2) == Some(&Tok::LParen) {
        let e = t.close(from + 2)?;
        (t.slice(from + 3, e), e + 1)
    } else {
        (t.slice(from + 2, from + 3), from + 3)
    };
    if paren {
        end += 1;
        if t.tok(end) == Some(&Tok::Caret) && t.tok(end + 1) == Some(&Tok::LParen) && t.var(end + 2) == Some("∗") {
            end += 4;
        }
    }
    end += usize::from(wrapped);
    let next = format!("{}(binomial({size},{degree})){}", t.slice(0, k), if end < n { t.slice(end, n) } else { String::new() });
    Some(exterior_dimension(&next).unwrap_or(next))
}

/// 係数の表から、値の文（図の部品とテスト用）
#[allow(dead_code)]
pub(super) fn values(f: &Form) -> BTreeMap<String, String> {
    f.terms.iter().map(|(k, c)| (k.iter().map(Coord::name).collect::<Vec<_>>().join("∧"), c.clone())).collect_tree()
}

/// `f sqrt(g)` の `f`（書いてなければ空）と `g`。`sqrt(g)` は終わりの因数だけ（`1+sqrt(g)` は読まない）
fn length_factor(inner: &str) -> Option<(&str, &str)> {
    let body = inner.strip_suffix(')')?;
    let (mut depth, mut at) = (0, None);
    for (k, c) in body.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' if depth == 0 => {
                at = Some(k);
                break;
            }
            '(' => depth -= 1,
            _ => {}
        }
    }
    let at = at?;
    let front = body[..at].strip_suffix("sqrt")?;
    let mut depth = 0;
    let sum = front.trim_start().trim_start_matches('-').chars().any(|c| {
        depth += matches!(c, '(' | '[') as i32 - matches!(c, ')' | ']') as i32;
        depth == 0 && matches!(c, '+' | '-' | '=')
    });
    (!sum).then(|| (front.trim().trim_end_matches('*').trim_end(), &body[at + 1..]))
}

/// 積分の端 `,a,b` を、小さい順に（数でなければ min・max で）
fn rising(ends: &str) -> Option<String> {
    let ends = ends.strip_prefix(',')?;
    let mut depth = 0;
    let cut = ends.char_indices().find(|(_, c)| {
        depth += matches!(c, '(' | '[') as i32 - matches!(c, ')' | ']') as i32;
        depth == 0 && *c == ','
    })?.0;
    let (a, b) = (ends[..cut].trim(), ends[cut + 1..].trim());
    let known = |s: &str| match s {
        "∞" => Some(f64::INFINITY),
        "-∞" => Some(f64::NEG_INFINITY),
        _ => s.parse::<f64>().ok(),
    };
    Some(match (known(a), known(b)) {
        (Some(p), Some(q)) if p <= q => format!(",{a},{b}"),
        (Some(_), Some(_)) => format!(",{b},{a}"),
        _ => format!(",min({a},{b}),max({a},{b})"),
    })
}
