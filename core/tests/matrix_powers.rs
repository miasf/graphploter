//! 行列の名前の後の括弧に付いたべき `A(B)^{-1}`（#382）: べきは直前の括弧だけに掛かる。値は手で計算したものと比べる。
use graph_core::eval::Params;
use graph_core::{expand, parser};

/// A = (1 1; 0 1)・B = diag(2, 1)・C = (1 0; 1 1)・X は 3 × 2。U・V・b はベクトル、p = U·V = 11（数）、
/// f・g・q は関数、h・s は関数の値（合成・和）、D・E は行列の式の定義（使う行列の行より上に書く）
const DEFS: &str = "D = A(B)^(-1)
E = X(X^(T)X)^(-1)X^(T) b
A = ⟦1, 1; 0, 1⟧
B = ⟦2, 0; 0, 1⟧
C = ⟦1, 0; 1, 1⟧
X = ⟦1, 0; 1, 1; 1, 2⟧
U = (1, 2)
V = (3, 4)
b = (1, 2, 4)
p = (1, 2)·(3, 4)
f(x) = x + 1
g(x) = 2x
q(x, y) = x + 2y
h = f ∘ g
s = f + g";

fn value(src: &str) -> Result<Vec<f64>, String> {
    let params = Params::from([("k".to_string(), 3.0.into()), ("n".to_string(), 2.0.into())]);
    let _defs = expand::install(expand::Defs::parse(DEFS, &params));
    let e = parser::parse_with(src, &expand::names()).map_err(|e| e.to_string())?;
    let items = match expand::matrix_value(&e, &params)? {
        Some((_, _, items)) => items,
        None => vec![expand::expand(&e, &params)?],
    };
    expand::numbers(&items, &params).ok_or_else(|| "数でない".into())
}

fn check(table: &[(&str, &[f64])]) {
    let mut wrong = Vec::new();
    for (src, want) in table {
        match value(src) {
            Ok(got) if got.len() == want.len() && got.iter().zip(*want).all(|(a, b)| (a - b).abs() < 1e-9) => {}
            got => wrong.push(format!("{src}: {got:?}（正しい値 {want:?}）")),
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// 括弧の後のべきは、その括弧だけに掛かる
#[test]
fn powers_bind_to_the_last_parentheses() {
    check(&[
        // issue の 3 つ
        ("A(B)^(-1)(1,1)", &[1.5, 1.0]),
        ("A(B)^(2)(1,1)", &[5.0, 1.0]),
        ("A(B^(-1))(1,1)", &[1.5, 1.0]),
        ("A(B)", &[2.0, 1.0, 0.0, 1.0]),
        ("A(B)^(2)", &[4.0, 1.0, 0.0, 1.0]),
        ("A(B)^2", &[4.0, 1.0, 0.0, 1.0]),
        ("A(B)^(-1)", &[0.5, 1.0, 0.0, 1.0]),
        ("A(C)^(T)", &[1.0, 2.0, 0.0, 1.0]),
        ("A(C)^(†)", &[1.0, 2.0, 0.0, 1.0]),
        ("A(BC)^(-1)", &[0.0, 1.0, -0.5, 1.0]),
        ("A(B)^(-1)(C)^(2)", &[2.5, 1.0, 2.0, 1.0]),
        ("2(B)^(2)", &[8.0, 0.0, 0.0, 2.0]),
        ("2A(B)^(2)", &[8.0, 2.0, 0.0, 2.0]),
        ("-A(B)^(2)", &[-4.0, -1.0, 0.0, -1.0]),
        // ベクトルの積 U Vᵀ
        ("U(V)^(T)", &[3.0, 4.0, 6.0, 8.0]),
        // 演算子の中でも、名前と括弧は 1 つのまとまり
        ("@det A(B)^(2)", &[4.0]),
    ]);
}

/// 数の k（スライダー・数になる定義）でも、k(B)^n = k·B^n
#[test]
fn numbers_before_parentheses() {
    check(&[
        ("k(B)^(n)", &[12.0, 0.0, 0.0, 3.0]),
        ("k(2)^(n)", &[12.0]),
        ("p(B)^(2)", &[44.0, 0.0, 0.0, 11.0]),
        ("p(2)^(2)", &[44.0]),
        ("p(3)!", &[66.0]),
        ("p^(2)(2)", &[242.0]),
    ]);
}

/// 外の括弧は、中の積の全体に掛かる
#[test]
fn outer_parentheses_cover_the_product() {
    check(&[
        ("(AB)^(-1)", &[0.5, -0.5, 0.0, 1.0]),
        ("(A(B))^(-1)", &[0.5, -0.5, 0.0, 1.0]),
        ("(A(B))^(2)", &[4.0, 3.0, 0.0, 1.0]),
    ]);
}

/// 最小二乗の X(XᵀX)⁻¹Xᵀb（X の列が張る平面への射影）。定義の行の右辺でも同じ（使う行列の行が下にあってもよい）
#[test]
fn least_squares_and_definitions() {
    let fitted = [5.0 / 6.0, 7.0 / 3.0, 23.0 / 6.0];
    check(&[
        ("(X^(T)X)^(-1)X^(T) b", &[5.0 / 6.0, 1.5]),
        ("X(X^(T)X)^(-1)X^(T) b", &fitted),
        ("X(X^(T)X)^(-1)X^(T)(1,2,4)", &fitted),
        ("E", &fitted),
        ("D", &[0.5, 1.0, 0.0, 1.0]),
        ("D(D)^(-1)", &[1.0, 0.0, 0.0, 1.0]),
    ]);
}

/// べきの付いた行列の後の括弧は積: A^T(1,0)・A^2(1,1)（f^2(x) の形に読まない）
#[test]
fn a_power_of_a_matrix_times_a_vector() {
    check(&[
        ("A^(T)(1,0)", &[1.0, 1.0]),
        ("X^(T)(1,2,3)", &[6.0, 8.0]),
        ("A^(2)(1,1)", &[3.0, 1.0]),
        ("A^(-1)(1,1)", &[0.0, 1.0]),
        ("A^(2)(B)", &[2.0, 2.0, 0.0, 1.0]),
        ("A^(2)(B)^(2)", &[4.0, 2.0, 0.0, 1.0]),
        ("A^(T)(B)^(-1)", &[0.5, 0.0, 0.5, 1.0]),
    ]);
}

/// 関数の読みは変えない: f(x)^2 = f^2(x) = (f(x))^2。合成・和で定義した関数も
#[test]
fn functions_are_unchanged() {
    check(&[
        ("f(2)^(2)", &[9.0]),
        ("f^(2)(2)", &[9.0]),
        ("(f(2))^(2)", &[9.0]),
        ("f(2)^(-1)", &[1.0 / 3.0]),
        ("f(2)!", &[6.0]),
        ("q(1,2)^(2)", &[25.0]),
        ("h(2)^(2)", &[25.0]),
        ("h^(2)(2)", &[25.0]),
        ("s(2)^(2)", &[49.0]),
        ("s^(2)(2)", &[49.0]),
        ("sin(1)^(2)", &[1f64.sin().powi(2)]),
        ("sin^(2)(1)", &[1f64.sin().powi(2)]),
    ]);
}

/// 図形を写す形 A(cos t, sin t) は、今までどおり積の点
#[test]
fn mapped_points_are_unchanged() {
    let (c, s) = (1f64.cos(), 1f64.sin());
    check(&[
        ("A(cos(1), sin(1))", &[c + s, s]),
        ("A(B)(cos(1), sin(1))", &[2.0 * c + s, s]),
        ("A(B)^(-1)(cos(1), sin(1))", &[0.5 * c + s, s]),
    ]);
}
