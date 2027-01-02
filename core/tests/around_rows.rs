//! 式は替えず、周り（関係の無い行・スライダーの値・表示範囲・2D と 3D）だけを替えても、答えが変わらないこと。
//! 大きな組で探す道具は `core/scripts/fuzz/around.mjs`、関係の無い行を外す段は `core/src/unrelated_rows.rs`

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::views::look;

/// 行（最後が調べる行）と、その下の行・スライダーで読んだ、種類の文と注
fn kind(rows: &[&str], below: &[&str], sliders: &[(&str, f64)], half: f64, flat: bool) -> String {
    graph_core::mesh::set_fixed_timing(true);
    graph_core::equation::set_flat_view(flat);
    let params: Params = sliders.iter().map(|(n, v)| (n.to_string(), (*v).into())).collect();
    let (own, above) = rows.split_last().unwrap();
    let mut own = [own.to_string()];
    let defs = [above, below].concat().join("\n");
    let view = [-half, half, -half, half, -half, half];
    let read = graph_core::generic::install(&defs, &mut own, &params).and_then(|_defs| look(&own[0], &params, &Space::standard(), view, flat, "line=true"));
    read.map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

fn truth(kind: &str) -> &str {
    let at = |w: &str| kind.find(w).unwrap_or(usize::MAX);
    match at("（真）").cmp(&at("（偽）").min(at("としては偽"))) {
        std::cmp::Ordering::Less => "真",
        std::cmp::Ordering::Greater => "偽",
        std::cmp::Ordering::Equal => "",
    }
}

fn slider(row: &str) -> Option<(&str, f64)> {
    let (n, v) = row.strip_prefix('$')?.split_once('=')?;
    Some((n, v.parse().unwrap()))
}

/// 表の行を、組ごとに新しいスレッドで
fn each(check: fn(&str, &[&str], &[&str]) -> Vec<String>) -> Vec<String> {
    let table: Vec<&'static str> = include_str!("data/around_rows.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    assert!(table.iter().filter(|l| l.starts_with('真')).count() >= 20 && table.iter().filter(|l| l.starts_with('偽')).count() >= 20);
    let one = move |l: &'static str| {
        let cells: Vec<&str> = l.split('\t').collect();
        let rows: Vec<&str> = cells[1].split(" ; ").collect();
        let around: Vec<&str> = cells[2].split(" ;; ").collect();
        check(cells[0], &rows, &around)
    };
    table.into_iter().flat_map(|l| std::thread::Builder::new().stack_size(64 << 20).spawn(move || one(l)).unwrap().join().unwrap()).collect()
}

#[test]
fn rows_and_sliders_around_do_not_change_the_truth() {
    let bad = each(|want, rows, around| {
        let mut bad = Vec::new();
        let mut see = |name: &str, got: String| {
            if truth(&got) != want {
                bad.push(format!("［{want}］{} {name}: {got}", rows.join(" ; ")));
            }
        };
        see("だけ", kind(rows, &[], &[], 5.0, true));
        for a in around {
            match slider(a) {
                Some(s) => see(a, kind(rows, &[], &[s], 5.0, true)),
                None => {
                    see(&format!("の上に {a}"), kind(&[&[*a], rows].concat(), &[], &[], 5.0, true));
                    see(&format!("の下に {a}"), kind(rows, &[a], &[], 5.0, true));
                }
            }
        }
        // 全部をまとめて
        let sliders: Vec<(&str, f64)> = around.iter().filter_map(|a| slider(a)).collect();
        let below: Vec<&str> = around.iter().copied().filter(|a| slider(a).is_none()).chain([""]).collect();
        see("に全部", kind(rows, &below, &sliders, 5.0, true));
        bad
    });
    assert!(bad.is_empty(), "{} 個:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn the_view_does_not_change_the_truth() {
    let bad = each(|want, rows, _| {
        let mut bad = Vec::new();
        for (half, flat) in [(0.5, true), (1000.0, true), (5.0, false)] {
            let got = kind(rows, &[], &[], half, flat);
            if truth(&got) != want {
                bad.push(format!("［{want}］{} ±{half}・2D {flat}: {got}", rows.join(" ; ")));
            }
        }
        bad
    });
    assert!(bad.is_empty(), "{} 個:\n{}", bad.len(), bad.join("\n"));
}

/// 同じ名前でも、束縛の外に出ていれば、スライダーの値が入る
#[test]
fn free_letters_take_the_value() {
    for (rows, slider, want) in [
        (&["@sum(k,1,n) k=10"][..], ("n", 4.0), "真"),
        (&["@sum(k,1,n) k=10"], ("n", 5.0), "偽"),
        (&["@int(t,0,a)(2t) =9"], ("a", 3.0), "真"),
        (&["@int(t,0,a)(2t) =9"], ("a", 2.0), "偽"),
        (&["f(a)=a^(2)", "f(a+1)=16"], ("a", 3.0), "真"),
        (&["f(a)=a^(2)", "f(a+1)=16"], ("a", 2.0), "偽"),
        (&["⦃x∣(x∈ℝ)∧(x^(2)<a)⦄=(-2,2)"], ("a", 4.0), "真"),
        (&["⦃x∣(x∈ℝ)∧(x^(2)<a)⦄=(-2,2)"], ("a", 5.0), "偽"),
    ] {
        let got = kind(rows, &[], &[slider], 5.0, true);
        assert_eq!(truth(&got), want, "{rows:?} {slider:?}: {got}");
    }
}

/// 表示範囲の外で決まる主張: 断らずに逆の真偽を言わない（`core/scripts/fuzz/views.txt`）
#[test]
fn claims_decided_outside_the_view() {
    let mut told = 0;
    let mut bad = Vec::new();
    let table: Vec<&str> = include_str!("../scripts/fuzz/views.txt").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    for l in &table {
        let (want, rows) = l.split_once('\t').unwrap();
        let rows: Vec<&str> = rows.split(" ; ").collect();
        for half in [0.5, 10.0, 1000.0] {
            let got = kind(&rows, &[], &[], half, true);
            told += usize::from(truth(&got) == want);
            if truth(&got) != want && (!truth(&got).is_empty() && !got.contains("表示範囲") || got.contains("成分の数が違います")) {
                bad.push(format!("［{want}］{} ±{half}: {got}", rows.join(" ; ")));
            }
        }
    }
    assert!(bad.is_empty(), "{} 個:\n{}", bad.len(), bad.join("\n"));
    assert!(told * 100 >= table.len() * 3 * 90, "真偽の言えた数 {told}");
}

/// 表示範囲に番号が 1 つも無くても、前の行と違う数列だと言う
#[test]
fn another_sequence_is_told_in_any_view() {
    for (row, different) in [("a_(n)=2^(n+1)-3", false), ("a_(n)=2^(n+1)+3", true)] {
        for half in [0.5, 10.0] {
            let got = kind(&["a_(n+1)=2a_(n)+3", row], &[], &[("a1", 1.0)], half, true);
            assert_eq!(got.contains("とは違う数列です"), different, "{row} ±{half}: {got}");
        }
    }
}

/// 前に読んだ一覧の注が、答えの文の同じ行に残らない
#[test]
fn notes_of_the_last_sheet_are_forgotten() {
    let row = ["BB'=E", "(BA)'(BA)=A'B'BA"];
    let alone = std::thread::spawn(move || kind(&row, &[], &[], 5.0, true)).join().unwrap();
    assert!(alone.contains("（真）") && !alone.contains("2 行"), "{alone}");
    let before = kind(&["A^(T)A=E", "@det A=1", "@det (A-B)= @det (E-A^(T)B)"], &[], &[], 5.0, true);
    assert!(before.contains("上の 2 行"), "{before}");
    assert_eq!(kind(&row, &[], &[], 5.0, true), alone);
}

/// 画面と同じ口（`plot`）と、厳密値の口（`exact_eval`）でも、束縛された文字にスライダーの値が入らない
#[test]
fn the_screen_and_the_exact_value_agree() {
    for (def, row, name, want) in [
        ("", "@forall(m∈⦃1,2,3,4,5,6⦄) phi (m)= @sum(j,1,m) @cases(1, gcd (j,m)=1; 0)", "j", "真"),
        ("", "@forall(m∈⦃1,2,3,4,5,6⦄) phi (m)= @sum(j,2,m) @cases(1, gcd (j,m)=1; 0)", "j", "偽"),
        ("x=3", "@int(x,2,5)(g'(x)) =g(5)-g(2)", "q", "真"),
        ("x=3", "@int(x,2,5)(g'(x)) =g(5)+g(2)", "q", "偽"),
    ] {
        // 画面は、どの行にも ⚙ の値の文を添える（その文の中の字は、名前でない）
        let mut s = sets::Sets::new().slider(name, 3.0).set("line=true").set("joined=true");
        if !def.is_empty() {
            s = s.def(def);
        }
        let got = s.shape(row).kind;
        assert_eq!(truth(&got), want, "{def} ; {row}: {got}");
    }
    for (row, name, want) in [("@sum(j,1,6) j^(2)", "j", "91"), ("@int(s,0,3)(s^(2))", "s", "9"), ("@prod(k,1,5) k", "k", "120")] {
        for value in [2.0, 0.5] {
            let r = graph_core::exact_eval(row, "", name, &[value, 0.0], &format!("{name}=pi/3"), 0.0);
            assert_eq!(r.latex(), want, "{name}={value} ; {row}");
        }
    }
    let r = graph_core::exact_eval("@sum(j,1,n) j^(2)", "", "n", &[6.0, 0.0], "", 0.0);
    // 外にも出る n は、n の式のまま
    assert!(r.latex().contains('n'), "{}", r.latex());
}
