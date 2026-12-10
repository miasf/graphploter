# SL4: 2D の値の塗りを画素ごとに描く材質の画像の検査（文書 10）

`check.mjs` は、計算エンジンが作った値の塗りの GLSL（`core/src/gpu2d.rs` の `value_scene`。`cargo run --profile fasttest --example value2d_fixture`）と、
画面の材質（`web/src/lib/value2dMaterial.ts` の `value2dFragment`）を、ブラウザの WebGL2 で描き、次のことを画素で確かめる。

- 色の突き合わせ: 密度 `1-(x^2+y^2+z^2)/4`（c = 0・1）・`sin(x) cos(y) z`・ジャイロイドの F の値・3 重積分の図で、
  画素の色（sRGB 8 ビット）が、同じ点の Rust の値（2D の値の塗りのメッシュの頂点の値）を `valueColor`（JS）に通した色と、99 % の画素で 2/255 以内
- 3 重積分の図の縁: 領域の外は塗らず、中は不透明。縁の画素は境目から 1.5 画素以内で、途中の濃さ（格子の階段が出ない）
- 等値線の太さ: 密度の等値線（間隔 0.25・太さ 2 画素）の太さが、内側の円でも外側の円でも 2 ± 0.5 画素

```text
cd web && npm run test:gpu      （G3・G4・G5 の検査の後に回る）
```

ブラウザの選び方は G3 と同じ `tools/gpu-g3/browser.cjs`（`playwright-core` しか無ければ手元の Chrome を画面ありで開く。`CHROME_CHANNEL`・`GPU_ANGLE=swiftshader`）。

2026-12-04 の結果（手元の Chrome）: 色は全部の式で 100 % の画素が 1/255 以内、縁の途中の濃さの画素 288 個がすべて境目から 1.5 画素以内、
等値線の太さは半径 1〜2.65 の 7 つの円で 1.99〜2.02 画素。
