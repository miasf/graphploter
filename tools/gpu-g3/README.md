# G3: 命令列から作った GLSL の答え合わせ（計画 12 章）と、複素数の GLSL（文書 3 の F1）

`check.cjs` は、計算エンジンの `Program::to_glsl`（`core/src/eval/glsl.rs`）が作る 3 つの関数を、ブラウザの WebGL2 で計算し、Rust の結果と比べる。
`complex.cjs` は、`Program::to_glsl_complex`（`core/src/eval/glsl_complex.rs`）が作る複素数の値の関数を同じように比べる。

```text
cd web && npm run test:gpu
```

**check.cjs**（実数）

1. `cargo run --release --example glsl_fixture` が、65 式の GLSL と、乱数の点・箱（1000 個ずつ）での Rust の結果を JSON に書き出す
2. 式ごとに、点を浮動小数点数のテクスチャで渡し、`F`（値）・`Fd`（二重数）・`Fi`（飾り付きの区間）の結果を浮動小数点数の描画先から読む
3. 値は相対誤差 1e-4、勾配（記号微分の式と比べる）は 1e-3 以内か、区間は箱の中の点の Rust の値を全部含むか、飾りが Def 以上なら箱の中に定義されない点が無いかを数え、表にする

「（参考）」の式は 32 ビットで誤差が大きくなりやすい式（計画 12.6 の 2）で、表に出すだけで失敗にはしない。

**complex.cjs**（複素数）

1. `cargo run --profile fasttest --example glsl_complex_fixture` が、53 式の GLSL と、乱数の点（1000 個。$\lvert z\rvert \le 4$）・主値の切れ目の点での Rust の値を JSON に書き出す
2. 切れ目の点は、切れ目の線分の上の 40 点ずつ、すぐ上・下（切れ目に垂直に $\pm 10^{-6}$）と、ちょうど上（$+0$・$-0$）
3. 相対誤差 $\lvert \mathrm{GLSL} - \mathrm{Rust}\rvert / \max(1, \lvert\mathrm{Rust}\rvert)$（複素数の絶対値）が 1e-4 以下か、切れ目のすぐ上・下で Rust と同じ側か（誤差 1e-2 未満）を数え、表にする。外れが 1 つでもあれば失敗

**ブラウザ**（`browser.cjs`）: Playwright は `web/node_modules` から読む。`playwright`（ブラウザつき）があれば、その Chromium をヘッドレスで（GPU の無い所では SwiftShader）。
`playwright-core` しか無ければ（2026-12 の手元はこちら）、手元の Chrome を画面ありで開き、本物の GPU で計算する。

- `CHROME_CHANNEL=chrome`: `playwright` があっても手元の Chrome を使う
- `GPU_ANGLE=swiftshader`: Chrome でもソフトウェアの WebGL（SwiftShader）にする（本物の GPU と結果を比べるとき）

使った GPU の名前を表の前に出す。GPU とブラウザが要るので CI では回さない。
