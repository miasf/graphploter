//! 確率の推移（マルコフ連鎖。文書 30 の DF11）: 推移の図・落ち着く先・吸収確率・道すじと、値になる名前。答えは手で求めたもの
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Part, Role, Scene, Target, Write};
use view::{points, Sheet};

fn near(a: f64, b: f64) {
    assert!((a - b).abs() <= 1e-9 * b.abs().max(1.0), "{a} と {b}");
}

fn same(a: &[f64], b: &[f64]) {
    assert_eq!(a.len(), b.len(), "{a:?} と {b:?}");
    a.iter().zip(b).for_each(|(a, b)| near(*a, *b));
}

/// 式の値（`y = 式` のグラフの x = 0.3 での高さ）
fn value(defs: &[&str], e: &str) -> f64 {
    let row = format!("y={e}");
    let mut rows = defs.to_vec();
    rows.push(&row);
    Sheet::new(&rows).graph(defs.len(), &[0.3])[0]
}

fn list(defs: &[&str], e: &str, n: usize) -> Vec<f64> {
    let own = format!("Q={e}");
    let mut all = defs.to_vec();
    all.push(&own);
    (1..=n).map(|k| value(&all, &format!("Q_({k})"))).collect()
}

/// 行列の行の推移の図
fn chart(m: &str) -> Sheet {
    Sheet::new(&[m]).set("chain", true)
}

fn notes(s: &Scene) -> String {
    s.notes.join("\n")
}

#[track_caller]
fn says(s: &Scene, text: &str) {
    assert!(notes(s).contains(text), "「{text}」が無い:\n{}", notes(s));
}

/// ▶ の k 番目のコマの、n 個の状態の割合（丸の濃さから）
fn share(s: &Scene, k: usize, n: usize) -> Vec<f64> {
    let f = s.frames.as_ref().expect("コマ");
    let t = f.tracks.iter().find(|t| t.part == Part::Values).expect("濃さ");
    let Target::Fills(_) = t.target else { panic!("丸でない") };
    let one = t.data.len() / f.times.len();
    (0..n).map(|i| t.data[k * one + i * one / n]).collect()
}

const WEATHER: &str = "P= ⟦0.9,0.1;0.5,0.5⟧";
/// 4 つ持ちになるか 0 になるまで続ける賭け（勝つ確率 1/2）
const RUIN: &str = "P= ⟦1,0,0,0,0;1/2,0,1/2,0,0;0,1/2,0,1/2,0;0,0,1/2,0,1/2;0,0,0,0,1⟧";
const TURN2: &str = "P= ⟦0,1;1,0⟧";
const TURN3: &str = "P= ⟦0,1,0;0,0,1;1,0,0⟧";
/// 行き来の無い 2 つのかたまり
const SPLIT: &str = "P= ⟦1/2,1/2,0,0;1/4,3/4,0,0;0,0,0,1;0,0,1/3,2/3⟧";

// ---- 何を描くか ----

#[test]
fn off_by_default() {
    // ⚙ を入れなければ、今までの行列の行
    assert!(!Sheet::new(&[WEATHER]).kind(0).contains("推移"));
    let s = chart(WEATHER);
    assert!(s.kind(0).contains("推移の図（2 状態）"), "{}", s.kind(0));
    assert_eq!(s.read(0).unwrap().def.as_deref(), Some("P"));
}

#[test]
fn arrows_carry_probabilities() {
    let s = chart(WEATHER).scene(0);
    let mut tags: Vec<&str> = s.arrows.iter().map(|a| a.tag.as_str()).filter(|t| t.starts_with("0.")).collect();
    tags.sort_unstable();
    assert_eq!(tags, ["0.1", "0.5", "0.5", "0.9"]);
    // 太さは確率に比例する: 帯の初めの 1 切れの幅
    let l = &s.fills[0];
    let p = points(l);
    let width = |k: usize| {
        let a = l.pieces[k] as usize;
        (p[a][0] - p[a + 1][0]).hypot(p[a][1] - p[a + 1][1])
    };
    assert_eq!(l.tags, ["1 → 1: 0.9", "1 → 2: 0.1", "2 → 1: 0.5", "2 → 2: 0.5"]);
    near(width(0) / width(1), 9.0);
    near(width(2) / width(1), 5.0);
    // 確率 0 の矢印は無い
    assert_eq!(chart(TURN3).scene(0).fills[0].tags, ["1 → 2: 1", "2 → 3: 1", "3 → 1: 1"]);
}

#[test]
fn names_and_dragged_circles() {
    let s = chart(WEATHER).set("mcnames", "晴れ、雨").set("mcx1", 3).set("mcy1", -2).scene(0);
    assert_eq!(s.fills[0].tags[1], "晴れ → 雨: 0.1");
    assert_eq!(s.handles[1].at, [3.0, -2.0, 0.0]);
    assert_eq!(s.handles[1].write, [Write::Setting("mcx1".into()), Write::Setting("mcy1".into()), Write::None]);
    // 足りない名前は番号
    assert_eq!(chart(WEATHER).set("mcnames", "晴れ").scene(0).fills[0].tags[1], "晴れ → 2: 0.1");
}

#[test]
fn matrices_that_are_not_probabilities() {
    let s = chart("P= ⟦0.9,0.2;0.5,0.5⟧");
    assert!(s.kind(0).contains("確率の行列ではない"));
    let s = s.scene(0);
    says(&s, "1 の行の和が 11/10");
    says(&s, "確率としては読めません");
    assert!(s.frames.is_none() && s.graphs.is_empty());
    // 有向の図は描く
    assert_eq!(s.fills[0].tags.len(), 4);
    let s = chart("P= ⟦-1/2,3/2;0,1⟧").scene(0);
    says(&s, "負の成分があり（1 → 1 が −0.5）");
    assert!(s.fills.iter().any(|l| l.role == Role::Warn));
    // 0.33 を 3 つ足しても 1 にならない
    says(&chart("P= ⟦0.33,0.33,0.33;1,0,0;0,1,0⟧").scene(0), "99/100");
    assert!(chart("P= ⟦1,0,0;0,1,0⟧").error(0).contains("正方行列"));
    assert!(chart("P= ⟦q,1-q;1,0⟧").error(0).contains("値の決まっていない"));
}

#[test]
fn columns_that_sum_to_one() {
    let m = "P= ⟦0.9,0.5;0.1,0.5⟧";
    let s = chart(m).scene(0);
    says(&s, "列の和は、どれも 1 です");
    assert!(s.actions.iter().any(|a| a.what == Act::Set("mcby".into(), "cols".into())));
    let s = chart(m).set("mcby", "cols").scene(0);
    assert_eq!(s.fills[0].tags[1], "1 → 2: 0.1");
    says(&s, "π = (5/6, 1/6)");
}

// ---- 落ち着く先 ----

#[test]
fn two_states() {
    // π の比は、出る確率の逆比 0.5 : 0.1
    let s = chart(WEATHER).scene(0);
    says(&s, "定常分布 π = (5/6, 1/6)（1 つだけ）");
    says(&s, "どの分布から始めても");
    // 札: 平均 6/5 歩ごとに戻る
    let discs = s.fills.iter().find(|l| l.pick == "mcinit").unwrap();
    assert_eq!(discs.tags, ["1: 入った後にいる割合 5/6、平均 6/5 歩ごとに戻る", "2: 入った後にいる割合 1/6、平均 6 歩ごとに戻る"]);
}

#[test]
fn period_two() {
    let s = chart(TURN2).scene(0);
    says(&s, "周期 2");
    says(&s, "π = (1/2, 1/2)");
    says(&s, "収束せず、2 歩ごとに (1, 0) → (0, 1) をくり返します");
    // 半分ずつから始めれば、動かない
    says(&chart(TURN2).set("mcinit", "(1/2,1/2)").scene(0), "周期があっても定常分布に収束します");
}

#[test]
fn period_three() {
    let s = chart(TURN3).set("mcinit", "(1/2,1/2,0)").scene(0);
    says(&s, "周期 3");
    says(&s, "3 歩ごとに (1/2, 1/2, 0) → (0, 1/2, 1/2) → (1/2, 0, 1/2)");
    // 4 つの輪（周期 4）でも、(1/2,0,1/2,0) からなら 2 歩ごと
    let s = chart("P= ⟦0,1,0,0;0,0,1,0;0,0,0,1;1,0,0,0⟧").set("mcinit", "(1/2,0,1/2,0)").scene(0);
    says(&s, "周期 4");
    says(&s, "2 歩ごとに (1/2, 0, 1/2, 0) → (0, 1/2, 0, 1/2)");
}

#[test]
fn a_shortcut_breaks_the_period() {
    // 3 つの輪に、2 から 1 への近道（周期 gcd(3, 2) = 1）。π₁ = π₂ = 2π₃ → (2/5, 2/5, 1/5)
    let s = chart("P= ⟦0,1,0;1/2,0,1/2;1,0,0⟧").scene(0);
    assert!(!notes(&s).contains("周期"));
    says(&s, "π = (2/5, 2/5, 1/5)");
}

#[test]
fn gambling_until_ruin() {
    // 2 つ持ちから始めると半々、1 つなら 3/4 で破産。平均の歩数は i(4 − i)
    let s = chart(RUIN).set("mcinit", "2").set("mcnames", "0,1,2,3,4").scene(0);
    says(&s, "再帰類（入ると出られない状態の集まり）: 0・4。いつか出ていく状態: {1, 2, 3}");
    says(&s, "定常分布は 1 つに決まりません");
    says(&s, "1 から: 0 へ 3/4、4 へ 1/4、平均 3 歩で入る");
    says(&s, "2 から: 0 へ 1/2、4 へ 1/2、平均 4 歩で入る");
    says(&s, "収束する先は (1/2, 0, 0, 0, 1/2)");
    // 勝つ確率 1/3: 1 つ持ちの破産は ((q/p)¹ − (q/p)³)/(1 − (q/p)³) = 6/7（q/p = 2、3 で終わり）
    let s = chart("P= ⟦1,0,0,0;2/3,0,1/3,0;0,2/3,0,1/3;0,0,0,1⟧").scene(0);
    says(&s, "2 から: 1 へ 6/7、4 へ 1/7、平均 12/7 歩で入る");
}

#[test]
fn two_separate_groups() {
    let s = chart(SPLIT).set("mcinit", "(1/2,0,1/2,0)").scene(0);
    says(&s, "再帰類（入ると出られない状態の集まり）: {1, 2}・{3, 4}");
    says(&s, "{1, 2} の (1/3, 2/3, 0, 0)");
    says(&s, "{3, 4} の (0, 0, 1/4, 3/4)");
    says(&s, "収束する先は (1/6, 1/3, 1/8, 3/8)");
    // かたまりごとに色を分ける
    let tones: Vec<u8> = s.fills[..2].iter().map(|l| l.tone).collect();
    assert_eq!(tones, [0, 1]);
}

#[test]
fn absorbed_into_a_cycle() {
    // 1 から 2 か 3 へ半々に入り、2 ⇄ 3 を行き来: 入る確率が同じなので落ち着く
    let s = chart("P= ⟦0,1/2,1/2;0,0,1;0,1,0⟧").scene(0);
    says(&s, "{2, 3}、周期 2");
    says(&s, "周期があっても定常分布に収束します");
    // 偏って入れば、行き来が残る: 1 歩目は (0, 2/3, 1/3)
    let s = chart("P= ⟦0,2/3,1/3;0,0,1;0,1,0⟧").scene(0);
    says(&s, "2 歩ごとに (0, 1/3, 2/3) → (0, 2/3, 1/3)");
}

#[test]
fn staying_put_and_one_state() {
    // 単位行列: どの状態も自分だけのかたまりで、どの分布も動かない
    let s = chart("P= ⟦1,0;0,1⟧").set("mcinit", "(1/3,2/3)").scene(0);
    says(&s, "再帰類（入ると出られない状態の集まり）: 1・2");
    says(&s, "収束する先は (1/3, 2/3)");
}

#[test]
fn bigger_than_six_states() {
    // 8 つの輪を左右に半々: 周期 2、π はどれも 1/8
    let n = 8;
    let rows: Vec<String> = (0..n).map(|i| (0..n).map(|j| if (i + 1) % n == j || (j + 1) % n == i { "1/2" } else { "0" }).collect::<Vec<_>>().join(",")).collect();
    let s = chart(&format!("⟦{}⟧", rows.join(";"))).scene(0);
    says(&s, "周期 2");
    says(&s, "π = (1/8, 1/8, 1/8, 1/8, 1/8, 1/8, 1/8, 1/8)");
}

#[test]
fn irrational_entries_are_numeric() {
    let s = chart("P= ⟦1-sqrt(2)/2,sqrt(2)/2;sqrt(2)/2,1-sqrt(2)/2⟧").scene(0);
    says(&s, "π = (0.5, 0.5)");
    says(&s, "数値で求めた値");
    assert!(!notes(&chart(WEATHER).scene(0)).contains("数値"));
}

#[test]
fn sliders_in_the_matrix() {
    let m = "P= ⟦1-a,a;b,1-b⟧";
    let at = |a: f64, b: f64| Sheet::new(&[m]).set("chain", true).param("a", a).param("b", b);
    says(&at(0.2, 0.3).scene(0), "π = (3/5, 2/5)");
    assert!(at(0.2, 0.3).read(0).unwrap().used_params.contains(&"a".to_string()));
    // 端: a = 0 なら 1 に吸い込まれ、a = b = 1 なら周期 2、a = b = 0 なら 2 つに分かれる
    says(&at(0.0, 0.5).scene(0), "2 から: 1 へ 1、平均 2 歩で入る");
    says(&at(1.0, 1.0).scene(0), "周期 2");
    says(&at(0.0, 0.0).scene(0), "1 つに決まりません");
    says(&at(1.2, 0.5).scene(0), "確率としては読めません");
}

// ---- 初めの分布と ▶ ----

#[test]
fn steps_agree_with_the_written_power() {
    let init = "(1/4,3/4)";
    let s = chart(WEATHER).set("mcinit", init).set("mcn", 12).scene(0);
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.times.len(), 13);
    assert_eq!(f.texts[0], "n = 0: (1/4, 3/4)");
    // 1 歩後は (1/4·0.9 + 3/4·0.5, …) = (3/5, 2/5)
    assert_eq!(f.texts[1], "n = 1: (3/5, 2/5)");
    for n in [1, 2, 3, 7, 12] {
        let written = list(&[WEATHER], &format!(" ⟦1/4,3/4⟧ P^({n})"), 2);
        same(&share(&s, n, 2), &written);
    }
    // 組で書いた横の並びも、同じ値
    same(&list(&[WEATHER], "(1/4,3/4)P^(3)", 2), &share(&s, 3, 2));
    // 棒の高さも同じ割合: 1 コマの上の端の比
    let (at, bars) = f.tracks.iter().find_map(|t| if let (Target::Fills(k), Part::All) = (t.target, t.part) { Some((k, &t.data)) } else { None }).unwrap();
    let one = 3 * s.fills[at].len();
    let height = |k: usize, i: usize| bars[k * one + i * 18 + 7] - bars[k * one + i * 18 + 1];
    near(height(1, 0) / height(1, 1), 1.5);
}

#[test]
fn starts_from_a_row_with_a_name() {
    let rows = [WEATHER, "s=(0,1)"];
    let s = Sheet::new(&rows).set("chain", true).set("mcinit", "s");
    same(&share(&s.scene(0), 1, 2), &[0.5, 0.5]);
    assert!(s.read(0).unwrap().used.contains(&"s".to_string()));
    // 番号（0 から）と、式の割合にスライダー
    same(&share(&chart(WEATHER).set("mcinit", 1).scene(0), 0, 2), &[0.0, 1.0]);
    let s = chart(WEATHER).set("mcinit", "(c,1-c)").param("c", 0.2);
    same(&share(&s.scene(0), 0, 2), &[0.2, 0.8]);
    assert!(s.read(0).unwrap().used_params.contains(&"c".to_string()));
}

#[test]
fn starts_that_are_not_distributions() {
    for (init, why) in [("(1/2,1/3)", "和が 1 でない（5/6）"), ("(2,-1)", "2 番目が負"), ("(1,0,0)", "2 個の数の組"), ("(1/2,q)", "値の決まっていない"), ("5", "初めの状態 6 がありません"), ("(1/2,", "読めません")] {
        let s = chart(WEATHER).set("mcinit", init).scene(0);
        says(&s, why);
        // 図と定常分布は出し、▶ は出さない
        says(&s, "π = (5/6, 1/6)");
        assert!(s.frames.is_none());
    }
}

#[test]
fn many_steps_skip_frames_but_not_steps() {
    let s = chart(WEATHER).set("mcn", 100_000).scene(0);
    let f = s.frames.as_ref().unwrap();
    assert!(f.times.len() <= 602);
    assert_eq!(*f.times.last().unwrap(), 100_000.0);
    same(&share(&s, f.times.len() - 1, 2), &[5.0 / 6.0, 1.0 / 6.0]);
    says(&s, "167 歩おきに見せています");
}

// ---- 1 本の道すじ ----

#[test]
fn a_path_follows_the_arrows() {
    let s = chart(TURN3).set("mcplay", "path").set("mcwalk", 30).scene(0);
    let f = s.frames.as_ref().unwrap();
    // 輪を回るだけなので、30 歩で 1 が 11 回、2 と 3 が 10 回ずつ
    same(&share(&s, f.times.len() - 1, 3), &[11.0 / 31.0, 10.0 / 31.0, 10.0 / 31.0]);
    let whole: Vec<&String> = f.times.iter().zip(&f.texts).filter(|(t, _)| t.fract() == 0.0).map(|(_, s)| s).collect();
    assert_eq!(whole[..4], ["n = 0: 1", "n = 1: 2", "n = 2: 3", "n = 3: 1"]);
    // 整数の歩では、動く点は丸の中（つまむ点のすぐ上）
    let t = f.tracks.iter().find(|t| matches!(t.target, Target::Points(_))).unwrap();
    let k = f.times.iter().position(|t| *t == 1.0).unwrap();
    let at = s.handles[1].at;
    near(t.data[3 * k], at[0]);
    assert!((0.0..1.0).contains(&(t.data[3 * k + 1] - at[1])));
}

#[test]
fn a_long_path_approaches_the_stationary_share() {
    let run = |seed: u32| chart(WEATHER).set("mcplay", "path").set("mcwalk", 50_000).set("seed", seed).scene(0);
    let s = run(1);
    let last = share(&s, s.frames.as_ref().unwrap().times.len() - 1, 2);
    // いた割合のばらつき（標準偏差）は 50,000 歩で 0.0026 ほど
    assert!((last[0] - 5.0 / 6.0).abs() < 0.013, "{last:?}");
    // 種が同じなら同じ道、違えば違う道
    assert_eq!(share(&run(1), 5, 2), share(&s, 5, 2));
    assert_ne!(share(&run(2), 5, 2), share(&s, 5, 2));
    assert!(s.actions.iter().any(|a| a.what == Act::Set("seed".into(), "2".into())));
    assert_eq!(s.graphs.len(), 2);
}

#[test]
fn a_path_ends_in_an_absorbing_state() {
    let s = chart(RUIN).set("mcplay", "path").set("mcinit", "2").set("mcwalk", 400).scene(0);
    let end = s.frames.as_ref().unwrap().texts.last().unwrap().clone();
    assert!(end == "n = 400: 1" || end == "n = 400: 5", "{end}");
}

// ---- 値になる名前 ----

#[test]
fn stationary_as_a_value() {
    same(&list(&[WEATHER], "{stationary} (P)", 2), &[5.0 / 6.0, 1.0 / 6.0]);
    // πP = π（横の並びのまま掛けられる）
    same(&list(&[WEATHER], "{stationary} (P)P", 2), &[5.0 / 6.0, 1.0 / 6.0]);
    // いつか出ていく状態は 0
    same(&list(&[], "{stationary} (⟦0,1/2,1/2;0,1/2,1/2;0,1/4,3/4⟧)", 3), &[0.0, 1.0 / 3.0, 2.0 / 3.0]);
    // 列の和が 1 の向きなら、縦の並びで Mπ = π
    let m = "M= ⟦0.9,0.5;0.1,0.5⟧";
    same(&list(&[m], "M {stationary} (M)", 2), &[5.0 / 6.0, 1.0 / 6.0]);
    let two = Sheet::new(&[SPLIT, "Q={stationary} (P)", "y=Q_(1)"]).error(2);
    assert!(two.contains("1 つに決まりません"), "{two}");
    assert!(Sheet::new(&["y=abs({stationary} (⟦1,1;0,1⟧))"]).error(0).contains("行の和"));
}

#[test]
fn rows_with_only_the_name() {
    // キーで入る式だけの行も、値が説明に出て、点として描ける
    let s = Sheet::new(&[WEATHER, "{stationary} (P)", "(1,0)P^(2)", "{absorbtime} (P)"]);
    assert_eq!(s.kind(1), "点（定常分布 π = (5/6, 1/6)）");
    assert!(s.kind(2).starts_with("点"), "{}", s.kind(2));
    assert_eq!(s.kind(3), "点（吸収までの平均の歩数 = (0, 0)）");
    let s = Sheet::new(&[RUIN, "{absorbtime} (P)", "{absorb} (P)"]);
    assert_eq!(s.kind(1), "吸収までの平均の歩数 = (0, 3, 4, 3, 0)");
    says(&s.scene(2), "2 から: (3/4, 1/4)");
    // 定義の行は、今までどおり定義
    assert!(Sheet::new(&[WEATHER, "Q={stationary} (P)"]).kind(1).starts_with("Q の定義"));
}

#[test]
fn stationary_with_letters() {
    // (1−x, x; 1/2, 1/2) の π₁ = (1/2)/(x + 1/2)。曲線になる
    let rows = ["Q={stationary} (⟦1-x,x;1/2,1/2⟧)", "y=Q_(1)"];
    same(&Sheet::new(&rows).graph(1, &[0.25, 0.5, 1.0]), &[2.0 / 3.0, 0.5, 1.0 / 3.0]);
    // スライダー
    let rows = ["Q={stationary} (⟦1-a,a;b,1-b⟧)", "y=Q_(2)"];
    near(Sheet::new(&rows).param("a", 0.2).param("b", 0.3).graph(1, &[0.0])[0], 0.4);
}

#[test]
fn sliders_do_not_rebuild_the_shader() {
    let rows = ["Q={stationary} (⟦1-a,a;b,1-b⟧)", "y<Q_(1)"];
    let at = |a: f64, b: f64| Sheet::new(&rows).param("a", a).param("b", b).mesh(1).gpu2d_glsl();
    let one = at(0.3, 0.5);
    assert!(!one.is_empty());
    for k in 0..=10 {
        assert_eq!(at(k as f64 / 10.0, 0.5), one, "a = {k}/10");
    }
    // 端で状態が切れても値は正しい: a = 0 なら 1 に、b = 0 なら 2 に落ち着き、両方 0 なら 1 つに決まらない
    let value = |a: f64, b: f64| Sheet::new(&["Q={stationary} (⟦1-a,a;b,1-b⟧)", "y=Q_(1)"]).param("a", a).param("b", b);
    near(value(0.0, 0.5).graph(1, &[0.0])[0], 1.0);
    near(value(0.5, 0.0).graph(1, &[0.0])[0], 0.0);
    near(value(0.5, 0.25).graph(1, &[0.0])[0], 1.0 / 3.0);
    assert!(value(0.0, 0.0).error(1).contains("1 つに決まりません"));
    // 吸い込まれ方も、今の値のかたまりで: c = 0 なら 2 から 1 へは行かず、2 も出られない
    let steps = |c: f64| Sheet::new(&["B={absorbtime} (⟦1,0;c,1-c⟧)", "y=B_(2)"]).param("c", c).graph(1, &[0.0])[0];
    near(steps(0.25), 4.0);
    near(steps(0.0), 0.0);
}

#[test]
fn exact_values_are_fractions() {
    let text = |e: &str| {
        let r = graph_core::exact::evaluate(e, &graph_core::eval::Params::new());
        assert!(matches!(r.outcome, graph_core::exact::Outcome::Found(_)), "{e}: {:?}", r.outcome);
        r.latex.replace(' ', "")
    };
    assert!(text("{stationary} (⟦0.9,0.1;0.5,0.5⟧)").contains("frac{5}{6}"), "{}", text("{stationary} (⟦0.9,0.1;0.5,0.5⟧)"));
    assert!(text("{absorbtime} (⟦1,0,0,0;2/3,0,1/3,0;0,2/3,0,1/3;0,0,0,1⟧)").contains("frac{12}{7}"));
    let moved = text("(1/4,3/4)⟦9/10,1/10;1/2,1/2⟧");
    assert!(moved.contains("frac{3}{5}"), "{moved}");
}

#[test]
fn absorption_as_values() {
    let at = |i: usize, j: usize| value(&[RUIN, "B={absorb} (P)"], &format!("B_({i},{j})"));
    near(at(2, 1), 0.75);
    near(at(4, 1), 0.25);
    near(at(1, 1), 1.0);
    same(&list(&[RUIN], "{absorbtime} (P)", 5), &[0.0, 3.0, 4.0, 3.0, 0.0]);
    // 勝つ確率 x の賭け（2 で終わり）: 真ん中から上へ x、いつも 1 歩
    let rows = ["B={absorb} (⟦1,0,0;1-x,0,x;0,0,1⟧)", "y=B_(2,2)"];
    same(&Sheet::new(&rows).graph(1, &[0.2, 0.7]), &[0.2, 0.7]);
}

#[test]
fn own_names_come_first() {
    // 同じ名前の自分の関数があれば、そちら
    near(value(&["{absorb}(u)=u+1"], "{absorb}(2)"), 3.0);
}
