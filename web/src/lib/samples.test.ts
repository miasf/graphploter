// サンプルの群「注目する点」（文書 15 の PI7）のテスト。群は、ファイルに書いてある旧い欄（OLD_SAMPLE_GROUPS）で引く。画面の並びは samplePlacement.test.ts
import { OLD_SAMPLE_GROUPS } from './samples.ts'
import { viewSampleCount } from './samples/views/index.ts'
import { latexToText } from './latex.ts'
import { checkSample } from './sampleChecks.ts'

for (const group of OLD_SAMPLE_GROUPS) group.samples.forEach(checkSample)

function check(actual: unknown, expected: unknown, name = '') {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    throw new Error(`${name} ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
  }
}

const group = OLD_SAMPLE_GROUPS.find((g) => g.title === '注目する点')
if (!group) throw new Error('群「注目する点」が無い')
check(group.samples.length - viewSampleCount(group.title), 8, '数')
// タイトルの重複なし・全部 2D
check(new Set(OLD_SAMPLE_GROUPS.map((g) => g.title)).size, OLD_SAMPLE_GROUPS.length, '群の名前')
check(group.samples.every((s) => s.flat === true), true, '2D')
// 1 本目（選ぶ行）の式が計算エンジンへ渡る形になる
const first = group.samples.map((s) => latexToText(s.items[0].latex))
check(first[0], 'y=x^(3)-3x')
check(first[1], 'x^(2)+y^(2)=4')
check(first[4], 'y=x^(2), 0<x<=1', '波括弧の範囲')
check(first[5], 'y<=x,y>=x^(2)')
check(first[6], 'y<x,y>x^(2)')
// 相手の行を持つのは円と直線・重なりの 2 つだけ
check(group.samples.map((s) => s.items.length), [1, 2, 1, 1, 1, 1, 1, 2])
check(latexToText(group.samples[7].items[1].latex), 'y=x')
// 媒介変数の範囲が 0〜2π
check(group.samples[2].items[0].options?.ranges?.t, ['0', String.raw`2\pi`])
// 群「断面」（文書 10 の SL11）: 12 個、どれも 2D の切り口で開き（slice）、▶ を始める（最後の 1 つ前までは断面の ▶・最後は文書 20 の位置の式と a の ▶）。名前は群の中で重ならない（一覧の鍵）
const slices = OLD_SAMPLE_GROUPS.find((g) => g.title === '断面')
if (!slices) throw new Error('群「断面」が無い')
check(slices.samples.length - viewSampleCount(slices.title), 12, '断面の数')
check(new Set(slices.samples.map((s) => s.label)).size, slices.samples.length, '断面の名前')
check(slices.samples.every((s) => s.slice !== undefined && s.view !== undefined), true, '断面と表示範囲')
check(slices.samples.every((s) => s.slice!.play === true || s.slice!.playTilt === true || s.play !== undefined), true, '▶')
// 位置は設定の箱の中
check(slices.samples.every((s) => s.slice!.pos === undefined || Math.abs(s.slice!.pos) <= s.view!.half), true, '位置')
// (5) は傾きの ▶、(9)〜(11) は座標面（球・円柱・球）、(11) は設定の箱 ±8 と A(r) のグラフ
check(slices.samples[4].slice, { pos: 1, playTilt: true }, '円錐曲線')
check(slices.samples.map((s) => s.slice!.coord ?? null), [null, null, null, null, null, null, null, null, 'sphere', 'cylinder', 'sphere', null], '座標面')
check([slices.samples[10].view!.half, slices.samples[10].items[0].options?.sliceGraph], [8, true], '電子の雲')
// 断面の位置を a で決める例（文書 20 の D11）: 2D の切り口の位置の欄（xy 平面 = z の位置）を a にして、a を ▶ で動かす。値の行 √(4−a²) は a のスライダーの後
const byA = slices.samples[11]
check([byA.fieldExprs, byA.play, byA.slice], [{ 'flat.pos.2': 'a' }, 'a', { plane: 2 }], '位置を a で')
check(byA.items.map((i) => i.param ?? null), ['a', null, null], '位置を a での行')
check(byA.items[2].latex, String.raw`\sqrt{4-a^2}`, '半径の行')
check(OLD_SAMPLE_GROUPS.flatMap((g) => g.samples).filter((s) => s.fieldExprs !== undefined).length, 1, '式で決める欄のある例')
// 群「フラクタル」（文書 3 の I2）: I2 の 23 個・定義どおりの漸化式の集合 2 つ（文書 33）・集合の差で作る有限の段 5 つ（文書 23 の ST16 の 2 つと ST5 の 3 つ）と深い拡大の名所 3 つ（最後）。名前は重ならない。
// I2 のサンプルはどれも表示範囲を決めて開き、行は全部変換できる
const fractal = OLD_SAMPLE_GROUPS.find((g) => g.title === 'フラクタル')
if (!fractal) throw new Error('群「フラクタル」が無い')
check(fractal.samples.length - viewSampleCount(fractal.title), 35, 'フラクタルの数')
check(new Set(fractal.samples.map((s) => s.label)).size, fractal.samples.length, 'フラクタルの名前')
// 見方のサンプル（samples/views/）はその後ろに付く
check(fractal.samples.slice(0, fractal.samples.length - viewSampleCount(fractal.title)).slice(-3).every((s) => s.label.startsWith('マンデルブロ集合の拡大')), true, '深い拡大は最後')
check(fractal.samples.filter((s) => s.items.some((si) => si.latex.includes(String.raw`\setminus`))).length, 5, '集合の差で作る段')
const made = fractal.samples.slice(0, 23)
check(made.every((s) => s.view !== undefined), true, '表示範囲')
// 3D は表示範囲を図形が収まる大きさに（I3 の 4）、2D は 2D 表示で開く。3D のどれかは F8 の配色で面を塗る
const solid = made.filter((s) => /\\operatorname\{(menger|mandelbulb)\}/.test(s.items[s.items.length - 1].latex))
check(solid.map((s) => s.view!.half), [1.2, 1.5], '3D の表示範囲')
check(made.filter((s) => !solid.includes(s)).every((s) => s.flat === true), true, '2D')
check(solid.some((s) => s.items.some((si) => si.options?.fractal?.paint3d !== undefined)), true, '3D を配色で塗る')
// 点の群の ▶ を届いてから始める例は、見せ方「動き」の行を持つ
check(made.filter((s) => s.playIterate).every((s) => s.items.some((si) => si.options?.fractal?.motion === true)), true, '動きの ▶')
// 群「パラメータの平面」（文書 18 の PP7・PP8）: 5 つ、どれも 2D。点の行（pane.on）を 1 つ持ち、範囲の欄は 4 つ、行は全部変換できる。小窓の行は place で書く
const plane = OLD_SAMPLE_GROUPS.find((g) => g.title === 'パラメータの平面')
if (!plane) throw new Error('群「パラメータの平面」が無い')
check(plane.samples.length - viewSampleCount(plane.title), 5, 'パラメータの平面の数')
check(new Set(plane.samples.map((s) => s.label)).size, plane.samples.length, 'パラメータの平面の名前')
check(plane.samples.every((s) => s.flat === true), true, '2D')
for (const s of plane.samples) {
  const pts = s.items.filter((si) => si.options?.pane?.on)
  check(pts.length, 1, '点の行')
  check(pts[0].options!.pane!.range!.length, 4, '範囲の欄')
  check(s.items.some((si) => si.options?.place === 'pane'), true, '小窓の行')
  // 点は 2 つのスライダーの文字（スライダーの行より後ろ。説明が動く行はスライダーより下）
  const first = s.items.findIndex((si) => si.options?.pane?.on)
  check(s.items.slice(0, first).some((si) => si.param !== undefined), true, 'スライダーが点より上')
}
// 2D 表示で r=3.2 は極座標の円になるので、ロジスティック写像の例は r を使わない
check(plane.samples[1].items.some((si) => /\br\b/.test(si.latex)), false, 'r を使わない')
// PP8: 行列の成分の平面。小窓の行は線形写像の行（@linear）で、行列の成分に点の文字 a・b を使う
const matrixPlane = plane.samples[4].items.filter((si) => si.options?.place === 'pane').map((si) => latexToText(si.latex))
check(matrixPlane.length, 1, '行列の成分の平面の小窓の行')
check(/^@linear\(.*\ba\b.*\bb\b.*\)$/.test(matrixPlane[0]), true, '小窓の行は a・b を成分に持つ線形写像の行')
// 群「線形写像」（文書 14 の LX8）: 15 個。名前は重ならず、どれも線形写像の行（@linear）か 2 次形式の行（LX10。{vec_x} ^(T)…{vec_x}）を持つ。
// ▶ の付く例は play か playLinear。写す式（mapRow）は線形写像の行を指す
const linearGroup = OLD_SAMPLE_GROUPS.find((g) => g.title === '線形写像')
if (!linearGroup) throw new Error('群「線形写像」が無い')
check(linearGroup.samples.length - viewSampleCount(linearGroup.title), 15, '線形写像の数')
check(new Set(linearGroup.samples.map((s) => s.label)).size, linearGroup.samples.length, '線形写像の名前')
for (const s of linearGroup.samples) {
  const texts = s.items.map((si) => latexToText(si.latex))
  check(texts.some((t) => /^@linear\(/.test(t) || /^\{vec_x\} \^\(T\).*\{vec_x\} =/.test(t)), true, s.label + ' に線形写像の行か 2 次形式の行')
  check(s.play !== undefined || s.playLinear === true, true, s.label + ' の ▶')
  for (const si of s.items) if (si.mapRow !== undefined) check(/^@linear\(/.test(texts[si.mapRow]), true, s.label + ' の mapRow')
}
// 3×3・2×3・3×2 は 3D、ほかは 2D
check(linearGroup.samples.map((s) => s.flat), [true, true, true, true, true, true, true, true, true, true, true, false, false, false, true], '2D・3D')
// 群「関係と写像」（文書 13 の RL10 の 16 個と文書 25 の FV16c の 2 個）: 18 個、名前は重ならない。どれも 2D で開き、すべての行が変換できる。
// ⚙ を入れて開く例（逆関数の枝・ハッセ図・矢印図・類ごとに塗る・凸か調べる）は、見せたいものが最初から出る
const relGroup = OLD_SAMPLE_GROUPS.find((g) => g.title === '関係と写像')
if (!relGroup) throw new Error('群「関係と写像」が無い')
check(relGroup.samples.length - viewSampleCount(relGroup.title), 18, '関係と写像の数')
check(new Set(relGroup.samples.map((s) => s.label)).size, relGroup.samples.length, '関係と写像の名前')
check(relGroup.samples.every((s) => s.flat === true), true, '関係と写像は 2D')
for (const s of relGroup.samples) for (const si of s.items) check(typeof latexToText(si.latex), 'string', s.label + ' の行')
const relOptions = relGroup.samples.flatMap((s) => s.items.map((si) => si.options))
check(relOptions.some((o) => o?.inverseBranches === true), true, '逆関数の枝')
check(relOptions.map((o) => o?.relation?.view).filter((v) => v !== undefined), ['hasse', 'arrows'], '見せ方')
check(relOptions.some((o) => o?.classPaint === true), true, '類ごとに塗る')
check(relOptions.filter((o) => o?.convex === true).length, 2, '凸か調べる')
// 商の 3 つ（貼り合わせの 3D）は群「位相幾何」に残す
const topo = OLD_SAMPLE_GROUPS.find((g) => g.title === '位相幾何')
check(['商空間 ℝ/ℤ の同値類と円周', '商空間 ℝ²/ℤ² の辺の点とトーラスへの変形', '商空間としてのメビウスの帯（同値な 2 点）'].filter((l) => !topo?.samples.some((s) => s.label === l)), [], '商の 3 つ')
// 群「… の略記」（文書 19 の EL9。「式と計算」の欄）: 10 個、名前は群の中でもほかの群とも重ならない。どの行も … を含む（読み方を出す）
const ellipsisGroup = OLD_SAMPLE_GROUPS.find((g) => g.title === '… の略記')
if (!ellipsisGroup) throw new Error('群「… の略記」が無い')
check(ellipsisGroup.samples.length - viewSampleCount(ellipsisGroup.title), 10, '… の略記の数')
const everyLabel = OLD_SAMPLE_GROUPS.flatMap((g) => g.samples.map((s) => s.label))
check(new Set(everyLabel).size, everyLabel.length, 'サンプルの名前はどの群とも重ならない')
check(ellipsisGroup.samples.every((s) => s.items.some((si) => /\\cdots|\\ldots/.test(si.latex))), true, '… を含む')
check(OLD_SAMPLE_GROUPS.filter((g) => g.title === '… の略記').length, 1, '群は 1 つ')
// 群「無限積」（文書 19 の EL16。「式と計算」の欄で「… の略記」の次）: 7 個、どれも Π か q-ポッホハマー記号を含む。名前はほかの群と重ならない（上の検査）
const productGroup = OLD_SAMPLE_GROUPS.find((g) => g.title === '無限積')
if (!productGroup) throw new Error('群「無限積」が無い')
check(productGroup.samples.length - viewSampleCount(productGroup.title), 7, '無限積の数')
check(productGroup.field, '式と計算', '無限積の欄')
const fields = OLD_SAMPLE_GROUPS.filter((g) => g.field === '式と計算').map((g) => g.title)
check(fields.indexOf('無限積'), fields.indexOf('… の略記') + 1, '… の略記の次')
check(productGroup.samples.every((s) => s.items.some((si) => /\\prod|\\left\(x;x\\right\)/.test(si.latex))), true, 'Π を含む')
// q-ポッホハマー記号の 2 つは @qpoch に変わる
check(productGroup.samples.filter((s) => s.items.some((si) => latexToText(si.latex).includes('@qpoch(x,x,∞)'))).length, 2, 'q-ポッホハマー記号')
// sin x の積は段 m（⚙）で打ち切った形で開く
check(productGroup.samples[0].items[1].options?.nestStage, 4, '段 m')
// 断面の値を ▶ で動かして開く例（文書 23 の ST16。view.playSlice）: 動かすのは表示していない座標（w 以降）で、次元の中。範囲は小さい方から
const slicePlays = OLD_SAMPLE_GROUPS.flatMap((g) => g.samples).filter((s) => s.view?.playSlice !== undefined)
check(slicePlays.length >= 9, true, '断面の ▶ の例')
for (const s of slicePlays) {
  const v = s.view!
  check(v.playSlice! >= 3 && v.playSlice! < v.dims, true, `断面の ▶ の座標: ${s.label}`)
  if (v.sliceRange) check(v.sliceRange[0] < v.sliceRange[1], true, `断面の範囲: ${s.label}`)
}
// 4 次元の単体（連立の不等式）は w の断面の ▶ で開く
check(slicePlays.some((s) => s.items.some((si) => /\\begin\{cases\} x \\ge 0 .*w \\ge 0/.test(si.latex))), true, '4 次元の単体')
console.log('samples.test.ts ok')
