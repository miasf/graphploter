//! 写像の宣言 $f:X\to Y$（文書 42 の ST3）。決まりは、別の行の $f(x)=\dots$（場合分けも）・矢印の写像・合成 $h=g\circ f$・制限 $g=f|_A$・
//! 2 つ組の表 $f=\{(1,0),(2,1)\}$・値を並べた行 $f(1)=0,\ f(2)=1$ のどれでも。
//!
//! 宣言の行は、4 つを順に真偽で答える（[`Judged`]）: 値が $Y$ に入るか（入らなければ写像でない）・単射・全射・全単射。偽には必ず反例。
//!
//! - $X$ が有限集合なら全部の元を調べる（[`finite`]）。元は [`Item`]（数・点・文字・集合）のまま比べるので、数でない元でも同じ道
//! - $X$ が区間・$\mathbb R$・$\mathbb Z$ なら、式の形と集合の包含から示せるものだけ答える（`mappings/line.rs`）。示せなければ「決められません」で、
//!   途中まで調べた数から真とは言わない
//! - 合成 $g\circ f$ の行は、$f$ の値が $g$ の定義域に入るかを見る（[`composed`]）
//! - 図は `mappings/draw.rs`（矢印の列と、数直線の上のグラフ）。写像の集まり $Y^X$ は `mappings/functions.rs`
//! - 逆像 $f^{-1}(S)$ を $X$ の中だけで探すのは、像の書き方をそろえる所（`setmath/image.rs`。[`domain`]）

use super::set_of_sets::{self, bare, braced, matching, name_of, outside, split, Item, Set};
use super::{Row, Shaped};
use crate::expand::pretty_name;
use crate::parser::Expr;
use crate::scene::Scene;

mod draw;
pub(crate) mod functions;
mod line;
mod sphere;

/// 宣言 1 つ（両側は計算エンジンの文の集合）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Declared {
    pub name: String,
    pub from: String,
    pub to: String,
}

/// 調べた答え 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Answer {
    /// 真（理由。無ければ空）
    Yes(String),
    /// 偽（反例）
    No(String),
    /// 決められない（理由）
    Open(String),
}

/// 宣言の答え
#[derive(Debug, Clone)]
pub(super) struct Judged {
    pub into: Answer,
    pub injective: Answer,
    pub surjective: Answer,
}

/// 行が、宣言だけの行 `f:X→Y`・`@mapdecl(f;1;1)`（ℝ から ℝ へ）か
pub(crate) fn declaration(line: &str) -> Option<Declared> {
    let t = line.trim();
    if let Some(inner) = t.strip_prefix("@mapdecl(").and_then(|r| r.strip_suffix(')')) {
        let [name, "1", "1"] = inner.split(';').collect::<Vec<_>>()[..] else { return None };
        return Some(Declared { name: name_of(name)?, from: "ℝ".into(), to: "ℝ".into() });
    }
    let (head, rest) = t.split_once(':')?;
    let name = name_of(head)?;
    let arrows = outside(rest, |c| "→↦,;=⇔".contains(c));
    let [(k, '→')] = arrows[..] else { return None };
    let (from, to) = (rest[..k].trim(), rest[k + '→'.len_utf8()..].trim());
    (!from.is_empty() && !to.is_empty()).then(|| Declared { name, from: from.into(), to: to.into() })
}

/// 式の一覧の行
fn lines() -> Vec<String> {
    crate::expand::current_defs().views.lines().iter().map(|l| l.trim().to_string()).collect()
}

/// 名前 `f` の宣言（宣言の行か、矢印の写像の行）
pub(super) fn declared(name: &str, lines: &[String]) -> Option<Declared> {
    lines.iter().find_map(|l| declaration(l).or_else(|| arrow(l)).filter(|d| d.name == name))
}

/// 矢印の写像 `@arrow f=⦃(x,y)∣((x,y)∈X×Y)∧(y=…)⦄` の両側
fn arrow(line: &str) -> Option<Declared> {
    let (name, right) = line.strip_prefix("@arrow")?.split_once('=')?;
    let inner = braced(bare(right))?;
    let (_, cond) = inner.split_once('∣')?;
    let sets = bare(*set_of_sets::conjuncts(cond).first()?).split_once('∈')?.1;
    let parts = split(sets, |c| c == '×');
    let [from, to] = parts[..] else { return None };
    Some(Declared { name: name_of(name)?, from: from.into(), to: to.into() })
}

/// 矢印の写像 `@arrow f=⦃(x,y)∣((x,y)∈X×Y)∧(y=式)⦄` で名前が `name` なら、X の文・元の文字・式の文
pub(crate) fn arrow_rule(line: &str, name: &str) -> Option<(String, String, String)> {
    let d = arrow(line).filter(|d| d.name == name)?;
    let inner = braced(bare(line.split_once('=')?.1))?;
    let (point, cond) = inner.split_once('∣')?;
    let point = point.trim();
    let point = point.strip_prefix('(').and_then(|p| p.strip_suffix(')')).unwrap_or(point);
    let [x, y] = split(point, |c| c == ',')[..] else { return None };
    let (x, y) = (name_of(x)?, y.trim());
    let [_, rule] = set_of_sets::conjuncts(cond)[..] else { return None };
    let value = bare(rule).strip_prefix(y)?.trim_start().strip_prefix('=')?.trim().to_string();
    Some((d.from, x, value))
}

/// 逆像・像を探す定義域（ℝ のすべてなら None）。`lines` は式の一覧の行
pub(crate) fn domain<'l>(name: &str, mut lines: impl Iterator<Item = &'l str>) -> Option<String> {
    let d = lines.find_map(|l| declaration(l).filter(|d| d.name == name))?;
    let from = bare(&d.from).to_string();
    // 区間は、ほかの式の括弧と混ざらないように、集合の括弧で
    let plain = name_of(&from).is_some() || braced(&from).is_some() || from.chars().count() == 1;
    (from != "ℝ").then(|| if plain { from } else { format!("⦃x∣x∈({from})⦄") })
}

/// 値を並べた行 `f(1)=0,f(2)=1` の、元と値の文
fn listed_values<'l>(line: &'l str, name: &str) -> Option<Vec<(&'l str, &'l str)>> {
    split(line, |c| c == ',')
        .into_iter()
        .map(|part| {
            let marks = outside(part, |c| "=<>≤≥≠∈⇔".contains(c));
            let [(k, '=')] = marks[..] else { return None };
            let left = part[..k].trim();
            let open = left.find('(')?;
            // f(a)=f(b) は、値についての文（画面は、宣言した f の行として渡す）
            if crate::generic::uses(&part[k + 1..], name) {
                return None;
            }
            (name_of(&left[..open])? == name && matching(&left[open..]) == Some(left.len() - open - 1)).then(|| (left[open + 1..left.len() - 1].trim(), part[k + 1..].trim()))
        })
        .collect()
}

/// 2 つ組の並び `⦃(1,0),(2,1)⦄` の、元と値の文
fn pairs(right: &str) -> Option<Vec<(&str, &str)>> {
    let inner = braced(bare(right))?;
    if !outside(inner, |c| c == '∣').is_empty() {
        return None;
    }
    split(inner, |c| c == ',')
        .into_iter()
        .map(|p| {
            let p = p.trim();
            let own = p.strip_prefix('(')?.strip_suffix(')')?;
            let [a, b] = split(own, |c| c == ',')[..] else { return None };
            Some((a.trim(), b.trim()))
        })
        .collect()
}

/// 写像の決まり
#[derive(Debug, Clone)]
pub(super) enum Rule {
    /// 式（名前を呼べば値になる）
    Formula,
    /// 元と値の表
    Table(Vec<(Item, Item)>),
}

/// 名前 `f` の決まり。無ければ `Ok(None)`
pub(super) fn rule(name: &str, lines: &[String]) -> Result<Option<Rule>, String> {
    let read = |v: Vec<(&str, &str)>| -> Result<Rule, String> {
        v.into_iter().map(|(a, b)| Ok((set_of_sets::member_of(a)?, set_of_sets::member_of(b)?))).collect::<Result<_, _>>().map(Rule::Table)
    };
    for l in lines {
        if let Some((left, right)) = l.split_once('=') {
            if name_of(left).as_deref() == Some(name) {
                if let Some(v) = pairs(right) {
                    crate::views::note_sliders(right, &crate::expand::sliders());
                    return read(v).map(Some);
                }
            }
        }
    }
    let defs = crate::expand::current_defs();
    let ruled = crate::expand::function_arity(name).is_some() || lines.iter().any(|l| arrow(l).is_some_and(|d| d.name == name));
    if ruled || matches!(defs.get(name), Some(crate::expand::Def::Set(_))) {
        return Ok(Some(Rule::Formula));
    }
    let mut table = Vec::new();
    for l in lines.iter().filter_map(|l| listed_values(l, name)) {
        table.extend(l);
    }
    if table.is_empty() { Ok(None) } else { read(table).map(Some) }
}

/// 値（決まらなければ理由）
pub(super) fn value(name: &str, rule: &Rule, x: &Item) -> Result<Item, String> {
    match rule {
        Rule::Table(t) => {
            let mut found = t.iter().filter(|p| p.0.same(x) == Some(true)).map(|p| &p.1);
            let first = found.next().ok_or_else(|| "値が決めてありません".to_string())?;
            match found.find(|y| y.same(first) != Some(true)) {
                Some(y) => Err(format!("値が 2 つあります（{} と {}）", first.text(), y.text())),
                None => Ok(first.clone()),
            }
        }
        Rule::Formula => match x {
            Item::Point(p) => {
                let args: Vec<Expr> = p.iter().map(|n| n.expr()).collect();
                // 成分の数と引数の数が合わなければ、点 1 つを渡す
                let args = if args.len() > 1 && crate::expand::function_arity(name) == Some(1) { vec![Expr::Tuple(args)] } else { args };
                set_of_sets::item_at(&Expr::Apply { name: name.into(), primes: 0, args })
            }
            x => {
                let t = x.written().ok_or("数でない元に、この式は使えません")?;
                set_of_sets::member_of(&format!("{}({t})", super::written(name)))
            }
        },
    }
}

/// 有限集合からの写像
#[derive(Debug, Clone)]
pub(super) struct Finite {
    pub xs: Vec<Item>,
    /// 行き先の集合
    pub to: Set,
    pub values: Vec<Result<Item, String>>,
    /// 値が行き先の集合に入るか
    pub inside: Vec<Option<bool>>,
}

impl Finite {
    fn of(name: &str, rule: &Rule, from: &[Item], to: Set) -> Finite {
        let values: Vec<Result<Item, String>> = from.iter().map(|x| value(name, rule, x)).collect();
        let inside = values.iter().map(|v| v.as_ref().ok().map_or(Some(false), |v| to.has(v))).collect();
        Finite { xs: from.to_vec(), to, values, inside }
    }

    /// 同じ値の組
    fn collision(&self) -> Result<Option<(usize, usize)>, ()> {
        let mut unsure = false;
        for (j, b) in self.values.iter().enumerate() {
            for (i, a) in self.values[..j].iter().enumerate() {
                let (Ok(a), Ok(b)) = (a, b) else { continue };
                match a.same(b) {
                    Some(true) => return Ok(Some((i, j))),
                    None => unsure = true,
                    _ => {}
                }
            }
        }
        if unsure { Err(()) } else { Ok(None) }
    }

    fn judged(&self, shown: &str) -> Judged {
        let at = |k: usize| format!("{shown}({})", self.xs[k].text());
        let into = match self.inside.iter().position(|i| *i == Some(false)) {
            Some(k) => Answer::No(match &self.values[k] {
                Ok(v) => format!("{} = {} は {} に入りません", at(k), v.text(), self.to.text()),
                Err(e) => format!("{}: {e}", at(k)),
            }),
            None => match self.inside.iter().position(Option::is_none) {
                Some(k) => Answer::Open(format!("{} が {} に入るか、数値では決められません", at(k), self.to.text())),
                None => Answer::Yes(format!("{} 個の元の全部で確かめた", self.xs.len())),
            },
        };
        let injective = match self.collision() {
            Ok(Some((i, j))) => Answer::No(format!("{} = {} = {}", at(i), at(j), self.values[i].as_ref().map_or(String::new(), Item::text))),
            Ok(None) => Answer::Yes("違う元の値は、どれも違う".into()),
            Err(()) => Answer::Open("値が同じかどうかを、数値では決められない組があります".into()),
        };
        let hit = |y: &Item| -> Option<bool> {
            let v: Vec<Option<bool>> = self.values.iter().flatten().map(|v| v.same(y)).collect();
            if v.contains(&Some(true)) { Some(true) } else if v.contains(&None) { None } else { Some(false) }
        };
        let surjective = match self.to.listed().ok().and_then(|t| t.items().map(<[Item]>::to_vec)) {
            Some(ys) => {
                let hits: Vec<Option<bool>> = ys.iter().map(hit).collect();
                match (hits.iter().position(|h| *h == Some(false)), hits.contains(&None)) {
                    (Some(k), _) => Answer::No(format!("{} に届く元がありません", ys[k].text())),
                    (None, true) => Answer::Open("届くかどうかを、数値では決められない元があります".into()),
                    (None, false) => Answer::Yes(format!("{} の {} 個の元の全部に届く", self.to.text(), ys.len())),
                }
            }
            // 行き先が無限個なら、有限個の値では足りない。届かない元を 1 つ見せる
            None => {
                let near = (0..=self.xs.len() as i32 + 1).flat_map(|k| [k, -k]).map(set_of_sets::whole_item);
                let halves = (0..=self.xs.len() as i32 + 1).map(|k| f64::from(k) + 0.5).map(set_of_sets::real_item);
                let missing = near.chain(halves).find(|y| self.to.has(y) == Some(true) && hit(y) == Some(false));
                let count = format!("{} は無限個、値は {} 個まで", self.to.text(), self.xs.len());
                Answer::No(missing.map_or(count.clone(), |y| format!("{} に届く元がありません（{count}）", y.text())))
            }
        };
        Judged { into, injective, surjective }
    }
}

impl Judged {
    /// 種類の文の、性質の所
    fn words(&self) -> String {
        use Answer::{No, Open, Yes};
        match (&self.injective, &self.surjective) {
            (Yes(_), Yes(_)) => "全単射".into(),
            (No(_), No(_)) => "単射でも全射でもない".into(),
            (Yes(_), No(_)) => "単射。全射でない".into(),
            (No(_), Yes(_)) => "全射。単射でない".into(),
            (Open(_), Open(_)) => "単射か全射かは決められません".into(),
            (Open(_), s) => format!("{}。単射かは決められません", if matches!(s, Yes(_)) { "全射" } else { "全射でない" }),
            (i, Open(_)) => format!("{}。全射かは決められません", if matches!(i, Yes(_)) { "単射" } else { "単射でない" }),
        }
    }

    /// 種類の文
    fn kind(&self, head: &str) -> String {
        match &self.into {
            Answer::No(why) => format!("{head} は写像になりません: {why}"),
            Answer::Open(_) => format!("{head}（値が入るかは決められません。{}）", self.words()),
            Answer::Yes(_) => format!("写像 {head}（{}）", self.words()),
        }
    }

    fn tell(&self, s: &mut Scene) {
        let mut one = |a: &Answer, yes: &str, no: &str, ask: &str| {
            let with = |t: &str| if t.is_empty() { String::new() } else { format!("（{t}）") };
            s.note(match a {
                Answer::Yes(t) => format!("○ {yes}{}", with(t)),
                Answer::No(t) => format!("× {no}（反例: {t}）"),
                Answer::Open(t) => format!("？ {ask}は決められません{}", with(t)),
            });
        };
        one(&self.into, "値はどれも行き先の集合に入る", "値が行き先の集合に入らない", "値が行き先の集合に入るか");
        // 値の入らないものは、写像でないので、その先は言わない
        if !matches!(self.into, Answer::No(_)) {
            one(&self.injective, "単射", "単射でない", "単射か");
            one(&self.surjective, "全射", "全射でない", "全射か");
        }
    }
}

/// 集合の文を、図・説明に出す形に
pub(crate) fn shown(text: &str) -> String {
    let t = bare(text);
    name_of(t).map_or_else(|| set_of_sets::quoted(t).replace('-', "−").replace(',', ", "), |n| pretty_name(&n))
}

/// 行を見る
pub fn row(row: &Row) -> Result<Shaped, String> {
    let source = row.source;
    if source.contains('∘') {
        return composed(row);
    }
    if functions::maybe(source) {
        if let Some(s) = collection(row)? {
            return Ok(Shaped::Scene(s));
        }
    }
    let Some(d) = declaration(source) else {
        return Ok(values_row(row).map_or(Shaped::No, Shaped::Scene));
    };
    let all = lines();
    let found = rule(&d.name, &all)?;
    // 大きさだけの宣言 D:ℝ²→ℝ・性質だけで決めた写像は、前からある道
    if source.starts_with('@') && found.is_none() {
        return Ok(Shaped::No);
    }
    let shown_name = pretty_name(&d.name);
    let head = format!("{shown_name}: {} → {}", shown(&d.from), shown(&d.to));
    let (from, to) = (set_of_sets::set_of(&d.from)?, set_of_sets::set_of(&d.to)?);
    let Some(found) = found else {
        let mut s = Scene::new(format!("写像の宣言 {head}。決まりの行がありません"));
        s.note(format!("別の行に {shown_name}(x) = … か、値の並び {shown_name}(1) = …, {shown_name}(2) = … を書いてください"));
        return Ok(Shaped::Scene(s));
    };
    crate::expand::note_used(&d.name);
    if let Some(s) = sphere::declared(&d.name, &head, &d.from, &d.to) {
        return Ok(Shaped::Scene(s));
    }
    let mut s = match from.listed().ok().as_ref().and_then(Set::items) {
        Some(items) => {
            let f = Finite::of(&d.name, &found, items, to);
            let j = f.judged(&shown_name);
            let mut s = Scene::new(j.kind(&head));
            j.tell(&mut s);
            if row.draw {
                draw::arrows(row, &mut s, &shown_name, &f);
            }
            s
        }
        None => line::declared(row, &d, &found, &head, &from, &to)?,
    };
    // 表に、定義域に無い元の値がある
    if let Rule::Table(t) = &found {
        if let Some((x, _)) = t.iter().find(|p| from.has(&p.0) == Some(false)) {
            s.note(format!("{} は {} の元ではないので、{shown_name}({}) の値は使っていません", x.text(), from.text(), x.text()));
        }
    }
    Ok(Shaped::Scene(s))
}

fn truth(v: bool, why: String) -> Scene {
    let why = if why.is_empty() { why } else { format!(": {why}") };
    Scene::new(format!("{}{why}", if v { "成り立つ（真）" } else { "成り立たない（偽）" }))
}

/// 写像の集まりの行 $Y^X$・$\{f\mid f:X\to Y\}$ と、その定義・$f\in Y^X$・集まりどうしの等式
fn collection(row: &Row) -> Result<Option<Scene>, String> {
    if let Some(asked) = functions::read(row.source) {
        return functions::row(row, asked).map(Some);
    }
    if let Some((name, right)) = functions::definition(row.source) {
        crate::expand::mark_def_line(&name, None);
        return functions::row(row, right).map(Some);
    }
    if let Some((a, b, equal)) = functions::compared(row.source) {
        return Ok(Some(match functions::same(a, b)? {
            Some(v) => truth(v == equal, String::new()),
            None => Scene::new("真偽は決められません（両側の集合が同じかを、数値では決められません）"),
        }));
    }
    let Some((name, want, asked)) = functions::membership(row.source) else { return Ok(None) };
    let all = lines();
    let label = pretty_name(&name);
    let Some(d) = declared(&name, &all) else {
        return Err(format!("{label} の定義域が決まっていません。{label}: X → Y の行を足してください"));
    };
    let Some(found) = rule(&name, &all)? else { return Err(format!("{label} の決まりの行がありません")) };
    let (x, y) = asked.sides();
    let (from, own, to) = (set_of_sets::set_of(x)?, set_of_sets::set_of(&d.from)?, set_of_sets::set_of(y)?);
    crate::expand::note_used(&name);
    Ok(Some(match from.same(&own) {
        Some(false) => truth(!want, format!("{label} の定義域は {}", own.text())),
        None => Scene::new("真偽は決められません（定義域が同じかを、数値では決められません）"),
        Some(true) => {
            let Some(items) = own.listed().ok().and_then(|t| t.items().map(<[Item]>::to_vec)) else {
                return Err(format!("{} は無限個の元を持つので、1 つずつは調べられません", own.text()));
            };
            match Finite::of(&name, &found, &items, to).judged(&label).into {
                Answer::Yes(_) => truth(want, String::new()),
                Answer::No(t) => truth(!want, t),
                Answer::Open(t) => Scene::new(format!("真偽は決められません（{t}）")),
            }
        }
    }))
}

/// 値の表の行 `f(a)=1`（文書 42 の ST1）: 表の全部を言う。宣言の行が無ければ、矢印の図も
fn table_row(row: &Row, t: &crate::textbook::value_tables::Shown) -> Option<Scene> {
    let label = pretty_name(&t.name);
    let definition = |text: String| crate::expand::mark_def_line(&t.name, Some(text));
    if let Some((k, a, b)) = crate::textbook::value_tables::clash(&t.pairs) {
        let text = |v: &str| set_of_sets::member_of(v).map_or_else(|_| v.to_string(), |i| i.text());
        return Some(Scene::new(format!("写像ではありません: {label}({}) に 2 つの値 {} と {} が書いてあります", text(&k), text(&a), text(&b))));
    }
    let table: Vec<(Item, Item)> = t.pairs.iter().filter_map(|(k, v)| Some((set_of_sets::member_of(k).ok()?, set_of_sets::member_of(v).ok()?))).collect();
    if table.len() < t.pairs.len() {
        definition(format!("値の表。{} 個の元", t.pairs.len()));
        return Some(Scene::new(format!("{label} の値の表")));
    }
    let mut keys: Vec<Item> = Vec::new();
    table.iter().for_each(|(k, _)| if !keys.iter().any(|x| x.same(k) == Some(true)) { keys.push(k.clone()) });
    let to = Set::of(table.iter().map(|p| p.1.clone()).collect());
    let f = Finite::of(&t.name, &Rule::Table(table), &keys, to);
    let list: Vec<String> = f.xs.iter().zip(&f.values).filter_map(|(x, v)| Some(format!("{} ↦ {}", x.text(), v.as_ref().ok()?.text()))).collect();
    let shown = if list.len() > 12 { format!("{}, …", list[..12].join(", ")) } else { list.join(", ") };
    definition(format!("値の表。{} 個の元: {shown}", f.xs.len()));
    let mut s = Scene::new(format!("{label} の値の表"));
    if row.draw && t.draws {
        draw::arrows(row, &mut s, &label, &f);
    }
    Some(s)
}

/// 値を並べた行 `f(1)=0,f(2)=1`（f は、式の決まりの無い、宣言した写像）
fn values_row(row: &Row) -> Option<Scene> {
    let source = row.source;
    if let Some(t) = crate::textbook::value_tables::shown(source) {
        return table_row(row, &t);
    }
    let open = source.find('(').filter(|_| source.contains('='))?;
    let name = name_of(&source[..open])?;
    let table = listed_values(source, &name)?;
    let all = lines();
    all.iter().any(|l| declaration(l).is_some_and(|d| d.name == name)).then_some(())?;
    if !matches!(rule(&name, &all), Ok(Some(Rule::Table(_)))) {
        return None;
    }
    crate::expand::mark_def_line(&name, None);
    Some(Scene::new(format!("{} の値（{} 個の元）", pretty_name(&name), table.len())))
}

/// 合成 `g∘f`・`h=g∘f` の行: 両方が宣言してあれば、f の値が g の定義域に入るかを見る
fn composed(row: &Row) -> Result<Shaped, String> {
    let (left, right) = match outside(row.source, |c| "=∈⊆⇔".contains(c))[..] {
        [] => (None, row.source),
        [(k, '=')] => (Some(row.source[..k].trim()), &row.source[k + 1..]),
        _ => return Ok(Shaped::No),
    };
    let parts = split(right, |c| c == '∘');
    let Some(names) = parts.iter().map(|p| name_of(bare(p))).collect::<Option<Vec<_>>>().filter(|n| n.len() > 1) else { return Ok(Shaped::No) };
    if left.is_some_and(|l| name_of(l).is_none()) {
        return Ok(Shaped::No);
    }
    let all = lines();
    // 右から順に
    let Some(chain) = names.iter().rev().map(|n| all.iter().find_map(|l| declaration(l).filter(|d| d.name == *n))).collect::<Option<Vec<_>>>() else { return Ok(Shaped::No) };
    let title = names.iter().map(|n| pretty_name(n)).collect::<Vec<_>>().join(" ∘ ");
    let mut stages: Vec<Finite> = Vec::new();
    let mut now = set_of_sets::set_of(&chain[0].from)?;
    let begin = now.clone();
    let mut why = Vec::new();
    for (k, d) in chain.iter().enumerate() {
        let own = set_of_sets::set_of(&d.from)?;
        let shown_name = pretty_name(&d.name);
        let Some(found) = rule(&d.name, &all)? else { return Err(format!("{shown_name}: {} → {} の決まりの行がありません", shown(&d.from), shown(&d.to))) };
        if k > 0 {
            let before = pretty_name(&chain[k - 1].name);
            match now.within(&own) {
                Some(true) => why.push(format!("○ {before} の値 {} は {shown_name} の定義域 {} に入る", now.text(), shown(&d.from))),
                Some(false) => {
                    let out = now.outsider(&own).map_or(String::new(), |v| format!("{} は {shown_name} の定義域 {} に入りません", v.text(), shown(&d.from)));
                    return Err(format!("{title} は作れません: {before} の値 {}", if out.is_empty() { format!("が {shown_name} の定義域 {} に入りきりません", shown(&d.from)) } else { out }));
                }
                None => why.push(format!("？ {before} の値が {shown_name} の定義域 {} に入るかは決められません", shown(&d.from))),
            }
        }
        let to = set_of_sets::set_of(&d.to)?;
        let items = now.listed().ok().and_then(|n| n.items().map(<[Item]>::to_vec));
        now = match items {
            Some(items) => {
                let f = Finite::of(&d.name, &found, &items, to);
                if let Answer::No(e) = f.judged(&shown_name).into {
                    return Err(format!("{shown_name} が写像になっていません: {e}"));
                }
                let image = Set::of(f.values.iter().flatten().cloned().collect());
                stages.push(f);
                image
            }
            // 無限個: 像を集合の文で。読めなければ、終域で見る
            None => set_of_sets::set_of(&format!("{}[{}]", super::written(&d.name), if k == 0 { d.from.clone() } else { return Ok(Shaped::No) })).unwrap_or(to),
        };
    }
    let (Some(first), Some(last)) = (chain.first(), chain.last()) else { return Ok(Shaped::No) };
    let head = format!("{}: {} → {}", left.and_then(name_of).map_or(title.clone(), |n| format!("{} = {title}", pretty_name(&n))), shown(&first.from), shown(&last.to));
    if stages.len() < chain.len() {
        why.iter().for_each(|w| crate::expand::add_note(w));
        return Ok(Shaped::No);
    }
    let whole = Finite {
        xs: begin.items().map(<[Item]>::to_vec).unwrap_or_default(),
        to: set_of_sets::set_of(&last.to)?,
        values: stages[0]
            .xs
            .iter()
            .map(|x| {
                stages.iter().try_fold(x.clone(), |x, f| f.xs.iter().position(|y| y.same(&x) == Some(true)).and_then(|k| f.values[k].clone().ok()).ok_or_else(|| "値がたどれません".to_string()))
            })
            .collect(),
        inside: vec![Some(true); stages[0].xs.len()],
    };
    let j = whole.judged(&format!("({title})"));
    let mut s = Scene::new(j.kind(&head));
    why.into_iter().for_each(|w| s.note(w));
    j.tell(&mut s);
    if let Some(n) = left.and_then(name_of) {
        s.notes.insert(0, s.kind.clone());
        crate::expand::mark_def_line(&n, None);
    }
    for d in &chain {
        crate::expand::note_used(&d.name);
    }
    if row.draw {
        draw::chain(row, &mut s, &stages);
    }
    Ok(Shaped::Scene(s))
}
