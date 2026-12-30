//! 閉路に沿って続けた根の置換の行。$w^3-3w=z$ と $\gamma_1(t)=2-2e^{it}$ の行の下で読む。
//!
//! | 書き方 | 答え |
//! |---|---|
//! | $\operatorname{Mon}(\gamma_1)$・$\sigma_{\gamma_1}$（$\rho:\pi_1(\dots)\to S_3$ の行があれば $\rho(\gamma_1)$） | 置換と、閉路と分岐点の図 |
//! | $\operatorname{Mon}(\gamma_1,\gamma_2)$ | 道・逆向き・2 つの順の置換の表と、生成する群 |
//! | $\sigma_{\gamma_1}\sigma_{\gamma_2}=\sigma_{\gamma_2}\sigma_{\gamma_1}$・$\sigma_{\gamma_1}=(1\ 2)$ | 真偽 |
//! | $\lvert\langle\sigma_{\gamma_1},\sigma_{\gamma_2}\rangle\rvert=6$ | 真偽（位数は安定化群の列から） |
//!
//! - $\sigma_\gamma(j)=k$: $j$ 番の根を $\gamma$ に沿って続けると、$k$ 番の根の始めの位置へ着く。積 $\sigma\tau$ は $\tau$ を先に当てるので、
//!   $\gamma_1$ の後に $\gamma_2$ を回る道 $\gamma_1\gamma_2$（左を先に）の置換は $\sigma_{\gamma_2}\sigma_{\gamma_1}$
//! - 根は [`super::track`] が区間の計算で確かめて続ける。分岐点を通る・閉じていない・区間で確かめられない道では、理由を書いて断る

use std::cell::RefCell;

use num_complex::Complex64 as C;

use super::enclosed::{self, Around};
use super::track::{self, same_roots, Kind, Part, Walk};
use super::{complex, cycle_text, equation, inverse, ordered, parse, parts_of, permutation, shown, then, told, word, Filled, World};
use crate::complex_rows::{Page, Told};
use crate::parser::{BinOp, Expr};
use crate::views::complex_cuts::{keep, Drawn, Picture};
use crate::views::set_of_sets::{bare, matching, name_of, split};

type Perm = Vec<usize>;
/// 読めなければ None、読めたが答えられなければ理由
type Asked<T> = Option<Result<T, String>>;

const COMMANDS: [&str; 4] = ["{Mon}", "{mon}", "{Monodromy}", "{monodromy}"];

/// 方程式と、根の文字・道の動く文字
struct Relation {
    line: String,
    whole: Expr,
    unknown: String,
    base: String,
}

/// 道 1 つの答え
#[derive(Debug, Clone)]
struct Circuit {
    label: String,
    perm: Perm,
    path: Vec<C>,
    /// まわった特別な値と回数の文
    around: String,
    specials: Vec<C>,
    notes: Vec<String>,
}

struct Sheet<'a> {
    page: &'a Page<'a>,
    world: World<'a>,
    relation: Relation,
    /// 1 つ目の道の名前・始めの点・そこの根
    start: RefCell<Option<(String, C, Vec<C>)>>,
    done: RefCell<Vec<(String, Circuit)>>,
    uses: RefCell<Vec<String>>,
}

/// 追った道の、始めと終わりの根
type Ends = Result<(Vec<C>, Vec<C>), String>;

thread_local! {
    /// 前に追った道（方程式と道の文ごと）
    static KEPT: RefCell<Vec<(String, Ends)>> = const { RefCell::new(Vec::new()) };
}

/// 2 つの文字の多項式の関係なら
fn relation(world: &World, line: &str) -> Asked<Relation> {
    if line.contains(['@', '⦃', '∈', '∣', ';', '{']) {
        return None;
    }
    let (l, r) = equation(line)?;
    if super::given(line, world.params).is_some() || world.defines(l, r) {
        return None;
    }
    let whole = Expr::Bin(BinOp::Sub, Box::new(parse(l)?), Box::new(parse(r)?));
    let (whole, free) = world.open(&whole)?;
    let [a, b] = &free[..] else { return None };
    // 相手の文字に、動く数を入れた式の次数
    let degree = |u: &str, v: &str| -> Option<usize> {
        let e = whole.substitute(&|n| (n == v).then(|| Expr::Bin(BinOp::Add, Box::new(Expr::Num(0.3)), Box::new(Expr::Var("#t".into())))));
        Some(track::degree(&[Part::new(&e, u, "#t", world.params, 0.0, 1.0)?]))
    };
    let (da, db) = (degree(a, b).unwrap_or(0), degree(b, a).unwrap_or(0));
    let of = |u: &String, v: &String| Relation { line: line.into(), whole: whole.clone(), unknown: u.clone(), base: v.clone() };
    Some(match (da >= 2, db >= 2) {
        (true, false) => Ok(of(a, b)),
        (false, true) => Ok(of(b, a)),
        (false, false) => return None,
        // どちらも 2 次以上なら、z の平面の道に沿った w
        _ => match (a.as_str(), b.as_str()) {
            ("w", "z") => Ok(of(a, b)),
            ("z", "w") => Ok(of(b, a)),
            _ => Err(format!("{line} のどちらの文字の根を追うかが決まりません（文字を z と w にすると、z の平面の道に沿った w の根を追います）")),
        },
    })
}

impl<'a> Sheet<'a> {
    fn new(page: &'a Page<'a>, line: &str) -> Result<Sheet<'a>, String> {
        let world = World { lines: page.lines.iter().map(String::as_str).filter(|l| *l != line).collect(), params: page.params };
        let mut found = Vec::new();
        for l in &world.lines {
            if let Some(r) = relation(&world, l) {
                found.push(r?);
            }
        }
        // 方程式の行が無ければ、集合 V = {(z,w)∈ℂ² ∣ w³ − 3w = z} の条件
        if found.is_empty() {
            for l in page.lines.iter().filter(|l| l.contains("ℂ^(2)") && l.contains('∣')) {
                let Some(cond) = l.split_once('∣').map(|x| x.1.trim().trim_end_matches('⦄')) else { continue };
                if let Some(r) = split(cond, |c| c == '∧').into_iter().find_map(|t| relation(&world, bare(t))) {
                    found.push(r.map(|r| Relation { line: l.clone(), ..r })?);
                }
            }
        }
        if found.len() > 1 {
            return Err(format!("根を追う方程式の行が {} 本あります（{}）。1 本だけにしてください", found.len(), found.iter().map(|r| r.line.clone()).collect::<Vec<_>>().join("、")));
        }
        let relation = found.pop().ok_or("閉路に沿った根の置換には、w³ − 3w = z のような、2 つの文字の多項式の方程式の行が要ります")?;
        Ok(Sheet { page, world, relation, start: RefCell::new(None), done: RefCell::new(Vec::new()), uses: RefCell::new(Vec::new()) })
    }

    fn is_path(&self, name: &str) -> bool {
        self.world.given(name, &[]).is_some_and(|g| g.arg.is_some())
    }

    /// 名前の道に沿った置換
    fn circuit(&self, name: &str) -> Result<Circuit, String> {
        if let Some(c) = self.done.borrow().iter().find(|c| c.0 == name) {
            return Ok(c.1.clone());
        }
        let label = shown(name);
        let g = self.world.given(name, &[]).filter(|g| g.arg.is_some()).ok_or_else(|| format!("道 {label} の行がありません（{label}(t) = 2 − 2eⁱᵗ のような行を足してください）"))?;
        let t = g.arg.clone().unwrap_or_default();
        let bad = || format!("道 {label} の式を読めません");
        let mut filled = Filled::default();
        let body = self.world.fill(&parse(&g.body).ok_or_else(bad)?, &[], "", &mut Vec::new(), &mut filled).ok_or_else(bad)?;
        let r = &self.relation;
        let near: Vec<_> = g.span.iter().cloned().chain(filled.spans.clone()).collect();
        let span = self.world.span(&t, &near);
        let mut notes = Vec::new();
        let (body, _) = self.world.open(&body).ok_or_else(bad)?;
        let along = r.whole.substitute(&|v| (v == r.base).then(|| body.clone()));
        let part = self.world.part(&along, &r.unknown, &t, span.as_ref().map(|s| (s.0, s.1)), &mut notes);
        let part = part.ok_or_else(|| format!("道 {label} に沿った {} の係数を計算できません（範囲の行 0 ≤ {} ≤ 2π を足すと決まることがあります）", shown(&r.unknown), shown(&t)))?;
        let d = track::degree(std::slice::from_ref(&part));
        let part = part.up_to(d);
        // 道の点: 1 次式 #p − γ(t) の根
        let line = Expr::Bin(BinOp::Sub, Box::new(Expr::Var("#p".into())), Box::new(body));
        let path = Part::new(&line, "#p", &t, self.world.params, part.from, part.to).ok_or_else(bad)?;
        let at = |t: f64| {
            let a = path.at_time(t);
            -a[0] / a[1]
        };
        let (from, to) = (at(part.from), at(part.to));
        let size = 1.0 + from.norm();
        if (from - to).norm() > 1e-9 * size {
            return Err(format!("道 {label} は閉じていないので（{} から {} まで）、置換はありません", complex(from, size), complex(to, size)));
        }
        let mut values: Vec<(&String, String)> = self.world.params.iter().map(|(n, v)| (n, v.to_string())).collect();
        values.sort();
        let key = format!("{along:?} {:?} {values:?}", (part.from, part.to));
        let old = KEPT.with(|k| k.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone()));
        let ends = old.unwrap_or_else(|| {
            let v = self.walk(&part, &label, &t, &at);
            KEPT.with(|k| {
                let mut k = k.borrow_mut();
                if k.len() >= 64 {
                    drop(k.remove(0));
                }
                k.push((key, v.clone()));
            });
            v
        });
        let (first, last) = ends?;
        // 番号は、1 つ目の道の始めの点の根に付ける
        let mut start = self.start.borrow_mut();
        let (other, base, roots) = start.get_or_insert_with(|| (label.clone(), from, ordered(&first).iter().map(|k| first[*k]).collect()));
        if (*base - from).norm() > 1e-9 * size {
            return Err(format!("道 {other} の始めの点 {} と、道 {label} の始めの点 {} が違うので、置換を比べたり続けたりできません（始めの点をそろえてください）", complex(*base, 1.0 + base.norm()), complex(from, size)));
        }
        let lost = || format!("道 {label} の終わりの根を、始めの根と対応させられませんでした");
        let (a, b) = (permutation(roots, &first).ok_or_else(lost)?, permutation(roots, &last).ok_or_else(lost)?);
        let mut perm = vec![0; a.len()];
        a.iter().zip(b).for_each(|(i, j)| perm[*i] = j);
        let ring = Around { name: shown(&r.base), equation: r.whole.substitute(&|v| (v == r.base).then(|| Expr::Var("#c".into()))), unknown: r.unknown.clone(), letter: "#c".into(), paths: vec![path.clone()] };
        let list = enclosed::specials(&ring, self.world.params);
        let turns: Vec<String> = list.iter().flatten().filter_map(|s| {
            let n = enclosed::turns(&ring.paths, &[(0, false)], s.at).filter(|n| *n != 0)?;
            Some(format!("{}（{n} 周）", complex(s.at, 1.0 + s.at.norm())).replace('-', "−"))
        }).collect();
        let z = shown(&r.base);
        let c = Circuit {
            label: label.clone(),
            perm,
            path: (0..=360).map(|k| at(part.from + (part.to - part.from) * f64::from(k) / 360.0)).collect(),
            around: match (&list, turns.is_empty()) {
                (None, _) => "回った分岐点を式から求められませんでした".into(),
                (_, true) => "どの分岐点のまわりも回りません".into(),
                _ => format!("{z} = {} のまわりを回ります", turns.join("、")),
            },
            specials: list.iter().flatten().map(|s| s.at).collect(),
            notes,
        };
        self.uses.borrow_mut().extend(filled.names.into_iter().chain([name.to_string()]));
        self.done.borrow_mut().push((name.into(), c.clone()));
        Ok(c)
    }

    /// 根を最後まで追って、始めと終わりの根の並び
    fn walk(&self, part: &Part, label: &str, t: &str, at: &dyn Fn(f64) -> C) -> Ends {
        let (u, z) = (shown(&self.relation.unknown), shown(&self.relation.base));
        if track::repeated(std::slice::from_ref(part)) {
            return Err(format!("道 {label} のどの点でも、重なっている {u} の根があるので、1 本ずつ追えません（重なった因子は 1 つにし、道は分岐点からずらしてください）"));
        }
        let mut w = Walk::default();
        w.run(std::slice::from_ref(part), || false);
        if let Some(s) = w.stops.first() {
            let c = at(s.t);
            let place = format!("道 {label} は {} {} で {z} = {}", shown(t), told(s.t), complex(c, 1.0 + c.norm()));
            return Err(match s.kind {
                Kind::Merge(_) => format!("{place} を通ります。そこは {u} の根が重なる分岐点なので、置換は決まりません（道をずらしてください）"),
                Kind::Lead => format!("{place} を通ります。そこでは {u} の根が無限遠へ行くので、置換は決まりません（道をずらしてください）"),
                Kind::Pole | Kind::Jump => format!("{place} の所で係数が飛ぶか無限大になるので、置換は決まりません"),
                Kind::Unsure => format!("{place} の近くで根が近づきすぎて、どちらがどちらかを確かめられません（道を分岐点から離してください）"),
            });
        }
        if w.sampled {
            return Err(format!("道 {label} の式には、動く幅を区間の計算で押さえられない関数があるので、置換を言い切れません（多項式・指数・三角関数の道にしてください）"));
        }
        let (Some(a), Some(b)) = (w.samples.first(), w.samples.last()) else { return Err(format!("道 {label} の始めの点で根が決まりません")) };
        if !same_roots(&part.at_time(part.from), &part.at_time(part.to)) {
            return Err(format!("道 {label} の始めと終わりで方程式が違うので、置換はありません"));
        }
        Ok((a.z.clone(), b.z.clone()))
    }

    fn size(&self) -> usize {
        self.start.borrow().as_ref().map_or(0, |s| s.2.len())
    }

    /// 道の並び `γ₁γ₂^{-1}`（左を先に回る）の置換
    fn along(&self, text: &str) -> Asked<Perm> {
        let steps = word(text.trim(), &|n| self.is_path(n))?;
        let mut out: Option<Perm> = None;
        for (n, back) in steps {
            let p = match self.circuit(&n) {
                Ok(c) if back => inverse(&c.perm),
                Ok(c) => c.perm,
                Err(e) => return Some(Err(e)),
            };
            out = Some(match out {
                Some(o) => then(&o, &p),
                None => p,
            });
        }
        out.map(Ok)
    }
}

/// 名前 `ρ` が、基本群から対称群への準同型の宣言 `{rho}:{pi}_1(…)→S_3` の名前か
fn represents(page: &Page) -> Option<String> {
    page.lines.iter().find_map(|l| {
        let (n, r) = l.split_once(':')?;
        (r.contains("{pi}_1(") && r.contains("→S_")).then(|| name_of(n)).flatten()
    })
}

/// 置換の積の文を読む
struct Read<'a, 'b> {
    sheet: &'a Sheet<'b>,
    rho: Option<String>,
}

/// 頭の丸括弧の中身と残り
fn inner(t: &str) -> Option<(&str, &str)> {
    let e = matching(t).filter(|_| t.starts_with('('))?;
    Some((&t[1..e], &t[e + 1..]))
}

/// 全体が `命令 (…)` なら、括弧の中身
fn whole_of<'t>(t: &'t str, heads: &[&str]) -> Option<&'t str> {
    let t = t.trim();
    let r = heads.iter().find_map(|h| t.strip_prefix(*h))?;
    inner(r.trim_start()).filter(|x| x.1.trim().is_empty()).map(|x| x.0)
}

impl Read<'_, '_> {
    /// 頭の因子 1 つと、残りの文
    fn factor<'t>(&self, t: &'t str, depth: usize) -> Asked<(Perm, &'t str)> {
        let along = |a: &str, rest: &'t str| self.sheet.along(a).map(|r| r.map(|p| (p, rest)));
        for head in COMMANDS {
            if let Some(r) = t.strip_prefix(head) {
                let (a, rest) = inner(r.trim_start())?;
                return along(a, rest);
            }
        }
        if let Some((a, rest)) = t.strip_prefix("{sigma}_").and_then(inner) {
            return along(a, rest);
        }
        if let Some(rest) = t.strip_prefix("{sigma_gamma}") {
            return along("{gamma}", rest);
        }
        if let Some(n) = &self.rho {
            for head in [crate::views::written(n), format!("{{{n}}}")] {
                if let Some((a, rest)) = t.strip_prefix(head.as_str()).map(str::trim_start).and_then(inner) {
                    return along(a, rest);
                }
            }
        }
        let n = self.sheet.size();
        // 巡回 (1 2 3) か、括弧でくくった積
        if let Some((a, rest)) = inner(t) {
            let v: Option<Vec<usize>> = a.split_whitespace().map(|x| x.parse().ok().filter(|k| *k > 0)).collect();
            let Some(v) = v.filter(|v| !v.is_empty()) else { return self.product(a, depth + 1).map(|r| r.map(|p| (p, rest))) };
            if v.iter().enumerate().any(|(k, x)| v[..k].contains(x)) {
                return None;
            }
            if let Some(k) = v.iter().find(|k| **k > n) {
                return Some(Err(format!("根は {n} 本なので、番号 {k} はありません")));
            }
            let mut p: Perm = (0..n).collect();
            v.iter().enumerate().for_each(|(k, a)| p[a - 1] = v[(k + 1) % v.len()] - 1);
            return Some(Ok((p, rest)));
        }
        for head in ["{id}", "{Id}"] {
            if let Some(rest) = t.strip_prefix(head) {
                return Some(Ok(((0..n).collect(), rest)));
            }
        }
        if t == "e" {
            return Some(Ok(((0..n).collect(), "")));
        }
        // 置換に付けた名前 σ₁
        let end = match t.find('}').filter(|_| t.starts_with('{')) {
            Some(k) => k + 1 + t[k + 1..].find(|c: char| !matches!(c, '_' | '0'..='9')).unwrap_or(t.len() - k - 1),
            None => t.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(t.len()),
        };
        let name = name_of(&t[..end])?;
        let v = self.sheet.page.value(&name).filter(|_| depth < 16)?;
        self.sheet.uses.borrow_mut().push(name);
        self.product(&v, depth + 1).map(|r| r.map(|p| (p, &t[end..])))
    }

    /// 積の文（右の因子を先に当てる）。置換の文でなければ None
    fn product(&self, t: &str, depth: usize) -> Asked<Perm> {
        let mut rest = t.trim();
        let mut out: Option<Perm> = None;
        while !rest.is_empty() {
            let (mut p, mut after) = match self.factor(rest, depth)? {
                Ok(x) => x,
                Err(e) => return Some(Err(e)),
            };
            after = after.trim_start();
            if let Some(r) = after.strip_prefix('^') {
                let (k, tail): (i64, &str) = match inner(r) {
                    Some((a, tail)) => (a.trim().parse().ok()?, tail),
                    None => {
                        let e = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len());
                        (r[..e].parse().ok()?, &r[e..])
                    }
                };
                let base = if k < 0 { inverse(&p) } else { p.clone() };
                // 位数で割った余りの回数だけ
                let times = u128::from(k.unsigned_abs()) % super::turns(&p);
                p = (0..times).fold((0..p.len()).collect(), |q, _| then(&q, &base));
                after = tail.trim_start();
            }
            // 先に、右の因子 p
            out = Some(match out {
                Some(q) => then(&p, &q),
                None => p,
            });
            rest = after.strip_prefix(['∘', '*', '·']).unwrap_or(after).trim_start();
        }
        out.map(Ok)
    }

    /// `@dot(σ,τ)`（⟨σ,τ⟩）の生成元
    fn generators(&self, t: &str) -> Asked<Vec<Perm>> {
        split(whole_of(t, &["@dot"])?, |c| c == ',').into_iter().map(|p| self.product(p, 0)).collect()
    }
}

/// 生成する群の位数（安定化群の列。シュライアーの補題の生成元を 1 つずつふるう）
fn order(gens: &[Perm]) -> u128 {
    /// 点 `point` より前の点を動かさない元の段: 生成元と、`point` を各点へ動かす元
    struct Level {
        point: usize,
        gens: Vec<Perm>,
        reach: Vec<Option<Perm>>,
    }
    let Some(n) = gens.first().map(Vec::len) else { return 1 };
    let one: Perm = (0..n).collect();
    let mut levels: Vec<Level> = (0..n).map(|b| Level { point: b, gens: Vec::new(), reach: (0..n).map(|k| (k == b).then(|| one.clone())).collect() }).collect();
    let mut queue: Vec<Perm> = gens.to_vec();
    while let Some(mut g) = queue.pop() {
        // ふるう: 段ごとに、同じ動かし方の元で割る。残らなければ、もう入っている
        let mut stop = None;
        for (k, l) in levels.iter().enumerate() {
            match &l.reach[g[l.point]] {
                Some(r) => g = then(&g, &inverse(r)),
                None => {
                    stop = Some(k);
                    break;
                }
            }
        }
        let Some(k) = stop else { continue };
        // g は段 k より前の点を動かさないので、段 0..=k の生成元に足す
        for l in &mut levels[..=k] {
            l.gens.push(g.clone());
            let mut spots: Vec<usize> = (0..n).filter(|p| l.reach[*p].is_some()).collect();
            while let Some(p) = spots.pop() {
                for g in &l.gens {
                    if l.reach[g[p]].is_none() {
                        l.reach[g[p]] = l.reach[p].as_ref().map(|r| then(r, g));
                        spots.push(g[p]);
                    }
                }
            }
            for r in l.reach.iter().flatten() {
                for g in &l.gens {
                    let to = then(r, g);
                    if let Some(back) = &l.reach[to[l.point]] {
                        let s = then(&to, &inverse(back));
                        if s != one {
                            queue.push(s);
                        }
                    }
                }
            }
        }
    }
    levels.iter().map(|l| l.reach.iter().flatten().count() as u128).product()
}

const RULE: &str = "積 στ は τ を先に当てる写像の合成です。γ₁ を回った後に γ₂ を回る道 γ₁γ₂ の置換は、σ(γ₂)σ(γ₁) です";
const SURE: &str = "根の番号は、区間の計算で取り違えの無いことを確かめて続けました";

fn numbered(sheet: &Sheet) -> String {
    let s = sheet.start.borrow();
    let Some((_, z, roots)) = s.as_ref() else { return String::new() };
    let list: Vec<String> = roots.iter().enumerate().map(|(k, r)| format!("{} 番 {}", k + 1, complex(*r, 1.0 + r.norm()))).collect();
    format!("番号は、始めの点 {} = {} の上の {} の根（近似）に、平均から見た向きの順に付けました: {}。(1 2 3) は、1 番の根が 2 番の始めの位置へ、2 番が 3 番へ着くこと", shown(&sheet.relation.base), complex(*z, 1.0 + z.norm()), shown(&sheet.relation.unknown), list.join("、"))
}

/// 群の文
fn group_text(gens: &[Perm]) -> String {
    let abelian = gens.iter().enumerate().all(|(k, p)| gens[..k].iter().all(|q| then(p, q) == then(q, p)));
    format!("これらの置換が生成する群の元は {} 個で、可換{}", order(gens), if abelian { "です" } else { "ではありません" })
}

/// 一覧のうち、`keep` の行だけの一覧
pub(super) fn definitions<'a>(page: &Page<'a>, keep: impl Fn(&str) -> bool) -> Page<'a> {
    Page { lines: page.lines.iter().filter(|l| keep(l)).cloned().collect(), params: page.params }
}

fn command_like(l: &str) -> bool {
    COMMANDS.iter().any(|h| l.contains(h)) || l.contains("{sigma}_({gamma}") || l.contains("{sigma_gamma}")
}

/// 道の置換を使う行の答え
pub(crate) fn row(page: &Page, line: &str) -> Asked<(String, Told)> {
    // 早い帰り道: 道の行 γ(t)=… の無い一覧
    if line.contains(['⦃', '∣', '\n']) || !(line.contains("{Mon") || line.contains("{mon") || line.contains("igma") || line.contains("@dot(") || line.contains("rho")) {
        return None;
    }
    let command = COMMANDS.iter().any(|h| line.contains(h));
    let rho = represents(page);
    let called = |l: &str| rho.as_ref().is_some_and(|r| [crate::views::written(r), format!("{{{r}}}")].iter().any(|h| l.contains(&format!("{h} (")) || l.contains(&format!("{h}("))));
    if rho.is_some() && line.contains(':') && line.contains("→S_") {
        return None;
    }
    // σ_{γ₁}=… の行で自分で決めた名前は、その行のまま
    if !command && page.lines.iter().any(|l| l != line && l.trim_start().starts_with("{sigma}_({gamma}") && l.contains('=') && !l.contains('∘') && !page.lines.iter().any(|m| m.contains("{gamma}") && m.contains("(t)="))) {
        return None;
    }
    let named = || crate::generic::Scan::new(line).is_some_and(|s| s.names().iter().any(|n| page.value(n).is_some_and(|v| command_like(&v) || called(&v))));
    if !(command_like(line) || called(line) || named()) {
        return None;
    }
    // 置換の行を除いた一覧の定義の中で（道・方程式の中の関数の名前を、文字の積と読まない）
    let plain = definitions(page, |l| l != line && !command_like(l) && !l.contains("→S_"));
    let out = plain.with("0", |_| {
        Ok(match Sheet::new(page, line) {
            Ok(sheet) => answer(&sheet, rho.clone(), page, line),
            // σ_γ は、方程式の行が無ければ、ほかの機能の名前
            Err(e) => command.then_some(Err(e)),
        })
    });
    let out = match out {
        Ok(r) => r,
        Err(e) => command.then_some(Err(e)),
    };
    match out {
        None if command => Some(Err("閉路に沿った根の置換は、Mon(γ₁)・Mon(γ₁γ₂)・Mon(γ₁, γ₂) のように、γ₁(t) = … の行で決めた道の名前で書いてください".into())),
        r => r,
    }
}

macro_rules! tried {
    ($e:expr) => {
        match $e? {
            Ok(v) => v,
            Err(e) => return Some(Err(e)),
        }
    };
}

fn answer(sheet: &Sheet, rho: Option<String>, page: &Page, line: &str) -> Asked<(String, Told)> {
    let read = Read { sheet, rho };
    // 道を先に全部追って、根の数を決める
    let mut names: Vec<String> = Vec::new();
    let mut queue = vec![line.to_string()];
    while let Some(t) = queue.pop() {
        let mut own = crate::generic::Scan::new(&t)?.names();
        if t.contains("{sigma_gamma}") {
            own.push("gamma".into());
        }
        // 添字の中の名前 σ_{γ₁}
        for piece in t.split("{sigma}_").skip(1) {
            own.extend(inner(piece).and_then(|x| crate::generic::Scan::new(x.0)).map(|s| s.names()).unwrap_or_default());
        }
        for n in own {
            if names.contains(&n) {
                continue;
            }
            if let Some(v) = page.value(&n) {
                queue.push(v);
            }
            names.push(n);
        }
    }
    for n in names.iter().filter(|n| sheet.is_path(n)) {
        if let Err(e) = sheet.circuit(n) {
            return Some(Err(e));
        }
    }
    let mut told = Told::default();
    let finish = |told: &mut Told| {
        told.uses(sheet.uses.borrow().iter().cloned());
        // 道と方程式の中のスライダー
        let near = page.lines.iter().filter(|l| l.contains("gamma") || **l == sheet.relation.line).filter_map(|l| crate::generic::Scan::new(l)).flat_map(|s| s.names());
        told.uses(near.filter(|n| page.params.contains_key(n)));
    };
    let parts = split(line, |c| matches!(c, '=' | '≠'));
    // 名前を決める行 σ₁ = σ_{γ₁} は、右辺の答え
    let defines = parts.len() == 2 && line.contains('=') && !command_like(parts[0]) && name_of(parts[0]).is_some_and(|n| page.value(&n).is_some_and(|v| v == parts[1]));
    if parts.len() == 2 && !defines {
        let (truth, why) = if let Some(group) = whole_of(parts[0], &["abs"]) {
            let v = tried!(read.generators(group));
            let n = crate::equation::eval_constant_complex(parts[1], page.params).ok()?;
            // 3! は、ガンマ関数の丸めの分だけ整数からずれる
            let n = Some(n.re.round()).filter(|v| n.im == 0.0 && (v - n.re).abs() <= 1e-12 * v.abs() && (0.0..1e18).contains(v))? as u128;
            told.note(group_text(&v));
            (order(&v) == n, format!("左 {}、右 {n}", order(&v)))
        } else if let (true, Some(m)) = (parts[0].starts_with("@dot("), parts[1].trim().strip_prefix("S_").map(|m| m.trim_matches(['(', ')']))) {
            // 根の置換の群は S_n の部分群なので、位数で決まる
            let v = tried!(read.generators(parts[0]));
            let m: usize = m.trim().parse().ok()?;
            let all: u128 = (1..=m as u128).try_fold(1u128, u128::checked_mul)?;
            told.note(group_text(&v));
            (m == sheet.size() && order(&v) == all, format!("左の元は {} 個、S{} の元は {all} 個", order(&v), crate::numbered::subscript(m)))
        } else {
            let (a, b) = (tried!(read.product(parts[0], 0)), tried!(read.product(parts[1], 0)));
            (a == b, format!("左 {}、右 {}", cycle_text(&a), cycle_text(&b)))
        };
        told.note(RULE);
        told.note(numbered(sheet));
        told.note(SURE);
        finish(&mut told);
        let kind = if truth == line.contains('=') { "成り立つ（真）" } else { "成り立たない（偽）" };
        return Some(Ok((crate::complex_rows::said(format!("{kind}（{why}）"), String::new()), told)));
    }
    if parts.len() > 2 {
        return None;
    }
    let text = if defines { parts[1] } else { line };
    if let Some(group) = whole_of(text, &["abs"]) {
        let v = tried!(read.generators(group));
        told.note(group_text(&v));
        finish(&mut told);
        return Some(Ok((order(&v).to_string(), told)));
    }
    let u = shown(&sheet.relation.unknown);
    let mut notes = Vec::new();
    let mut picture = Picture::default();
    let list = whole_of(text, &COMMANDS).map(parts_of).filter(|v| v.len() > 1);
    let kind = if let Some(v) = list {
        let mut own: Vec<(String, Perm)> = Vec::new();
        for t in &v {
            own.push((face(t), tried!(sheet.along(t))));
        }
        let mut rows: Vec<(String, Perm)> = own.iter().cloned().chain(own.iter().map(|(n, p)| (format!("{n} の逆向き"), inverse(p)))).collect();
        for (a, (an, p)) in own.iter().enumerate() {
            for (_, (bn, q)) in own.iter().enumerate().filter(|(b, _)| *b != a) {
                rows.push((format!("{an} の後に {bn}"), then(p, q)));
            }
        }
        let head = ["道".to_string(), "置換".into()].into_iter().chain((1..=sheet.size()).map(|k| format!("{k} →"))).collect();
        picture.table = std::iter::once(head).chain(rows.iter().map(|(t, p)| [t.clone(), cycle_text(p)].into_iter().chain(p.iter().map(|j| (j + 1).to_string())).collect())).collect();
        notes.push(rows.iter().map(|(t, p)| format!("{t}: {}", cycle_text(p))).collect::<Vec<_>>().join(" ／ "));
        notes.push(group_text(&own.into_iter().map(|x| x.1).collect::<Vec<_>>()));
        format!("閉路に沿った {u} の {} 本の根の置換の表", sheet.size())
    } else if text.trim().starts_with("@dot(") {
        let v = tried!(read.generators(text));
        notes.push(group_text(&v));
        format!("閉路に沿った {u} の根の置換が生成する群（元 {} 個）", order(&v))
    } else {
        let p = tried!(read.product(text, 0));
        let again = match super::turns(&p) {
            1 => "根は入れ替わりません".to_string(),
            n => format!("{n} 回くり返すと元に戻ります"),
        };
        notes.push(format!("逆向きに回ると {}。{again}", cycle_text(&inverse(&p))));
        format!("{u} の {} 本の根の置換{}{}", p.len(), if super::turns(&p) == 1 { "は" } else { " " }, cycle_text(&p))
    };
    let done = sheet.done.borrow();
    let z = shown(&sheet.relation.base);
    if picture.table.is_empty() {
        for (k, (_, c)) in done.iter().enumerate() {
            picture.lines.push((c.label.clone(), c.path.iter().map(|z| vec![z.re, z.im]).collect()));
            if k == 0 {
                picture.marks.extend(c.specials.iter().map(|z| ("分岐点".to_string(), vec![z.re, z.im])));
            }
        }
        notes.push(format!("図は {} の平面の道（線）と分岐点（点）", shown(&sheet.relation.base)));
    } else {
        notes.push("図は表（2D の表示）。右の列は、番号ごとの行き先です".into());
    }
    notes.push(done.iter().map(|(_, c)| format!("{} は{}{}", c.label, if c.around.starts_with(&z) { " " } else { "" }, c.around)).collect::<Vec<_>>().join("。"));
    notes.push(RULE.into());
    notes.push(numbered(sheet));
    notes.push(SURE.into());
    notes.extend(done.iter().flat_map(|c| c.1.notes.clone()));
    finish(&mut told);
    if defines {
        told.uses(name_of(parts[0]));
    }
    Some(Ok((keep(Drawn { kind, notes, uses: told.names.clone(), picture }), told)))
}

/// 道の並びの、画面の文
fn face(t: &str) -> String {
    let t = bare(t);
    let names = crate::generic::Scan::new(t).map(|s| s.names()).unwrap_or_default();
    names.iter().fold(t.to_string(), |t, n| t.replace(&crate::views::written(n), &shown(n))).replace("^(-1)", "⁻¹").replace('*', "").split_whitespace().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cycle(n: usize, c: &[usize]) -> Perm {
        let mut p: Perm = (0..n).collect();
        c.iter().enumerate().for_each(|(k, a)| p[*a] = c[(k + 1) % c.len()]);
        p
    }

    #[test]
    fn orders_of_generated_groups() {
        assert_eq!(order(&[cycle(3, &[0, 1]), cycle(3, &[1, 2])]), 6);
        assert_eq!(order(&[cycle(3, &[0, 1, 2])]), 3);
        assert_eq!(order(&[cycle(4, &[0, 1, 2, 3]), cycle(4, &[0, 2])]), 8);
        assert_eq!(order(&[cycle(5, &[0, 1, 2]), cycle(5, &[2, 3, 4])]), 60);
        assert_eq!(order(&[cycle(12, &[0, 1]), cycle(12, &(0..12).collect::<Vec<_>>())]), 479_001_600);
        assert_eq!(order(&[(0..4).collect()]), 1);
    }
}
