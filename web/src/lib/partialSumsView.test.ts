// 有限和の展開を 1 項ずつ見る（views/partialSums.ts）: 行の見分け・係数の図の寸法・サンプル・番号の積 ln
import { latexToText } from './latex.ts'
import { SAMPLES } from './samples/views/partialSums.ts'
import { bars, isPartialSum, latticeCells, PLOT_HEIGHT } from './views/partialSums.ts'
import type { SceneImage } from './views/scene.ts'

let failures = 0
function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) {
    failures++
    console.error(`NG  ${name}\n    結果: ${JSON.stringify(actual)}\n    期待: ${JSON.stringify(expected)}`)
  }
}

// ---- どの行に ⚙ を出すか ----
const row = (latex: string, kind: string, more = {}) => isPartialSum({ latex, kind, ...more } as Parameters<typeof isPartialSum>[0])
const Y = 'y = f(x)'
const Z = 'z = f(x, y)'
check('多項式の有限和', row(String.raw`y=\sum_{n=0}^{N}c_nP_n\left(x\right)`, Y), true)
check('2 重の和', row(String.raw`z=\sum_{k=-N}^{N}\sum_{l=-N}^{N}c_{k,l}e^{i\left(kx+ly\right)}`, Z), true)
check('2D では色', row(String.raw`z=\sum_{k=1}^{3}\sin kx`, 'z の値で塗り分け'), true)
check('条件で書いた和', row(String.raw`z=\sum_{k^2+l^2\le N^2}c_{k,l}\cos\left(kx+ly\right)`, Z), true)
check('曲線', row(String.raw`\sum_{i=0}^{3}B_i^3\left(t\right)P_i,0\le t\le1`, '媒介変数表示の曲線'), true)
check('名前の付いた部分和', row(String.raw`y=S_N\left(x\right)`, Y), true)
check('無限の和', row(String.raw`y=\sum_{n=1}^{\infty}\frac{\sin nx}{n}`, Y), false)
check('値だけの行', row(String.raw`\sum_{n=0}^{4}a_n^2`, Z, { value: '1' }), false)
check('積分の中の和', row(String.raw`y=\int_0^x\sum_{n=1}^{3}t^n\,dt`, Y), false)
check('和の無い行', row('y=x^2', Y), false)
check('誤りの行', row(String.raw`y=\sum_{n=0}^{N}c_nx^n`, Y, { error: '…' }), false)
check('入れた行は、誤りでも戻せる', row(String.raw`y=\sum_{n=0}^{N}c_nx^n`, Y, { error: '…', view: { exMode: 'sum' } }), true)

// ---- 図の寸法 ----
const image = (w: number, h: number, rect: [number, number, number, number], range: [number, number]): SceneImage => ({ name: 'size', w, h, rect, range, at: 0, n: w * h })
{
  const cells = latticeCells(image(3, 3, [-1.5, 1.5, -1.5, 1.5], [0, 2]), Float32Array.from([0, 0, 0, 0, 1, 0, 0, 0, 2]), null, 300)
  check('左下は (−1, −1)、右上は (1, 1)', [cells[0].k, cells[0].l, cells[8].k, cells[8].l], [-1, -1, 1, 1])
  check('上ほど l が大きい', cells[8].y < cells[0].y, true)
  check('大きさの割合', [cells[4].share, cells[8].share], [0.5, 1])
  check('枠の中に収まる', cells.every((c) => c.x >= -1e-9 && c.y >= -1e-9 && c.x + c.w <= 300 + 1e-9 && c.y + c.h <= PLOT_HEIGHT + 1e-9), true)
}
{
  const { cells, zero } = bars(image(3, 1, [-0.5, 2.5, -0.5, 0.5], [-1, 1]), Float32Array.from([0.5, 0, -1]), Float32Array.from([1, 1, 0]), 90)
  check('正の棒は 0 の線の上、負の棒は下', [cells[0].y + cells[0].h, cells[2].y], [zero, zero])
  check('足していない項', cells.map((c) => c.inside), [true, true, false])
  const up = bars(image(2, 1, [-0.5, 1.5, -0.5, 0.5], [0, 1]), Float32Array.from([0.25, 1]), null, 90)
  check('負が無ければ、0 の線は下', up.zero > PLOT_HEIGHT * 0.9, true)
}

// ---- 番号の積 ln と対数 ----
check('番号の積', latexToText(String.raw`e^{-2\pi i\left(km+ln\right)/8}`).includes('l*n'), true)
check('対数は対数', latexToText(String.raw`\ln\left(x\right)`).replace(/\s/g, ''), 'ln(x)')
check('打ちかけの対数', latexToText(String.raw`y=ln\left(x\right)`).replace(/\s/g, ''), 'y=ln(x)')
check('立体の名前', latexToText(String.raw`\operatorname{ln}\left(x\right)`).replace(/\s/g, ''), 'ln(x)')

// ---- サンプル ----
const all = Object.values(SAMPLES).flat()
check('サンプルの数', all.length, 8)
check('見方を入れてある例', all.filter((s) => s.items.some((i) => (i.options as { view?: { exMode?: string } } | undefined)?.view?.exMode === 'sum')).length, 5)

if (failures > 0) throw new Error(`${failures} 件失敗`)
console.log('partialSumsView: ok')
