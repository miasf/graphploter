//! 積分の行 $\iint_Df\,dA$・$\int_Cf\,ds$・$\iint_SF\cdot d\mathbf S$ を、分割・代表点・リーマン和の行にする（文書 28 の 2.5a の (c) の終わり。
//! 画面の ⚙「∫ 積分を描く」の隣のボタンから、`askView('sumrows', …)`）。
//!
//! - 引数の文は `番号;使っている名前,…`（番号は、行の中の何番目の積分か。0 から）
//! - 見出しは `{"rows":[{"latex":"…","pick":"middle","hide":true},…],"note":"…"}`（`pick` は代表点の行の選び方。`hide` は、足すときに図を
//!   隠しておく行: 関数の面や分割の刻みが、柱・小片を隠さないように、見せるのは終わりの和の行だけ）
//! - 範囲が長方形でない領域 D は、長方形で囲んで、D の外では 0 の関数にし、そう知らせる

use super::super::form::{name_tex, number_tex};
use super::super::num;
use crate::ellipsis::tex_of;
use crate::expand::Expander;
use crate::parser::{Expr, Formula, SetE};
use crate::views::choice::place::box_of;
use crate::views::choice::reach::reach_on;
use crate::views::{Answer, Row};

/// 区間の数の初めの値（分割ごと）: 線・2 つ・3 つ
const CELLS: [usize; 3] = [12, 8, 4];

/// 和にする材料
struct Plan {
    /// 分割する範囲（下の端・上の端）
    ranges: Vec<[Expr; 2]>,
    /// 足す関数の LaTeX
    f: String,
    /// 図形（媒介変数の組）の LaTeX
    map: Option<String>,
    /// 領域の外で 0 にするときの、条件の LaTeX
    cut: Option<String>,
    note: String,
}

/// 頼みに答える
pub fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    let (which, names) = args.split_once(';').unwrap_or((args, ""));
    let which: usize = which.trim().parse().map_err(|_| "内部エラー: 積分の番号".to_string())?;
    // 定義の行 I = ∫… は、右辺
    let text = match row.source.split_once('=') {
        Some((left, right)) if left.trim().chars().all(|c| c.is_alphanumeric() || "_{}() ".contains(c)) => right,
        _ => row.source,
    };
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    let defs = crate::expand::current_defs();
    let x = &mut Expander::new(&defs, row.params);
    let list = integrals(&e);
    let found = list.get(which).or(list.first()).ok_or("和の行にできる積分がありません")?;
    let p = plan(x, found)?;
    let taken: Vec<&str> = names.split(',').map(str::trim).collect();
    let (rows, note) = p.rows(&taken);
    let json = |t: &str| crate::scene::text(t);
    let last = rows.len() - 1;
    let rows: Vec<String> = rows
        .iter()
        .enumerate()
        .map(|(k, (l, pick))| format!("{{\"latex\":{}{}{}}}", json(l), pick.map_or(String::new(), |p| format!(",\"pick\":{}", json(p))), if k < last { ",\"hide\":true" } else { "" }))
        .collect();
    Ok(Answer { head: format!("{{\"rows\":[{}],\"note\":{}}}", rows.join(","), json(&note)), data: Vec::new() })
}

/// 式の中の積分（出てきた順。累次積分は、外側の 1 つに数える）
fn integrals(e: &Expr) -> Vec<Expr> {
    let out = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|n| match n {
        Expr::Binder { op, .. } if op == "int" => {
            out.borrow_mut().push(n.clone());
            Some(num(0.0))
        }
        Expr::Op { op, .. } if op == "intset" => {
            out.borrow_mut().push(n.clone());
            Some(num(0.0))
        }
        _ => None,
    });
    out.into_inner()
}

fn plan(x: &mut Expander, e: &Expr) -> Result<Plan, String> {
    match e {
        Expr::Op { args, .. } => over_set(x, args),
        e => iterated(x, e),
    }
}

/// 数とスライダーだけの式か
fn constant(x: &mut Expander, e: &Expr) -> Option<f64> {
    crate::expand::isolated(|| super::super::number(x, e)).ok()
}

const XYZ: [&str; 3] = ["x", "y", "z"];

/// 名前の付け替え（一度に）
fn renamed(e: &Expr, from: &[String], to: &[&str]) -> Expr {
    e.substitute(&|n| from.iter().position(|f| f == n).map(|k| Expr::Var(to[k].into())))
}

/// 累次積分 $\int_a^b\int_c^df\,dy\,dx$: 内側の端が外側の変数で変われば、囲む長方形と条件に
fn iterated(x: &mut Expander, e: &Expr) -> Result<Plan, String> {
    let mut vars = Vec::new();
    let mut ends: Vec<[Expr; 2]> = Vec::new();
    let mut now = e.clone();
    while let Expr::Binder { op, var, args, body } = &now {
        let [a, b] = args.as_slice() else { break };
        if op != "int" {
            break;
        }
        vars.push(var.clone());
        ends.push([a.clone(), b.clone()]);
        now = (**body).clone();
    }
    let m = vars.len();
    if m < 2 {
        return Err("1 変数の定積分は、「∫ 積分を描く」の近似（左端・右端・中点）の「この和を行にする」で行にできます".into());
    }
    if m > 3 {
        return Err("行にできるのは、3 重までの積分です".into());
    }
    // 変数の順は、x・y・z があればその順
    let mut order: Vec<usize> = (0..m).collect();
    if vars.iter().all(|v| XYZ.contains(&v.as_str())) {
        order.sort_by_key(|&k| XYZ.iter().position(|c| *c == vars[k]));
    }
    let names: Vec<String> = order.iter().map(|&k| vars[k].clone()).collect();
    let to = &XYZ[..m];
    let mut ranges = vec![[num(0.0), num(0.0)]; m];
    let mut conditions = Vec::new();
    for (place, &k) in order.iter().enumerate() {
        let [a, b] = &ends[k];
        let outer: Vec<usize> = (0..k).filter(|&j| a.uses_var(&vars[j]) || b.uses_var(&vars[j])).collect();
        ranges[place] = match outer.as_slice() {
            [] => [a.clone(), b.clone()],
            [j] => {
                // 外側の変数を動かしたときの、下の端の最小と上の端の最大
                let [lo, hi] = &ends[*j];
                if constant(x, lo).is_none() || constant(x, hi).is_none() {
                    return Err("端が 2 つ以上の変数で変わる積分は、まだ行にできません".into());
                }
                let low = reach_on(x, a, &vars[*j], lo, hi)?.lo;
                let high = reach_on(x, b, &vars[*j], lo, hi)?.hi;
                conditions.push(format!("{}\\le {}\\le {}", tex_of(&renamed(a, &names, to)), to[place], tex_of(&renamed(b, &names, to))));
                snapped([low, high])?
            }
            _ => return Err("端が 2 つ以上の変数で変わる積分は、まだ行にできません".into()),
        };
        let (a, b) = (constant(x, &ranges[place][0]), constant(x, &ranges[place][1]));
        match (a, b) {
            (Some(a), Some(b)) if !(a.is_finite() && b.is_finite()) => return Err("端が ∞ の積分は、分割が有限個の区間にならないので、行にできません".into()),
            (Some(a), Some(b)) if a < b => {}
            _ => return Err("上の端が下の端より大きい積分だけを行にできます".into()),
        }
    }
    let f = tex(&renamed(&now, &names, to))?;
    let cut = (!conditions.is_empty()).then(|| conditions.join(",\\ "));
    let note = cut.as_ref().map_or(String::new(), |_| around(&ranges, "この範囲"));
    Ok(Plan { ranges, f, map: None, cut, note })
}

/// 長方形で囲んだ知らせ
fn around(ranges: &[[Expr; 2]], what: &str) -> String {
    let r: Vec<String> = ranges.iter().map(|[a, b]| format!("[{},{}]", plain(a), plain(b))).collect();
    let word = if ranges.len() == 2 { "長方形" } else { "直方体" };
    format!("{what}は{word}ではないので、{word} {} で囲み、範囲の外では 0 の関数にして足します", r.join("×"))
}

fn plain(e: &Expr) -> String {
    match e {
        Expr::Num(v) => crate::views::partition::short(*v),
        e => crate::ellipsis::tex_of(e).replace("\\pi", "π").replace(['\\', '{', '}'], ""),
    }
}

/// 標本で決めた端を、きりのよい数か、少し外側の数に
fn snapped([lo, hi]: [f64; 2]) -> Result<[Expr; 2], String> {
    if !(lo.is_finite() && hi.is_finite()) || lo.abs().max(hi.abs()) > 1e5 {
        return Err("範囲に限りがないので、囲む長方形を決められません".into());
    }
    let unit = 10f64.powf((hi - lo).max(1e-9).log10().floor() - 3.0);
    let near = |v: f64, out: f64| {
        let c = (v / unit).round() * unit;
        let v = if (c - v).abs() <= 1e-6 * (hi - lo) { c } else { (v / unit + 0.5 * out).round() * unit };
        num(super::super::tidy(v))
    };
    Ok([near(lo, -1.0), near(hi, 1.0)])
}

/// 式の LaTeX（書けない形なら誤り）
fn tex(e: &Expr) -> Result<String, String> {
    let t = match e {
        // 名前だけの関数 F・f
        Expr::Var(n) => name_tex(n),
        e => tex_of(e),
    };
    if t.contains("\\ldots") { Err("中身の式を、行の式に書き直せません（f(x,y)=… のように名前を付けた関数にしてください）".into()) } else { Ok(t) }
}

/// 条件の LaTeX（関係の連鎖か、名前の集合の所属）
fn condition(e: &Expr, from: &[String], to: &[&str]) -> Result<String, String> {
    let sorry = || "範囲の条件を、行の式に書き直せません（D={(x,y)|…} の行で名前を付けてください）".to_string();
    match e {
        Expr::Op { op, args } if op.starts_with("rel:") => {
            let rels: Vec<&str> = op.trim_start_matches("rel:").chars().map(|c| match c {
                '<' => "<",
                '≤' => "\\le ",
                '>' => ">",
                '≥' => "\\ge ",
                _ => "=",
            }).collect();
            let mut out = tex(&renamed(&args[0], from, to)).map_err(|_| sorry())?;
            for (r, a) in rels.iter().zip(&args[1..]) {
                out.push_str(r);
                out.push_str(&tex(&renamed(a, from, to)).map_err(|_| sorry())?);
            }
            Ok(out)
        }
        Expr::Cond(f) => match &**f {
            Formula::In(p, SetE::Named(n)) => Ok(format!("{}\\in {}", tex(&renamed(p, from, to))?, name_tex(n))),
            _ => Err(sorry()),
        },
        _ => Err(sorry()),
    }
}

/// 条件の中の、変数 `v` の決まった端 $a\le v\le b$（両端が数とスライダーだけのとき）。使った条件の番号も
fn fixed(x: &mut Expander, conds: &[Expr], v: &str) -> Option<([Expr; 2], Vec<usize>)> {
    let is = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
    let (mut lo, mut hi) = (None, None);
    let mut used = Vec::new();
    for (k, c) in conds.iter().enumerate() {
        let Expr::Op { op, args } = c else { continue };
        let Some(rels) = op.strip_prefix("rel:") else { continue };
        // この変数と定数だけの条件
        if args.iter().any(|a| !is(a) && constant(x, a).is_none()) || !args.iter().any(is) {
            continue;
        }
        for (r, w) in rels.chars().zip(args.windows(2)) {
            let (small, large) = match r {
                '<' | '≤' => (&w[0], &w[1]),
                '>' | '≥' => (&w[1], &w[0]),
                _ => return None,
            };
            if is(large) && lo.is_none() {
                lo = Some(small.clone());
            } else if is(small) && hi.is_none() {
                hi = Some(large.clone());
            } else {
                return None;
            }
        }
        used.push(k);
    }
    Some(([lo?, hi?], used))
}

/// 集合の上の積分 `@intset(点, 条件, …; 印)(中身)`
fn over_set(x: &mut Expander, args: &[Expr]) -> Result<Plan, String> {
    let (Some(point), Some(body)) = (args.first(), args.last()) else { return Err("内部エラー: 領域の積分の形".into()) };
    let inside = &args[1..args.len() - 1];
    let marks: Vec<&str> = inside.iter().filter_map(|a| if let Expr::Op { op, .. } = a { op.strip_prefix("mode:") } else { None }).collect();
    let mut conds: Vec<Expr> = inside.iter().filter(|a| !matches!(a, Expr::Op { op, .. } if op.starts_with("mode:"))).cloned().collect();
    let vector = marks.contains(&"vec");
    let mut point = point.clone();
    let mut name = None;
    if let [Expr::Cond(f)] = conds.as_slice() {
        if let Formula::In(p, SetE::Named(n)) = &**f {
            if *p == point {
                name = Some(n.clone());
            }
        }
    }
    let plain_point = |e: &Expr| components(e).iter().all(|c| matches!(c, Expr::Var(_)));
    if let Some((p, c)) = crate::expand::named_region(&point, &conds, &plain_point)? {
        (point, conds) = (p, c);
        name = None;
    }
    let flip = marks.iter().filter(|m| **m == "rev").count() % 2 == 1;
    let coordinates = components(&point);
    let n = coordinates.len();
    if plain_point(&point) {
        if vector || conds.iter().any(|c| matches!(c, Expr::Op { op, .. } if op.starts_with("rel:") && op.contains('='))) {
            return Err("曲線・曲面の上の積分は、範囲を {(cos t, sin t) | 0 ≤ t ≤ 2π} のように媒介変数で書いたときに、行にできます".into());
        }
        let from: Vec<String> = coordinates.iter().filter_map(|c| if let Expr::Var(v) = c { Some(v.clone()) } else { None }).collect();
        if !(2..=3).contains(&n) {
            return Err("行にできるのは、平面と空間の範囲の積分です".into());
        }
        let to = &XYZ[..n];
        let own: Vec<_> = from.iter().map(|v| fixed(x, &conds, v)).collect();
        let used: Vec<usize> = own.iter().flatten().flat_map(|o| o.1.clone()).collect();
        let f = tex(&renamed(body, &from, to))?;
        if own.iter().all(Option::is_some) && used.len() == conds.len() {
            let ranges: Vec<[Expr; 2]> = own.into_iter().flatten().map(|o| o.0).collect();
            for r in &ranges {
                if !(constant(x, &r[0]) < constant(x, &r[1])) {
                    return Err("範囲が空です".into());
                }
            }
            return Ok(Plan { ranges, f, map: None, cut: None, note: String::new() });
        }
        // 長方形でない範囲: 標本で囲む
        let all = Formula::And(conds.iter().map(|c| crate::expand::condition_formula(c)).collect::<Result<Vec<_>, _>>()?);
        let around_box = box_of(x, &SetE::Builder { point: point.clone(), cond: Box::new(all) })?;
        let mut ranges = Vec::new();
        for (o, b) in own.into_iter().zip(around_box) {
            ranges.push(match o {
                Some((r, _)) => r,
                None => snapped(b)?,
            });
        }
        let cut = conds.iter().map(|c| condition(c, &from, to)).collect::<Result<Vec<_>, _>>()?.join(",\\ ");
        let note = around(&ranges, &name.map_or("この範囲".to_string(), |n| format!("範囲 {} ", crate::views::partition::shown_name(&n))));
        return Ok(Plan { ranges, f, map: None, cut: Some(cut), note });
    }
    // 媒介変数で書いた曲線・曲面
    // 順は、今までの積分と同じ（条件に出てくる順。面の向き S_u × S_v が決まる）
    let mut inside = Vec::new();
    point.collect_vars(&mut inside);
    let mut vars = Vec::new();
    for c in &conds {
        match c {
            Expr::Op { args, .. } => args.iter().for_each(|e| e.collect_vars(&mut vars)),
            Expr::Cond(f) => f.collect_vars(&mut vars),
            _ => {}
        }
    }
    vars.retain(|v| inside.contains(v) && !x.params.contains_key(v) && x.defs.get(v).is_none());
    let to: &[&str] = match vars.len() {
        1 => &["t"],
        2 => &["u", "v"],
        3 => &["u", "v", "w"],
        _ => return Err("媒介変数が 1〜3 個の範囲だけを行にできます".into()),
    };
    let mut ranges = Vec::new();
    let mut used = 0;
    for v in &vars {
        let (r, k) = fixed(x, &conds, v).ok_or_else(|| format!("媒介変数 {v} の範囲が、決まった数の間ではないので、行にできません"))?;
        used += k.len();
        ranges.push(r);
    }
    if used != conds.len() {
        return Err("媒介変数の範囲のほかの条件がある範囲は、まだ行にできません".into());
    }
    let mut f = tex(body)?;
    if vector && flip {
        f = format!("-{f}");
    }
    let map = tex(&renamed(&point, &vars, to))?;
    Ok(Plan { ranges, f, map: Some(map), cut: None, note: String::new() })
}

fn components(e: &Expr) -> Vec<Expr> {
    if let Expr::Tuple(v) = e { v.clone() } else { vec![e.clone()] }
}

impl Plan {
    /// 足す行（LaTeX と、代表点の選び方）と知らせ
    fn rows(&self, taken: &[&str]) -> (Vec<(String, Option<&'static str>)>, String) {
        let m = self.ranges.len();
        let free = |n: &str| !taken.contains(&n);
        let end = |e: &Expr| if let Expr::Num(v) = e { number_tex(*v).0 } else { tex_of(e) };
        let mut rows = Vec::new();
        // 分割の名前: 1 つなら Δ、2 つ以上なら Δ_1・Δ_2（使われていれば、続きの番号）
        let mut names: Vec<String> = Vec::new();
        if m == 1 && free("Delta") {
            names.push("\\Delta".into());
        }
        let mut k = 1;
        while names.len() < m {
            if free(&format!("Delta{k}")) {
                names.push(if k < 10 { format!("\\Delta_{k}") } else { format!("\\Delta_{{{k}}}") });
            }
            k += 1;
        }
        let mut f = self.f.clone();
        let mut note = self.note.clone();
        if let Some(cut) = &self.cut {
            let name = ["f", "g", "h", "p", "q", "F", "G", "H"].into_iter().find(|n| free(n)).unwrap_or("f");
            rows.push((format!("{name}\\left({}\\right)=\\begin{{cases}}{f}&{cut}\\\\0&\\end{{cases}}", XYZ[..m].join(",")), None));
            f = name.into();
        }
        for (n, [a, b]) in names.iter().zip(&self.ranges) {
            rows.push((format!("{n}=\\operatorname{{partition}}\\left(\\left[{},{}\\right],{}\\right)", end(a), end(b), CELLS[m - 1]), None));
        }
        let pool: &[(&str, &str)] = &[("zeta", "\\zeta"), ("xi", "\\xi"), ("eta", "\\eta"), ("tau", "\\tau"), ("sigma", "\\sigma")];
        let tag = pool.iter().find(|n| free(n.0)).unwrap_or(&pool[0]).1;
        let (l, i) = match (&self.map, m) {
            (None, _) => ("x", "i"),
            (_, 1) => ("t", "k"),
            _ => ("u", "i"),
        };
        // 分割がもういくつもあると、文字 x・t・u はその中の決まった分割の点になる。選び方だけを使うので、どの分割の点でもよい
        rows.push((format!("{tag}_{i}\\in\\left[{l}_{{{i}-1}},{l}_{i}\\right]"), Some("middle")));
        let shape = self.map.as_ref().map_or(String::new(), |g| format!(";{g}"));
        rows.push((format!("R\\left({f},{},{tag}{shape}\\right)", names.join("\\times ")), None));
        if !note.is_empty() {
            note.push_str("（代表点は、どの分割でも真ん中）");
        }
        (rows, note)
    }
}
