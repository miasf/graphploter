//! 関係の構造 $(D,\sim)$・$(D,\preceq)$: 反射・対称・反対称・推移と、類・段の図

use super::draw::{self, Graph};
use super::laws::{Found, Outcome};
use super::{elements, inner, letters, packed};
use crate::algebra::eval::Elem;
use crate::algebra::{Form, Source};
use crate::exact::num::Rat;
use crate::parser::Rel;
use crate::scene::Scene;
use crate::value_logic::finite::Truth;
use crate::views::Row;

/// 関係の真偽の表（`a * n + b` 番目に a R b）
pub(crate) struct Table {
    pub names: Vec<String>,
    pub on: Vec<bool>,
}

impl Table {
    pub fn has(&self, a: usize, b: usize) -> bool {
        self.on[a * self.names.len() + b]
    }
}

/// 値の順で決まる記号
fn compared(sign: &str) -> Option<Rel> {
    Some(match sign {
        "<=" => Rel::Le,
        "<" => Rel::Lt,
        ">=" => Rel::Ge,
        ">" => Rel::Gt,
        "=" => Rel::Eq,
        _ => return None,
    })
}

fn table(k: &str, s: &Source, row: &Row) -> Result<Table, String> {
    let c = s.carrier.as_ref().ok_or("台がありません")?;
    if c.form == Form::Infinite {
        return Err(format!("{k} の台は、元が有限個の集合にしてください（関係の法則は、すべての組で調べます）"));
    }
    let (elems, atoms) = elements(k, c, row.params)?;
    let shown = crate::algebra::from_tables(k, elems.clone(), Default::default()).with_atoms(atoms);
    let names: Vec<String> = (0..elems.len()).map(|a| shown.text(a as u32)).collect();
    let r = s.relation.as_deref().unwrap_or("=");
    let n = elems.len();
    let mut on = Vec::with_capacity(n * n);
    // 書き並べた組（元は札でもよい）
    let pairs = r.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')).filter(|t| !t.contains('∣')).and_then(crate::views::split_args);
    if let Some(pairs) = pairs {
        on.resize(n * n, false);
        for p in pairs {
            let [a, b] = inner(&p.text).and_then(|v| <[String; 2]>::try_from(v).ok()).ok_or_else(|| format!("組 {} を読めません", p.text))?;
            let at = |t: &String| shown.element(t, row.params).ok_or_else(|| format!("組 {} の {t} は、{k} の台の元ではありません", p.text));
            on[at(&a)? as usize * n + at(&b)? as usize] = true;
        }
        return Ok(Table { names, on });
    }
    if r == "=" || matches!(r, "⊂" | "⊆") && elems.iter().all(|e| matches!(e, Elem::Set(_))) {
        for a in &elems {
            for b in &elems {
                on.push(match (a, b) {
                    (Elem::Set(a), Elem::Set(b)) if r != "=" => a.iter().all(|x| b.contains(x)),
                    _ => a == b,
                });
            }
        }
        return Ok(Table { names, on });
    }
    let values: Vec<Vec<Rat>> = elems
        .iter()
        .map(|e| match e {
            Elem::Num(v) => Ok(vec![v.clone()]),
            Elem::Tuple(v) => Ok(v.clone()),
            _ => Err(format!("{k} の元は値の無い文字か集合なので、関係は {{(a, b), …}} のように組を並べて決めてください")),
        })
        .collect::<Result<_, _>>()?;
    if let Some(rel) = compared(r).filter(|_| values.iter().all(|v| v.len() == 1)) {
        for a in &values {
            for b in &values {
                let (a, b) = (&a[0], &b[0]);
                on.push(match rel {
                    Rel::Le => a <= b,
                    Rel::Lt => a < b,
                    Rel::Ge => a >= b,
                    Rel::Gt => a > b,
                    Rel::Eq => a == b,
                });
            }
        }
        return Ok(Table { names, on });
    }
    let d = values[0].len();
    let vars = letters(&[d, d]).ok_or("元の成分が多すぎます")?;
    let (x, y) = (packed(&vars[0]), packed(&vars[1]));
    let word = r.starts_with(|c: char| c.is_alphabetic() || c == '{');
    let text = if word || r.starts_with('⦃') { format!("({x},{y})∈{r}") } else { format!("{x}{r}{y}") };
    let missing = || format!("{k} の関係 {r} が決まっていません（a {r} b ⇔ … の行を書いてください）");
    let f = crate::parser::parse_formula(&text, &crate::expand::names()).map_err(|_| missing())?;
    let mut truth = Truth::new(row.params);
    let vars = vars.concat();
    for a in &values {
        for b in &values {
            let env = vars.iter().cloned().zip(a.iter().chain(b).cloned()).collect();
            on.push(truth.at(env, &f).map_err(|_| missing())?);
        }
    }
    crate::expand::note_params(&truth.used);
    Ok(Table { names, on })
}

/// 反射・対称・反対称・推移
fn laws(t: &Table, r: &str) -> Vec<Found> {
    let n = t.names.len();
    let all = n as u64;
    let name = |a: usize| &t.names[a];
    let mark = |v: &[[usize; 2]]| v.iter().map(|p| p.map(|x| x as u32)).collect::<Vec<_>>();
    let made = |what: &str, count: u64, bad: Option<(String, Vec<[usize; 2]>)>| match bad {
        None => Found::new(what, Outcome::Holds(count)),
        Some((why, cells)) => Found { marks: mark(&cells), ..Found::new(what, Outcome::Fails(why)) },
    };
    let pairs = || (0..n).flat_map(move |a| (0..n).map(move |b| (a, b)));
    let reflexive = (0..n).find(|&a| !t.has(a, a)).map(|a| (format!("a = {0}: {0} {r} {0} でない", name(a)), vec![[a, a]]));
    let symmetric = pairs().find(|&(a, b)| t.has(a, b) && !t.has(b, a)).map(|(a, b)| (format!("a = {0}, b = {1}: {0} {r} {1} だが、{1} {r} {0} でない", name(a), name(b)), vec![[a, b], [b, a]]));
    let anti = pairs().find(|&(a, b)| a != b && t.has(a, b) && t.has(b, a)).map(|(a, b)| (format!("a = {0}, b = {1}: {0} {r} {1} かつ {1} {r} {0}", name(a), name(b)), vec![[a, b], [b, a]]));
    let transitive = pairs().filter(|&(a, b)| t.has(a, b)).find_map(|(a, b)| (0..n).find(|&c| t.has(b, c) && !t.has(a, c)).map(|c| (a, b, c)));
    let transitive = transitive.map(|(a, b, c)| (format!("a = {0}, b = {1}, c = {2}: {0} {r} {1} と {1} {r} {2} だが、{0} {r} {2} でない", name(a), name(b), name(c)), vec![[a, c], [a, b], [b, c]]));
    vec![made("反射", all, reflexive), made("対称", all * all, symmetric), made("反対称", all * all, anti), made("推移", all * all * all, transitive)]
}

/// 同値関係の類（元の番号の並び）
fn classes(t: &Table) -> Vec<Vec<usize>> {
    let n = t.names.len();
    let mut out: Vec<Vec<usize>> = Vec::new();
    for a in 0..n {
        match out.iter_mut().find(|c| t.has(c[0], a)) {
            Some(c) => c.push(a),
            None => out.push(vec![a]),
        }
    }
    out
}

pub(crate) fn relation(row: &Row, k: &str, s: &Source, name: &str) -> Result<Scene, String> {
    let r = s.relation.as_deref().unwrap_or("=");
    let sign = match r {
        "<=" => "≤".to_string(),
        ">=" => "≥".to_string(),
        "∣" => "|".to_string(),
        r if r.starts_with('⦃') => "R".into(),
        r => crate::expand::pretty_name(&crate::views::unwritten(r)),
    };
    let t = table(k, s, row)?;
    let n = t.names.len();
    let mut out = Scene::new(format!("構造 {name}（関係。元 {n} 個）"));
    let found = laws(&t, &sign);
    super::tell(&mut out, &found);
    let ok = |k: usize| found[k].out.holds();
    let (reflexive, symmetric, anti, transitive) = (ok(0), ok(1), ok(2), ok(3));
    let order = reflexive && anti && transitive;
    let classes = (reflexive && symmetric && transitive).then(|| classes(&t));
    if let Some(c) = &classes {
        let list: Vec<String> = c.iter().take(8).map(|v| format!("{{{}}}", v.iter().map(|a| t.names[*a].clone()).collect::<Vec<_>>().join(", "))).collect();
        out.note(format!("反射・対称・推移がそろう（同値関係）。類は {} 個: {}{}", c.len(), list.join("、"), if c.len() > 8 { "…" } else { "" }));
    }
    let total = order && (0..n).all(|a| (0..n).all(|b| t.has(a, b) || t.has(b, a)));
    if order {
        out.note(if total { "反射・反対称・推移がそろい、どの 2 つも比べられる（全順序）" } else { "反射・反対称・推移がそろう（半順序）。比べられない組がある" });
    }
    if !row.draw {
        return Ok(out);
    }
    let broken = found.iter().find(|f| f.out.fails() && !(f.name == "反対称" && symmetric || f.name == "対称" && (anti || order)));
    let hasse = order && row.settings.text("draw").is_none_or(|d| d == "order" || d.is_empty());
    if row.settings.text("draw") == Some("table") {
        let cells: Vec<Option<bool>> = t.on.iter().map(|b| Some(*b)).collect();
        draw::truth_table(&mut out, &t.names, &cells, &sign, broken);
        return Ok(out);
    }
    let mut g = if hasse { Graph::levels(&t.names, &|a, b| t.has(a, b)) } else { Graph::circle(&grouped(&classes, n), &t.names) };
    if let Some(c) = &classes {
        for (tone, v) in c.iter().enumerate() {
            v.iter().for_each(|a| g.tones[*a] = tone as u8 + 1);
        }
    }
    if hasse {
        out.note(format!("図は、下から上へ {sign} の順。間に別の元がある線は省いています"));
        g.covers(&mut out, &|a, b| t.has(a, b));
    } else {
        out.note(format!("図の矢印 a → b は a {sign} b（両向きなら矢じりの無い線、自分へは小さな輪）"));
        for a in 0..n {
            for b in 0..n {
                if !t.has(a, b) {
                    continue;
                }
                let lit = |a: usize, b: usize| broken.is_some_and(|f| f.marks.contains(&[a as u32, b as u32]));
                // 両向きの組は 1 本の線。片方が光るなら、その矢印だけ
                if a != b && t.has(b, a) && !lit(a, b) {
                    if a < b && !lit(b, a) {
                        g.link(&mut out, a, b);
                    }
                } else {
                    g.arrow(&mut out, a, b, 0, lit(a, b), a != b && lit(b, a));
                }
            }
        }
        if let Some(f) = broken {
            // 足りない矢印は破線
            for m in f.marks.iter().filter(|m| !t.has(m[0] as usize, m[1] as usize)) {
                g.missing(&mut out, m[0] as usize, m[1] as usize);
            }
            out.note(format!("光る矢印は「{}」の反例。破線は、足りない矢印", f.name));
        }
    }
    g.nodes(&mut out);
    Ok(out)
}

/// 円に並べる順（類ごとにまとめる）
fn grouped(classes: &Option<Vec<Vec<usize>>>, n: usize) -> Vec<usize> {
    classes.as_ref().map_or_else(|| (0..n).collect(), |c| c.concat())
}
