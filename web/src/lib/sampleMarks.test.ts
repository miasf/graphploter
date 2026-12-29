// サンプルの目印（文書 38 の SG3。sampleMarks.ts）のテスト。実行: npm test -- sampleMarks
//
// 「動く」のうち計算エンジンの絵のコマで動く例の一覧 samples/framed.ts は、ここで全部の候補を流して比べる。違ったら落ちるので、作り直す:
//   npm run wasm -- --fast の後に FRAMED_WRITE=1 npm test -- sampleMarks
// @ts-ignore node の型を入れていない
import { existsSync, readFileSync, writeFileSync } from 'node:fs'
import { sampleRowText } from './sampleChecks.ts'
import { MARKS, markOf, marksOf, playsByItself } from './sampleMarks.ts'
import { matches } from './sampleSearch.ts'
import { SAMPLE_GROUPS, type Sample } from './samples.ts'
import { FRAMED } from './samples/framed.ts'
import { frameCount, readScene } from './views/scene.ts'
import { viewRequest } from './views/settings.ts'

// @ts-ignore node の型を入れていない
const env = process.env as Record<string, string | undefined>
const R = String.raw
let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) === JSON.stringify(want)) return
  failures++
  console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}

// ---- 1. 中身から決まること（小さな例。名前・式・設定を変えて） ----
const make = (rows: string[], more: Partial<Sample> = {}): Sample => ({ label: '例', items: rows.map((latex) => ({ latex })), ...more })
const marks = (rows: string[], more?: Partial<Sample>) => marksOf(make(rows, more)).join(' ')
for (const [name, got, want] of [
  // 4 次元: 座標の数だけで決まる
  ['4 次元', marks(['x^2+y^2+z^2+w^2=4'], { dims: 4 }), '4次元 3D'],
  ['5 次元', marks([R`\left(t_1,t_2,t_3,t_4,t_5\right)`], { view: { dims: 5, half: 2 } }), '4次元 3D'],
  ['3 次元は 4 次元でない', marks(['x^2+y^2+z^2=4'], { dims: 3 }), '3D'],
  ['値の w は座標でない', marks([R`w=\sin x+\sin y+\sin z`]), '3D'],
  ['4 次元を 2D で', marks(['x^2+w^2=1'], { flat: true, dims: 4 }), '4次元'],
  // 3D: 2D で開く例は立体でない
  ['曲面', marks(['z=xy']), '3D'],
  ['同じ式を 2D で', marks(['z=xy'], { flat: true }), ''],
  ['切り口は 2D', marks(['x^2+y^2+z^2=4'], { slice: {} }), ''],
  ['座標系', marks(['x=2'], { coord: { preset: 'sphere', morph: 1 } }), '3D'],
  ['座標系を 2D で', marks(['x=2'], { coord: { preset: 'cylinder', morph: 1, flat: true } }), ''],
  ['3D と書いた例', marks(['y=x^2'], { flat: false }), '3D'],
  ['空間の点', marks([R`\left(1,-2,3\right)`]), '3D'],
  ['平面の点', marks([R`\left(1,-2\right)`]), ''],
  ['らせん', marks([R`\left(\cos t,\sin t,\frac{t}{5}\right)`]), '3D'],
  ['円', marks([R`\left(\cos t,\sin t\right)`]), ''],
  ['面を張る式', marks([R`\sin\left(xy\right)`]), '3D'],
  ['平面の関数', marks([R`y=\cos x`]), ''],
  ['z の入った y =', marks(['y=xz']), '3D'],
  ['値だけ', marks([R`1+\frac{1}{2}`, R`\sqrt{5}`]), ''],
  ['値と球', marks([R`1+\frac{1}{2}`, 'x^2+y^2+z^2=1']), '3D'],
  ['傾きの場', marks([R`y'=xy`]), ''],
  ['漸化式', marks(['b_1=3', R`b_{n+1}=\frac{b_n}{2}`]), ''],
  ['複素平面の格子', marks([R`\left(u+iv\right)^3`]), ''],
  ['持ち上げた複素数の値', marks(['z=e^{ix}']), '3D'],
  // 動く: ▶ が始まる例だけ。スライダーがあるだけ・押せば動くだけでは付かない
  ['スライダーの ▶', marks(['y=ax'], { flat: true, play: 'a' }), '動く'],
  ['スライダーだけ', marks(['a=1', 'y=ax'], { flat: true }), ''],
  ['回転の ▶', marks(['z=xy'], { view: { dims: 3, half: 2, play: 0 } }), '3D 動く'],
  ['回転した絵', marks(['z=xy'], { view: { dims: 3, half: 2, rotation: { 0: 30 } } }), '3D'],
  ['断面の ▶', marks(['x^2+y^2+z^2+w^2=4'], { view: { dims: 4, half: 2, playSlice: 3 } }), '4次元 3D 動く'],
  ['断面の範囲だけ', marks(['x^2+y^2+z^2+w^2=4'], { view: { dims: 4, half: 2, sliceRange: [-2, 2] } }), '4次元 3D'],
  ['切り口の ▶', marks(['z=xy'], { slice: { play: true } }), '動く'],
  ['切り口の ▶ なし', marks(['z=xy'], { slice: { play: false, pos: 1 } }), ''],
  ['移行の ▶', marks(['x=2'], { coord: { preset: 'sphere', morph: 0, play: true } }), '3D 動く'],
  ['積分の図の ▶', marks([R`\int_0^1x\,dx`], { flat: true, integralView: { story: true } }), '動く'],
  ['積分の図だけ', marks([R`\int_0^1x\,dx`], { flat: true, integralView: { bands: 5 } }), ''],
  ['コマを頼んだだけ', marks(['y=x'], { flat: true, playFrames: true }), ''],
  // 音: 「聞く」の欄を出した行がある例だけ
  ['音', marksOf({ label: '例', flat: true, items: [{ latex: R`y=\sin x`, options: { view: { 'panel.sound': true } } }] }).join(' '), '音'],
  ['音を切った', marksOf({ label: '音を聞く', flat: true, items: [{ latex: R`y=\sin x`, options: { view: { 'panel.sound': false } } }] }).join(' '), ''],
] as const) check(name, got, want)

// ---- 2. 本物のサンプル。開いた絵を見て決めた答え（題の初めの字で引く） ----
const all = SAMPLE_GROUPS.flatMap((g) => g.samples)
for (const [start, want] of [
  ['正八胞体（4次元の立方体）の頂点と辺の投影', '4次元 3D 動く'],
  ['4次元の超球の断面（w を固定）', '4次元 3D'],
  ['ジャイロイドの式の値の分布', '3D'],
  ['sin x + sin y + sin z の等値面', '4次元 3D'],
  ['点の座標のリスト（3次元の 4 点）', '3D'],
  ['行列 (1 1 1) の核（原点を通る平面）', '3D'],
  ['オイラーの公式と単位円・らせん', '3D'],
  ['2 乗写像による右半平面の格子の像（放物線）', ''],
  ['方向場と解曲線（y′ = x − y）', ''],
  ['循環小数と分数（0.999… = 1）', ''],
  ['ウォリスの積の 3 つの表示', ''],
  ['矩形波のフーリエ級数（奇数次の正弦の部分和）', '動く'],
  ['せん断変換による単位円の像（面積の保存）', '動く'],
  ['うなり（441 Hz', '音'],
  ['ロジスティック写像の可聴化（周期とカオス）', '音'],
  ['スペクトルの周波数分解能', ''],
  ['固定端をもつ弦の振動（三角形の初期波形）', '動く'],
  ['集合の包含と反例（円板とひし形）', ''],
] as const) {
  const found = all.filter((s) => s.label.startsWith(start))
  check(start, found.map((s) => marksOf(s).filter((m) => MARKS.includes(m)).join(' ')), [want])
}
for (const m of MARKS) {
  const n = all.filter((s) => marksOf(s).includes(m)).length
  check(`${m} の例がある・全部ではない`, n > 0 && n < all.length, true)
}

// ---- 3. 検索の言葉 ----
const words = ['4次元', '四次元', '4D', '４次元', '3D', '3次元', '３ｄ', '動く', '音', '4 次元', '3', 'd', '次元', '動', '音楽', '']
const norm = (w: string) => w.normalize('NFKC').toLowerCase()
check('言葉', words.map((w) => markOf(norm(w)) ?? null), ['4次元', '4次元', '4次元', '4次元', '3D', '3D', '3D', '動く', '音', null, null, null, null, null, null, null])
{
  const beat = all.find((s) => s.label.startsWith('うなり（441 Hz'))!
  const gyroid = all.find((s) => s.label === 'ジャイロイドの近似曲面')!
  const cube = all.find((s) => s.label.startsWith('正八胞体（4次元'))!
  const hit = (q: string, s: Sample) => matches(q, s.label, '', s.items, () => marksOf(s))
  check('音の例', ['音', '音 うなり', '3D', '動く'].map((q) => hit(q, beat)), [true, true, false, false])
  check('立体の例', ['3D', '3 次元', 'ｊ', '4次元', '3d ジャイロ', '音'].map((q) => hit(q, gyroid)), [true, true, false, false, true, false])
  check('4 次元の例', ['4 次元', '４Ｄ 動く', '4次元 音'].map((q) => hit(q, cube)), [true, true, false])
  // どの目印の言葉でも、付いた例は全部出る
  for (const m of MARKS) check(`${m} で全部出る`, all.filter((s) => marksOf(s).includes(m) && !hit(m, s)).length, 0)
  // 目印の言葉でなければ、目印を調べない（打つたびに全部の式を読まない）
  let asked = 0
  matches('ガウス sin(x)', 'ガウス', '', [{ latex: R`\sin x` }], () => { asked++; return [] })
  check('調べない', asked, 0)
}

// ---- 4. 絵のコマの一覧（samples/framed.ts）が、計算エンジンの答えと同じ ----
check('一覧の題', FRAMED.filter((label) => !all.some((s) => s.label === label && s.playFrames && !playsByItself(s))), [])
const wasm = new URL('../wasm-core/graph_core_bg.wasm', import.meta.url)
if (!existsSync(wasm)) console.log('sampleMarks: WASM が無いので、絵のコマの一覧の確かめは飛ばした（npm run wasm -- --fast）')
else {
  const api = await import('../wasm-core/graph_core.js')
  await api.default({ module_or_path: readFileSync(wasm) })
  const none = new Float64Array(0)
  const numberOf = (latex: string) => {
    const text = latex.slice(latex.indexOf('=') + 1).replace(/\\pi/g, String(Math.PI))
    const n = Number(text)
    return Number.isFinite(n) ? n : 1
  }
  /** どれかの行の絵に、2 つ以上のコマがあるか（画面と同じく、隠した行・パラメータの行は数えない） */
  const hasFrames = (sample: Sample): boolean => {
    const sliders = sample.items.filter((i) => i.param !== undefined)
    const rows = sample.items.filter((i) => i.param === undefined)
    const texts = rows.map(sampleRowText)
    const names = sliders.map((i) => sampleRowText(i).split('=')[0].replace(/[\s{}_]/g, ''))
    const values = new Float64Array(sliders.flatMap((i) => [numberOf(i.latex), 0]))
    const h = sample.view?.half ?? 5
    const [x0, x1, y0, y1] = sample.view?.xy ?? [-h, h, -h, h]
    const dims = sample.view?.dims ?? sample.dims ?? 3
    // 定義の棚（文書 31 の LF8）の「定義に合う数を集めた集合」{n∈{…}∣…} は、有限集合の値だけの行。1 行に十数秒かかるものがあるので流さない
    const shelf = rows[0].latex.includes(':\\Leftrightarrow')
    return rows.some((row, k) => {
      if (row.options?.visible === false || (shelf && row.latex.startsWith('\\left\\{n\\in'))) return false
      // コマのある絵は、どれも 1 回目の返事で届く（途中で返す長い行は、値の計算のほう）
      for (let turn = 0; turn < 3; turn++) {
        api.definitions(texts.join('\n'))
        api.view_settings(viewRequest(row.options?.view, []))
        let r
        try {
          r = api.plot(
            texts[k], new Float64Array([x0, x1, y0, y1, -h, h]), 24, 12, '', none, names.join(','), values, '', dims, new Uint32Array([0, 1, 2]), new Float64Array(dims),
            new Float64Array(2 * dims).fill(NaN), '', none, 16, new Float64Array((dims * (dims - 1)) / 2 + 7), new Float64Array(dims + 2), 0, 0, false, sample.flat === true, 1, true, 0,
          )
        } catch {
          return false
        }
        const scene = readScene(r.scene_head(), () => r.take_scene_data())
        const count = scene ? frameCount(scene) : 0
        const more = r.unfinished
        r.free()
        if (count > 1) return true
        if (!more) return false
      }
      return false
    })
  }
  const found = all.filter((s) => s.playFrames && !playsByItself(s) && hasFrames(s)).map((s) => s.label).sort()
  if (env.FRAMED_WRITE) {
    const head = '// 開くと、計算エンジンの作った絵のコマが ▶ で動くサンプルの題（目印「動く」。sampleMarks.ts）。\n'
      + '// 手で直さない。サンプルを足して sampleMarks.test.ts が落ちたら、npm run wasm -- --fast の後に FRAMED_WRITE=1 npm test -- sampleMarks で作り直す\n'
    writeFileSync(new URL('./samples/framed.ts', import.meta.url), `${head}export const FRAMED: readonly string[] = [\n${found.map((l) => `  ${JSON.stringify(l)},\n`).join('')}]\n`)
    console.log(`samples/framed.ts を書いた（${found.length} 個）`)
  } else {
    check('足りない（FRAMED_WRITE=1 npm test -- sampleMarks で作り直す）', found.filter((l) => !FRAMED.includes(l)), [])
    check('余っている（FRAMED_WRITE=1 npm test -- sampleMarks で作り直す）', FRAMED.filter((l) => !found.includes(l)), [])
  }
}

if (failures > 0) throw new Error(`sampleMarks: ${failures} 件が違います`)
console.log(`sampleMarks: ok（${MARKS.map((m) => `${m} ${all.filter((s) => marksOf(s).includes(m)).length}`).join('・')}）`)
