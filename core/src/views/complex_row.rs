//! 複素数の行（画面の `web/src/lib/complexRow.ts`）の、枝を続けた値と逆像（文書 44 の CN7・CN8）。
//!
//! 行の絵は変えない。画面が `view_ask('complexrow', …)` で頼む口だけ。行は写像の行（`f(z)=…`・`@conformal(…)`）、引数は「仕事;数,…」。
//!
//! | 仕事 | 頼み | 答え（見出しの JSON） |
//! |---|---|---|
//! | `follow` | `follow;近さ;k,j,k,j,…;x,y,x,y,…`（番号が空なら主値から） | `{"spots":[…], "path":[…], "sheets":[…], "main":[u,v], "stop":…}` |
//! | `branches` | `branches;x0,x1,y0,y1` | `{"points":[[x,y],…], "full":true}` 枝分かれの起きる点 |
//! | `preimage` | `preimage;x0,x1,y0,y1;u,v` | `{"state":"all", "roots":[[x,y,重複度,縁の上か],…]}` |
//!
//! 計算の中身は [`crate::branch::carry`] と [`roots`]。説明の文は画面で作る（`web/src/lib/complexBranch.ts`）

pub(crate) mod roots;

use super::image_pane::PlaneMap;
use super::{Answer, Row};
use crate::branch::carry::{Carrier, Shape, Sheet, Why};
use crate::functions::Func;
use num_complex::Complex64 as C;
use roots::{Doubt, Root};

pub fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    let _origin = crate::origin::Scope::enter([0.0; 3]);
    let bad = || "内部エラー: 複素数の行の頼みの形が合っていません".to_string();
    let parts: Vec<&str> = args.split(';').collect();
    let nums = |k: usize| -> Result<Vec<f64>, String> {
        let text = parts.get(k).ok_or_else(bad)?;
        text.split(',').filter(|t| !t.is_empty()).map(|t| t.trim().parse::<f64>().ok().filter(|v| v.is_finite()).ok_or_else(bad)).collect()
    };
    let rect = |k: usize| <[f64; 4]>::try_from(nums(k)?).ok().filter(|r| r[0] < r[1] && r[2] < r[3]).ok_or_else(bad);
    let map = PlaneMap::read(row)?;
    let vars = PlaneMap::VARS;
    let e = map.complex.as_ref().ok_or("複素数の関数 f(z) ではありません")?;
    let head = match parts[0] {
        "follow" => {
            let near = *nums(1)?.first().filter(|v| **v >= 0.0).ok_or_else(bad)?;
            let sheets: Vec<Sheet> = nums(2)?.chunks_exact(2).map(|p| (p[0] as i64, p[1] as usize)).collect();
            let path: Vec<C> = nums(3)?.chunks_exact(2).map(|p| C::new(p[0], p[1])).collect();
            match Carrier::new(e, vars, row.params) {
                Err(name) => format!("{{\"none\":\"{name}\"}}"),
                Ok(c) => follow(&c, near, &sheets, &path, &map).ok_or_else(bad)?,
            }
        }
        "branches" => match Carrier::new(e, vars, row.params) {
            Err(_) => "{\"points\":[],\"full\":false}".into(),
            Ok(c) => {
                let (points, full) = roots::branch_points(&c, vars, rect(1)?, row.params);
                format!("{{\"points\":[{}],\"full\":{full}}}", points.into_iter().map(point).collect::<Vec<_>>().join(","))
            }
        },
        "preimage" => {
            let w = nums(2)?;
            let [u, v] = <[f64; 2]>::try_from(w).map_err(|_| bad())?;
            // n 乗根は、i のある式と同じ主値で
            let e = roots::in_z(&crate::branch::principal_roots(e), vars);
            let at = |z: &[C]| map.at(&z.iter().map(|z| [z.re, z.im]).collect::<Vec<_>>()).into_iter().map(|[u, v]| C::new(u, v)).collect::<Vec<_>>();
            preimage(roots::solve(e.as_ref(), C::new(u, v), rect(1)?, row.params, &at))
        }
        _ => return Err(bad()),
    };
    Ok(Answer { head, data: Vec::new() })
}

fn point(z: C) -> String {
    let num = |v: f64| if v.is_finite() { format!("{v}") } else { "null".into() };
    if z.re.is_finite() && z.im.is_finite() { format!("[{},{}]", num(z.re), num(z.im)) } else { "null".into() }
}

fn shape(s: Shape) -> String {
    match s {
        Shape::Root(p, q) => format!("{{\"kind\":\"root\",\"p\":{p},\"q\":{q}}}"),
        Shape::Power(_) | Shape::Turn => "{\"kind\":\"power\"}".into(),
        Shape::Shift(f) => {
            let name = match f {
                Func::Ln => "ln",
                Func::Log10 => "log",
                f => f.names().first().copied().unwrap_or(""),
            };
            format!("{{\"kind\":\"{name}\"}}")
        }
    }
}

/// 道の点ごとの続けた値と、終わりの枝の番号・主値・止まった理由
fn follow(c: &Carrier, near: f64, sheets: &[Sheet], path: &[C], map: &PlaneMap) -> Option<String> {
    let shapes = c.shapes();
    let mut now = c.begin(*path.first()?, sheets);
    // 続きから（番号が渡された）なら、出発の点は前に確かめてある
    let mut stop = if sheets.is_empty() && !shapes.is_empty() { c.close(&now, near) } else { None };
    let mut values = vec![if stop.is_none() { c.value(&now) } else { C::new(f64::NAN, 0.0) }];
    for &z in &path[1..] {
        if stop.is_none() {
            match c.walk(&now, z, near) {
                Ok(s) => now = s,
                Err((s, why)) => (now, stop) = (s, Some(why)),
            }
        }
        values.push(if stop.is_none() { c.value(&now) } else { C::new(f64::NAN, 0.0) });
    }
    let end = path[path.len() - 1];
    let [u, v] = map.at(&[[end.re, end.im]])[0];
    let main = C::new(u, v);
    // 主値と同じ枝の値は、同じ数にする（計算の道の違いで、最後の桁が変わらないように）
    if let Some(w) = values.last_mut() {
        if (*w - main).norm() <= 1e-12 * (1.0 + main.norm()) {
            *w = main;
        }
    }
    let stop = stop.map_or("null".to_string(), |s| {
        let (why, spot, value) = match s.why {
            Why::Branch { spot, value } => ("branch", spot, value.map_or("null".into(), point)),
            Why::Broken { spot } => ("broken", spot, "null".into()),
            Why::Budget => ("budget", 0, "null".into()),
        };
        format!("{{\"why\":\"{why}\",\"spot\":{spot},\"value\":{value},\"at\":{}}}", point(s.at))
    });
    let list = |v: Vec<String>| v.join(",");
    Some(format!(
        "{{\"spots\":[{}],\"path\":[{}],\"sheets\":[{}],\"main\":{},\"stop\":{stop}}}",
        list(shapes.into_iter().map(shape).collect()),
        list(values.into_iter().map(point).collect()),
        list(now.sheets.iter().map(|(k, j)| format!("[{k},{j}]")).collect()),
        point(main),
    ))
}

fn preimage(a: roots::Answer) -> String {
    let list = |v: Vec<Root>| v.into_iter().map(|r| format!("[{},{},{},{}]", r.at.re, r.at.im, r.order, u8::from(r.edge))).collect::<Vec<_>>().join(",");
    match a {
        roots::Answer::All(v) => format!("{{\"state\":\"all\",\"roots\":[{}]}}", list(v)),
        roots::Answer::Some(v, d) => {
            let why = match d {
                Doubt::NotHolomorphic => "holomorphic",
                Doubt::Essential => "essential",
                Doubt::Values => "values",
                Doubt::Mismatch => "mismatch",
            };
            format!("{{\"state\":\"some\",\"why\":\"{why}\",\"roots\":[{}]}}", list(v))
        }
        roots::Answer::Many(n) => format!("{{\"state\":\"many\",\"count\":{n},\"roots\":[]}}"),
        roots::Answer::Everywhere => "{\"state\":\"everywhere\",\"roots\":[]}".into(),
        roots::Answer::Curve => "{\"state\":\"curve\",\"roots\":[]}".into(),
    }
}
