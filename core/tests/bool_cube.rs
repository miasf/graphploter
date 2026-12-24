//! ブール関数の立方体・ブール微分・影響度・代数標準形・展開（文書 32 の BA3）。答えは手で計算したもの。短い名前と定義の対は `boolean_pairs.rs`。
//! 数の計算だけのテスト（積の微分・256 個の関数の全部など）は `fieldnum/src/cube.rs`
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Layer, Role, Scene, P3};
use view::{points, Sheet};

/// f の値は (x,y,z) = 000 から順に 0,1,0,1,1,1,0,1
const F: &str = "f(x,y,z)=(x∧¬y)∨z";
const MAJ: &str = "m(x,y,z)=(x∧y)∨(y∧z)∨(z∧x)";

/// `定義 ; 定義 ; 見る行`。`a=0.5` の形はスライダー
fn sheet(text: &str) -> (Sheet, usize) {
    let mut rows = Vec::new();
    let mut sliders = Vec::new();
    for p in text.split(" ; ") {
        match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
            Some(s) if s.0.chars().all(char::is_alphanumeric) => sliders.push(s),
            _ => rows.push(p),
        }
    }
    let k = rows.len() - 1;
    (sliders.into_iter().fold(Sheet::new(&rows), |s, (n, v)| s.param(n, v)), k)
}

/// 新しい行・保存した行の両方の、画面と同じ入口での値
#[track_caller]
fn value(text: &str, want: f64) {
    for line in [true, false] {
        let (s, k) = sheet(text);
        let s = s.set("line", line);
        let kind = s.kind(k);
        let v = s.mesh(k).values();
        let got = *v.get(5).unwrap_or_else(|| panic!("{text}: 値が無い（{kind}）"));
        assert!((got - want).abs() < 1e-9 || got.is_nan() && want.is_nan(), "{text} = {got}（答え {want}）");
    }
}

#[track_caller]
fn truth(text: &str, want: bool) {
    for line in [true, false] {
        let (s, k) = sheet(text);
        let kind = s.set("line", line).kind(k);
        assert!(kind.contains(if want { "（真）" } else { "（偽）" }), "{text}: {kind}");
    }
}

#[track_caller]
fn error(text: &str, part: &str) {
    let (s, k) = sheet(text);
    let e = s.error(k);
    assert!(e.contains(part), "{text}: {e}");
}

/// 3D の絵（座標が本当の (x, y, z)）
#[track_caller]
fn solid(text: &str) -> Scene {
    let (s, k) = sheet(text);
    s.solid().scene(k)
}

#[track_caller]
fn flat(text: &str) -> Scene {
    let (s, k) = sheet(text);
    s.scene(k)
}

fn spots(s: &Scene, role: Role) -> Vec<P3> {
    let mut v: Vec<P3> = s.points.iter().filter(|l| l.role == role).flat_map(points).collect();
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v
}

fn ends(l: &Layer) -> Vec<(P3, P3)> {
    let p = points(l);
    p.chunks(3).map(|c| (c[0], c[1])).collect()
}

/// 光る線の両端（微分の行は行の色、関数の行は目立つ色）
fn lit(s: &Scene) -> Vec<(P3, P3)> {
    s.lines.iter().filter(|l| matches!(l.role, Role::Result | Role::Main)).flat_map(ends).collect()
}

fn corner(code: &str) -> P3 {
    let mut p = [0.0; 3];
    code.chars().enumerate().for_each(|(k, c)| p[k] = f64::from(u8::from(c == '1')));
    p
}

fn corners(codes: &str) -> Vec<P3> {
    codes.split_whitespace().map(corner).collect()
}

/// 光る線が、これだけ（`000-100 010-110`）
#[track_caller]
fn lights(text: &str, want: &str) {
    let mut want: Vec<(P3, P3)> = want.split_whitespace().map(|e| e.split_once('-').unwrap()).map(|(a, b)| (corner(a), corner(b))).collect();
    let mut got = lit(&solid(text));
    let order = |a: &(P3, P3), b: &(P3, P3)| a.partial_cmp(b).unwrap();
    want.sort_by(order);
    got.sort_by(order);
    assert_eq!(got, want, "{text}");
}

/// 塗った面の、角の集まり（三角形 2 つで 1 枚）
fn filled(s: &Scene) -> Vec<Vec<P3>> {
    s.fills
        .iter()
        .flat_map(|l| points(l).chunks(6).map(|c| c.to_vec()).collect::<Vec<_>>())
        .map(|mut c| {
            c.sort_by(|a, b| a.partial_cmp(b).unwrap());
            c.dedup();
            c
        })
        .collect()
}

#[test]
fn definition_is_a_cube() {
    for text in [F.to_string(), format!("{F} ; {{cube}}(f)"), format!("{F} ; f(x,y,z)"), "g(x,y,z)=max(min(x,1-y),z) ; {cube}(g)".into(), "{cube}((x∧¬y)∨z)".into()] {
        let s = solid(&text);
        assert_eq!(spots(&s, Role::Closed), corners("001 011 100 101 111"), "{text}");
        assert_eq!(spots(&s, Role::Open), corners("000 010 110"), "{text}");
        // 辺は 12 本。どれも光らない
        assert_eq!(s.lines.iter().filter(|l| l.role == Role::Aux).map(|l| ends(l).len()).sum::<usize>(), 12, "{text}");
        assert!(lit(&s).is_empty());
        assert_eq!(s.feature, "cube");
    }
    // 引数の名前が x, y, z でなくても、1 番目が横
    assert_eq!(spots(&solid("f(p,q,s)=p∧¬q∧¬s"), Role::Closed), corners("100"));
    // 定義の行のまま、ほかの行から使える
    let (s, k) = sheet(F);
    assert_eq!(s.read(k).unwrap().def.as_deref(), Some("f"));
    // ● は、集合 {(x,y,z)∈{0,1}³ ∣ f = 1} の点
    value(&format!("{F} ; {{count}}(⦃(x,y,z)∣((x,y,z)∈⦃0,1⦄^(3))∧(f(x,y,z)=1)⦄)"), 5.0);
}

#[test]
fn notes_of_the_function() {
    let s = solid(F);
    let all = s.notes.join("\n");
    assert!(all.contains("x 1/4・y 1/4・z 3/4、合計 5/4"), "{all}");
    assert!(all.contains("x ⊕ z ⊕ xy ⊕ xz ⊕ xyz"), "{all}");
    let all = solid(MAJ).notes.join("\n");
    assert!(all.contains("x 1/2・y 1/2・z 1/2、合計 3/2") && all.contains("xy ⊕ xz ⊕ yz"), "{all}");
    // 0 と 1 だけの関数
    let all = solid("f(x,y,z)=x∧¬x∧y∧z").notes.join("\n");
    assert!(all.contains("x 0・y 0・z 0、合計 0") && all.contains("代数標準形: 0"), "{all}");
    let all = solid("f(x,y)=x∨¬x∨y").notes.join("\n");
    assert!(all.contains("代数標準形: 1"), "{all}");
}

/// 札: 頂点は値と感度、辺は両端の値と微分
#[test]
fn tags_tell_the_values() {
    let s = solid(F);
    let base = s.points.iter().find(|l| !l.tags.is_empty()).unwrap();
    assert_eq!(base.tags.len(), 8);
    assert!(base.tags[0b110].starts_with("f(1, 1, 0) = 0（感度 2") && base.tags[0].contains("= 0（感度 2"), "{:?}", base.tags);
    let edges = &s.lines[0];
    let tag = edges.tags.iter().find(|t| t.contains("(0, 0, 0)") && t.contains("(1, 0, 0)")).unwrap();
    assert!(tag.contains("f(0, 0, 0) = 0、f(1, 0, 0) = 1。x の微分は 1"), "{tag}");
}

/// 値の 4 点（2 変数）: 3D は高さが値、床に正方形
#[test]
fn two_variables() {
    let s = solid("f(x,y)=x∧¬y");
    assert_eq!(spots(&s, Role::Closed), [[1.0, 0.0, 1.0]]);
    assert_eq!(spots(&s, Role::Open), corners("00 01 11"));
    // 床の 4 本と、高さの線 1 本
    assert_eq!(s.lines.iter().map(|l| ends(l).len()).sum::<usize>(), 5);
    let s = flat("f(x,y)=x∧¬y");
    assert_eq!(spots(&s, Role::Closed), corners("10"));
    let mut labels: Vec<(P3, &str)> = s.labels.iter().map(|l| (l.at, l.text.as_str())).collect();
    labels.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert_eq!(labels.iter().map(|l| l.1).collect::<Vec<_>>(), ["0", "0", "1", "0"]);
}

/// どの書き方の微分も、同じ辺が光る
#[test]
fn derivatives_light_the_edges() {
    // ∂f/∂x = ¬y∧¬z: y = z = 0 の 1 本
    for row in ["@diff(x) f", "D_(x) f", "@diff(x) f(x,y,z)", "f(0,y,z)⊕f(1,y,z)", "f(x,y,z)⊕f(x⊕1,y,z)", "f(x,y,z)⊕f(¬x,y,z)", "g(x,y,z)= @diff(x) f", "g(x,y,z)=f(0,y,z)⊕f(1,y,z)", "g(x,y,z)=f(x⊕1,y,z)⊕f(x,y,z)", "D_(e_1) f", "f(x,y,z)⊕f((x,y,z)⊕e_1)"] {
        lights(&format!("{F} ; {row}"), "000-100");
    }
    // ∂f/∂z = ¬x∨y: (x,y) = 00, 01, 11 の 3 本
    for row in ["@diff(z) f", "f(x,y,0)⊕f(x,y,1)", "f(x,y,1-z)⊕f(x,y,z)", "D_(e_3) f", "g(p,q,s)=f(p,q,0)⊕f(p,q,1)"] {
        lights(&format!("{F} ; {row}"), "000-001 010-011 110-111");
    }
    // ∂f/∂y = x∧¬z
    lights(&format!("{F} ; @diff(y) f"), "100-110");
    // 多数決は 12 本のうち 6 本: x の向きは y ≠ z の 2 本
    lights(&format!("{MAJ} ; @diff(x) m"), "001-101 010-110");
    lights(&format!("{MAJ} ; {{Inf}}(m)").replace("{Inf}(m)", "D_(y) m"), "001-011 100-110");
    // 偶奇は 4 本とも、x によらない関数は 1 本も光らない
    lights("p(x,y,z)=x⊕y⊕z ; @diff(y) p", "000-010 001-011 100-110 101-111");
    lights("h(x,y,z)=y∧z ; @diff(x) h", "");
    // 2 変数も
    lights("f(x,y)=x∧y ; z= @diff(x) f", "01-11");
    lights("f(x,y)=x∧y ; z=f(x,y)⊕f(x⊕1,y)", "01-11");
    // スライダーの入った関数の D_x・D_xD_y も（前は「変数 'D' は使えません」）
    lights("a=1 ; f(x,y,z)=(x∧¬y)∨(a∧z) ; D_(z) f", "000-001 010-011 110-111");
    lights("a=0 ; f(x,y,z)=(x∧¬y)∨(a∧z) ; D_(z) f", "");
    lights("a=0 ; f(x,y,z)=(x∧¬y)∨(a∧z) ; g(x,y,z)=D_(x) f", "000-100 001-101");
    // 種類の文に、向きと本数
    let (s, k) = sheet(&format!("{F} ; @diff(z) f"));
    assert!(s.kind(k).contains("z を反転すると値が変わる辺") && s.kind(k).contains("4 本のうち 3 本"), "{}", s.kind(k));
}

/// 同時に反転する差分は、線分で
#[test]
fn directions_light_the_diagonals() {
    // f(x,y,z)⊕f(¬x,¬y,z): z = 0 の 100-010 だけ（000 と 110 は 0 と 0、z = 1 は全部 1）
    for row in [" @ddir((1,1,0)) f", "g(x,y,z)=f(x,y,z)⊕f(x⊕1,y⊕1,z)", "g(x,y,z)= @ddir((1,1,0)) f", "v=(1,1,0) ; D_(v)f"] {
        lights(&format!("{F} ; {row}"), "010-100");
    }
    // x∧y を (1,1) 向き: 00-11 だけ
    lights("f(x,y)=x∧y ; z= @ddir((1,1)) f", "00-11");
    // 向き 0 は、どこも光らない（○ も置かない）
    let s = solid(&format!("a=0 ; {F} ; @ddir((a,0,0)) f"));
    assert!(lit(&s).is_empty() && spots(&s, Role::Open).is_empty() && s.kind.contains("いつも 0"), "{}", s.kind);
    // スライダーの向き (a,1,0)
    lights(&format!("a=0 ; {F} ; @ddir((a,1,0)) f"), "100-110");
    lights(&format!("a=1 ; {F} ; @ddir((a,1,0)) f"), "010-100");
}

#[test]
fn second_derivatives_fill_the_faces() {
    // D_xD_y f = ¬z: 床の面だけ
    for row in ["D_(x)D_(y) f", "@diff(x) @diff(y) f", "@diff(y) @diff(x) f", "g(x,y,z)=f(0,0,z)⊕f(0,1,z)⊕f(1,0,z)⊕f(1,1,z)", "g(x,y,z)=f(x,y,z)⊕f(¬x,y,z)⊕f(x,¬y,z)⊕f(¬x,¬y,z)"] {
        let s = solid(&format!("{F} ; {row}"));
        assert_eq!(filled(&s), [corners("000 010 100 110")], "{row}");
        assert!(s.kind.contains("2 階") && s.kind.contains("2 枚のうち 1 枚"), "{}", s.kind);
    }
    // D_xD_z f: x=1 で z による差は y、x=0 で 1。f の 4 つの角の ⊕ は ¬y⊕… = 1 になるのは y = 0
    let s = solid(&format!("{F} ; D_(x)D_(z) f"));
    assert_eq!(filled(&s), [corners("000 001 100 101")]);
    // 3 階は 8 個の値の ⊕。5 個が 1 なので 1: 立体の 6 枚
    let s = solid(&format!("{F} ; D_(x)D_(y)D_(z) f"));
    assert!(filled(&s).len() == 6 && s.kind.contains("3 階") && s.kind.contains("1 個のうち 1 個"), "{}", s.kind);
    // 多数決の 3 階は 0（1 が 4 個）
    assert!(filled(&solid(&format!("{MAJ} ; D_(x)D_(y)D_(z) m"))).is_empty());
    // 同じ変数で 2 回は 0。面にしない
    assert!(solid(&format!("{F} ; g(x,y,z)= @diff(x) @diff(x) f")).fills.is_empty());
}

#[test]
fn influences() {
    for (row, want) in [("{Inf}_(x)(f)", 0.25), ("{Inf}_(y)(f)", 0.25), ("{Inf}_(z)(f)", 0.75), ("{Inf}(f)", 1.25), ("{Inf}_1(f)", 0.25), ("{Inf}_3(f)", 0.75), ("2{Inf}_(z)(f)+1", 2.5)] {
        value(&format!("{F} ; {row}"), want);
    }
    for v in ["x", "y", "z"] {
        value(&format!("{MAJ} ; {{Inf}}_({v})(m)"), 0.5);
        value(&format!("p(x,y,z)=x⊕y⊕z ; {{Inf}}_({v})(p)"), 1.0);
    }
    // 番号の文字・スライダーの番号・Σ
    value(&format!("{F} ; @sum(i,1,3) {{Inf}}_(i)(f)"), 1.25);
    value(&format!("k=3 ; {F} ; {{Inf}}_(k)(f)"), 0.75);
    value(&format!("k=4 ; {F} ; {{Inf}}_(k)(f)"), f64::NAN);
    // 引数の名前・4 変数・使わない変数・式をそのまま
    value("g(p,q)=p∧q ; {Inf}_(q)(g)", 0.5);
    value("g(x,y,z,w)=(x∧y)⊕(z∧w) ; {Inf}_(w)(g)", 0.5);
    value("g(x,y)=x∨¬x∨y ; {Inf}_(x)(g)", 0.0);
    value("{Inf}_(x)((x∧¬y)∨z)", 0.25);
    // 変数 a と同じ名前のスライダーがあっても、f の変数
    value("a=0.5 ; g(a,b)=a∧b ; {Inf}_(a)(g)", 0.5);
    // 積で書いても、値が 0・1 なら同じ
    value("g(x,y)=x*y ; {Inf}_(x)(g)", 0.5);
    truth(&format!("{F} ; {{Inf}}_(x)(f)=1/4"), true);
    truth(&format!("{F} ; {{Inf}}_(x)(f)=1/2"), false);
    truth(&format!("{F} ; {{Inf}}_(x)(f)={{Inf}}_(y)(f)"), true);
    // 0・1 でない値を取る関数・無い変数・無い関数
    error("g(x,y)=x+y ; {Inf}_(x)(g)", "0・1 の関数ではありません");
    error("g(x,y)=x∧y ; {Inf}_(z)(g)", "変数は x, y です");
    error("g(x,y)=x∧y ; {Inf}_3(g)", "1 から 2 まで");
    error("{Inf}_(x)(g)", "定義されていません");
}

/// 影響度の行は、値と、光る辺（割合が影響度）
#[test]
fn influence_row_lights_the_edges() {
    let over = |text: &str| {
        let (s, k) = sheet(text);
        s.solid().over(k)
    };
    let s = over(&format!("{F} ; {{Inf}}_(z)(f)"));
    assert!(lit(&s).len() == 3 && s.value_only && s.notes[0].contains("変わる 3 本（この向きの辺は 4 本）"), "{:?}", s.notes);
    // 多数決は 12 本のうち 6 本、f は 5 本
    assert_eq!(lit(&over(&format!("{MAJ} ; {{Inf}}(m)"))).len(), 6);
    assert_eq!(lit(&over(&format!("{F} ; {{Inf}}(f)"))).len(), 5);
}

/// 個数・和の値を比べる文（定義の側）
#[test]
fn definitions_as_statements() {
    let count = |c: &str| format!("{F} ; 2^(-3) {{count}} (⦃v∣(v∈⦃0,1⦄^(3))∧(f(v)≠f(v⊕e_1))⦄) ={c}");
    truth(&count("((1)/(4))"), true);
    truth(&count("((1)/(2))"), false);
    truth(&count("{Inf}_(x)(f)"), true);
    truth(&count("{Inf}_(z)(f)"), false);
    truth("{count}(⦃x∣(x∈⦃0,1⦄)∧(x∨0=1)⦄)=1", true);
    truth("{count}(⦃x∣(x∈⦃0,1⦄)∧(x∧¬x=1)⦄)=0", true);
    truth("{count}(⦃x∣(x∈⦃0,1⦄)∧(x∧¬x=1)⦄)≠0", false);
    truth("f(x,y)=x∨y ; @sumset(v; v∈⦃0,1⦄^(2)) f(v)=3", true);
    truth("f(x,y)=x∨y ; @sumset(v; v∈⦃0,1⦄^(2)) f(v)<3", false);
    // 名前を決める行は、主張にしない
    let (s, k) = sheet("N={count}(⦃x∣(x∈⦃0,1⦄)∧(x∨0=1)⦄)");
    assert!(!s.kind(k).contains('真'), "{}", s.kind(k));
}

#[test]
fn normal_forms_are_the_same_function() {
    let all = |f: &str, g: &str| format!("@forall(x∈⦃0,1⦄) @forall(y∈⦃0,1⦄) @forall(z∈⦃0,1⦄) {f}={g}");
    truth(&format!("{F} ; g(x,y,z)={{anf}}(f) ; {}", all("g(x,y,z)", "f(x,y,z)")), true);
    truth(&format!("{F} ; g(x,y,z)=x⊕z⊕xy⊕xz⊕xyz ; {}", all("g(x,y,z)", "f(x,y,z)")), true);
    truth(&format!("{F} ; g(x,y,z)=x⊕z⊕xy⊕xz ; {}", all("g(x,y,z)", "f(x,y,z)")), false);
    value(&format!("{F} ; {{anf}}(f)(1,1,0)"), 0.0);
    value(&format!("{F} ; {{anf}}(f)(1,0,0)"), 1.0);
    value(&format!("{F} ; {{anf}}(f)(0.5,0,0)"), f64::NAN);
    let s = solid(&format!("{MAJ} ; {{anf}}(m)"));
    assert!(s.kind.contains("代数標準形 xy ⊕ xz ⊕ yz") && spots(&s, Role::Closed) == corners("011 101 110 111"), "{}", s.kind);
    // 代数標準形の関数もブール関数: 微分は差分
    lights(&format!("{F} ; g(x,y,z)={{anf}}(f) ; @diff(x) g"), "000-100");
    // 関数を受ける命令の中・ほかの式と混ぜた形
    value(&format!("{F} ; {{Inf}}_(z)({{anf}}(f))"), 0.75);
    value("f(p,q)=p∨q ; {Inf}_(q)(f)", 0.5);
    value(&format!("{F} ; h(x,y,z)={{anf}}(f)⊕f(x,y,z) ; h(1,0,0)+h(0,1,1)"), 0.0);
    assert_eq!(spots(&solid(&format!("{F} ; {{cube}}({{anf}}(f))")), Role::Closed), corners("001 011 100 101 111"));
    // D_y f は y によらないが、3 変数の立方体のまま（x = 1, z = 0 の 2 点）
    assert_eq!(spots(&solid(&format!("{F} ; {{cube}}(D_(y)f)")), Role::Closed), corners("100 110"));
    // 10 変数（1023 項）でも答えが出る。ブラウザのスタックは 1 MB なので、項を 1 列につないだ深い式にしない（前は画面で落ちた）
    let many = "g(a,b,c,d,h,k,l,m,n,p)=a∨b∨c∨d∨h∨k∨l∨m∨n∨p";
    let small = std::thread::Builder::new().stack_size(1 << 20).spawn(move || {
        value(&format!("{many} ; {{anf}}(g)(0,0,0,0,0,0,0,0,0,1)"), 1.0);
        value(&format!("{many} ; {{anf}}(g)(0,0,0,0,0,0,0,0,0,0)"), 0.0);
        value(&format!("L=[{}] ; {{maj}}(L)", ["1", "0", "1"].repeat(300).join(",")), 1.0);
    });
    small.unwrap().join().unwrap();
    error("g(x,y)=x+y ; {anf}(g)(0,1)", "0・1 の関数ではありません");
}

#[test]
fn majority() {
    for (args, want) in [("0,1,1", 1.0), ("1,0,0", 0.0), ("1,1,1,0,0", 1.0), ("1,1,0,0,0", 0.0), ("1", 1.0), ("0", 0.0), ("1,1,0,0", 0.0), ("1,1,1,0", 1.0), ("(1,0,1)", 1.0), ("0.5,1,1", f64::NAN), ("2,1,1", f64::NAN)] {
        value(&format!("1*{{maj}}({args})"), want);
    }
    value("@sumset(v; v∈⦃0,1⦄^(3)) {maj}(v)", 4.0);
    value("g(x,y,z)={maj}(x,y,z) ; {Inf}_(x)(g)", 0.5);
    value("g(x,y,z)={maj}(x,¬y,z) ; g(0,0,1)", 1.0);
    lights("g(x,y,z)={maj}(x,y,z) ; @diff(x) g", "001-101 010-110");
    let (s, k) = sheet("{maj}(1,0)");
    assert!(s.kind(k).contains("同じ数のときは 0"), "{}", s.kind(k));
}

/// 点を選んだ展開と ▶
#[test]
fn expansion_at_a_vertex() {
    // x∨y を (1,0) で: 1⊕h₁⊕h₁h₂
    let (s, k) = sheet("f(x,y)=x∨y");
    let s = s.set("cubeplay", true).set("cubeat", 2).scene(k);
    assert!(s.notes[0].contains("f((1, 0) ⊕ h) = 1 ⊕ h₁ ⊕ h₁h₂"), "{}", s.notes[0]);
    // 10 → 00 → 01: 値は 1, 0, 1
    let f = s.frames.as_ref().unwrap();
    assert_eq!((f.times.len(), f.at), (3, 2));
    assert!(f.texts[0].contains("f(1, 0) = 1") && f.texts[1].contains("増える項 h₁。1 ⊕ 1 = 0") && f.texts[2].contains("増える項 h₁h₂。0 ⊕ 1 = 1"), "{:?}", f.texts);
    let path = s.lines.iter().find(|l| l.role == Role::Result).unwrap();
    assert_eq!(points(path), corners("10 00 01"));
    // たたいた頂点を、点にする
    assert!(s.points.iter().any(|l| l.pick == "cubeat"));
    // f を 000 で: 展開は代数標準形と同じ。反転するのは y と z だけ
    let (s, k) = sheet(F);
    let s = s.solid().set("cubeplay", true).set("cubeto", 0b011).scene(k);
    assert!(s.notes[0].contains("= h₁ ⊕ h₃ ⊕ h₁h₂ ⊕ h₁h₃ ⊕ h₁h₂h₃"), "{}", s.notes[0]);
    let texts = &s.frames.as_ref().unwrap().texts;
    assert!(texts.len() == 3 && texts[1].contains("増える項は無い。0 ⊕ 0 = 0") && texts[2].contains("h₃。0 ⊕ 1 = 1"), "{texts:?}");
    // 切ってあれば ▶ も選ぶ鍵も無い
    let s = solid(F);
    assert!(s.frames.is_none() && s.points.iter().all(|l| l.pick.is_empty()));
}

/// ⚙: 光らせる向き・感度・色の表
#[test]
fn settings_of_the_cube() {
    let with = |text: &str, key: &str, v: &str| {
        let (s, k) = sheet(text);
        s.solid().set(key, v).scene(k)
    };
    assert_eq!(lit(&with(F, "cubelit", "3")).len(), 3);
    assert_eq!(lit(&with(F, "cubelit", "all")).len(), 5);
    assert_eq!(lit(&with(F, "cubelit", "9")).len(), 0);
    // f の感度は 000 から順に 2,1,1,1,2,0,2,1（合計 10）。感度 0 の頂点には丸が無い
    let s = with(F, "cubesens", "true");
    let tags: Vec<&String> = s.fills.iter().flat_map(|l| &l.tags).collect();
    let sum: u32 = tags.iter().map(|t| t.rsplit(' ').next().unwrap().parse::<u32>().unwrap()).sum();
    assert_eq!((tags.len(), sum), (7, 10));
    assert!(with("f(x,y,z)=x∧¬x∧y∧z", "cubesens", "true").fills.is_empty());
    // 色の表: 縦が x,y、横が z
    let s = with(F, "cubeform", "table");
    let c = s.cells.unwrap();
    assert_eq!((c.raster.w, c.raster.h, c.raster.data), (2, 4, vec![0.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0]));
}

/// 小さく見える図には、合わせて拡大するボタン。大きく見えれば、ボタンの代わりに角の 0・1 の並び
#[test]
fn small_pictures_offer_to_zoom() {
    let s = solid(F);
    assert!(s.labels.is_empty() && s.actions.iter().any(|a| matches!(a.what, Act::Zoom([x, y, z, h]) if [x, y, z] == [0.5; 3] && (h - 0.7).abs() < 1e-12)));
    let (mut s, k) = sheet(F);
    s.view = [-0.4, 1.4, -0.4, 1.4, -0.4, 1.4];
    let s = s.solid().scene(k);
    let mut names: Vec<&str> = s.labels.iter().map(|l| l.text.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["000", "001", "010", "011", "100", "101", "110", "111"]);
    assert!(s.actions.is_empty());
}

#[test]
fn many_variables() {
    // 4 変数: 大小 2 つの立方体。32 本の辺
    let g = "g(x,y,z,w)=(x∧y)⊕(z∧w)";
    let s = solid(g);
    assert_eq!(s.lines.iter().map(|l| ends(l).len()).sum::<usize>(), 32);
    // 1 の数は 6（3 + 3）
    assert_eq!((spots(&s, Role::Closed).len(), spots(&s, Role::Open).len()), (6, 10));
    assert_eq!(lit(&solid(&format!("{g} ; h(x,y,z,w)= @diff(w) g"))).len(), 4);
    assert_eq!(lit(&solid(&format!("{g} ; h(x,y,z,w)=g(x,y,z,0)⊕g(x,y,z,1)"))).len(), 4);
    assert_eq!(lit(&solid(&format!("{g} ; D_(w) g"))).len(), 4);
    // 5 変数: 1 の個数の段
    let s = flat("g(a,b,c,d,k)=a⊕b⊕c⊕d⊕k");
    assert!(spots(&s, Role::Closed).iter().all(|p| p[1] % 2.0 == 1.0) && spots(&s, Role::Open).iter().all(|p| p[1] % 2.0 == 0.0));
    assert_eq!(s.lines.iter().map(|l| ends(l).len()).sum::<usize>(), 80);
    // 9 変数からは色の表、⚙ で段の図
    let nine = "g(a,b,c,d,h,k,l,m,n)=a⊕b⊕c⊕d⊕h⊕k⊕l⊕m⊕n";
    let c = flat(nine).cells.unwrap();
    assert_eq!((c.raster.w, c.raster.h), (16, 32));
    let (s, k) = sheet(nine);
    assert!(s.set("cubeform", "cube").scene(k).cells.is_none());
}

/// 逆: ∂f/∂x = g の f
#[test]
fn functions_with_a_given_derivative() {
    for row in ["@diff(x) f=¬y∧¬z", "D_(x)f=¬y∧¬z"] {
        let s = solid(row);
        assert!(s.kind.contains("解 f は 16 個") && s.kind.contains("x ⊕ xy ⊕ xz ⊕ xyz"), "{}", s.kind);
        // 光る辺は y = z = 0 の 1 本、解の 1 つは x∧¬y∧¬z
        assert_eq!(lit(&s), [(corner("000"), corner("100"))]);
        assert_eq!(spots(&s, Role::Closed), corners("100"));
        assert!(matches!(&s.actions[0].what, Act::AddRows(r) if r[0] == "f\\left(x,y,z\\right)=x\\oplus x\\land y\\oplus x\\land z\\oplus x\\land y\\land z"), "{:?}", s.actions);
    }
    // 番号で全部の解: h = 真理値の並び（(y,z) = 00, 01, 10, 11 のビット）。h(0,1) = h(1,1) = 1 は z で、f = (x∧¬y)∨z もその 1 つ
    let (s, k) = sheet("@diff(x) f=¬y∧¬z");
    let one = s.solid().set("cubeh", 0b1010).scene(k);
    assert_eq!(spots(&one, Role::Closed), corners("001 011 100 101 111"));
    // 右辺が x で変わる: y = 1 で 0 と 1
    let s = solid("@diff(x) f=x∧y");
    assert!(s.kind.contains("解 f はありません") && s.notes[0].contains("(0, 1) で 0、(1, 1) で 1"), "{} {:?}", s.kind, s.notes);
    // y の向き・右辺が 1
    assert!(solid("@diff(y) f=x∧¬x").kind.contains("解 f は 4 個"));
    // f の行があれば、今までどおり等式の点
    assert!(flat("f(x,y)=x∧y ; @diff(x) f=y").notes.is_empty());
    // 数の偏微分方程式は受けない
    let (s, k) = sheet("@diff(x) f=y");
    assert!(!s.read(k).map_or_else(|e| e, |l| l.kind).contains("解 f は"));
}

/// 今までの読みを変えない
#[test]
fn ordinary_rows_stay() {
    for text in ["f(x,y)=x*y", "f(x,y)=max(x,y)", "f(x,y)=x*y ; z= @diff(x) f", "f(x)=¬x", "f(x,y)=x∧y ; z=f(x,y)", "f(x,y)=x∧y ; x⊕y=1", "f(x,y)=x∧y ; g(x,y)=x*y"] {
        let (s, k) = sheet(text);
        let l = s.read(k).unwrap();
        assert!(!matches!(&l.plot, graph_core::equation::Plot::Scene(s) if s.feature == "cube"), "{text}: {}", l.kind);
    }
    // 0・1 でないスライダーは、今までの案内の道
    let (s, k) = sheet("a=0.5 ; f(x,y)=(a∧x)∨y");
    assert!(s.read(k).is_ok());
    // スライダーが 0・1 なら立方体。使ったスライダーに数える
    let (s, k) = sheet("a=1 ; f(x,y)=(a∧x)∨y");
    let l = s.read(k).unwrap();
    assert!(l.used_params.contains(&"a".to_string()) && matches!(l.plot, graph_core::equation::Plot::Scene(s) if s.feature == "cube"));
    error("g(x,y)=x+y ; {cube}(g)", "g(1, 1) は 2");
    error("{cube}(g)", "定義されていません");
}
