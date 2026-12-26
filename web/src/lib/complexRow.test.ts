// 複素数の行の「ℂ」（complexRow.ts）のテスト。実行: npm test -- complexRow
import {
  applyView, argText, arrowsAlong, chooseView, compressedText, complexRowOf, complexText, compress, declaresComplex, expand, expandedTick, fitWindow, readoutText,
  restoreMagnitudes, savedComplexRow, sectionOf, sectionPoint, sectionShare, sizeText, switchComplex, traceCurve, viewOf, type Point,
} from './complexRow.ts'
import type { PlotItem } from './types.ts'

let failures = 0
function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    failures++
    console.log(`NG  ${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
  }
}
const R = String.raw

// 1. どの行に出すか（出す行と出さない行を同じ数）
const yes = [
  'z^2+1', R`\frac{1}{1+z^2}`, R`e^z`, R`\sum_{n=0}^{10}z^n`, R`\sqrt{z-a}`, 'z',
  R`f\left(z\right)=z^2+a`, R`g\left(w\right)=\frac{1}{w}`, R`h\left(\zeta\right)=\zeta^2`, R`f_1\left(z\right)=\overline{z}`,
  R`p(z)=\left|z\right|`, R`q\left(z\right)=\sum_{n=1}^{5}\frac{z^n}{n}`, R`f\left(z\right)=3`, R`F\left(z\right)=iz`,
]
const no = [
  R`\sum_{i=1}^{n}i`, R`\int_0^1z^2dz`, 'z=x^2+y^2', 'x^2+y^2+z^2', 'x^2+y^2+z^2=1', 'z+x',
  R`f\left(x\right)=x^2`, R`f\left(z\right)=\left(z,1\right)`, R`f\left(z\right)=z+x`, R`f\left(z\right)=\int_0^zt\,dt`,
  R`z\in\mathbb{C}`, R`z<1`, R`e^{it}`, R`f\left(x,y\right)=x+iy`,
]
for (const l of yes) check(`出す ${l}`, complexRowOf(l) !== null, true)
for (const l of no) check(`出さない ${l}`, complexRowOf(l), null)
check('同じ数', yes.length, no.length)
check('定義の行の文', complexRowOf(R`g\left(w\right)=\frac{1}{w}`), { name: 'g', variable: 'w', plot: R`z=g\left(x+iy\right)`, map: 'g(w)=((1)/(w))' })
check('添字の付いた名前', complexRowOf(R`f_1\left(z\right)=z^3`)?.plot, R`z=f_1\left(x+iy\right)`)
check('式の行の写像の文', complexRowOf('z^2+1')?.map, '@conformal(z^(2)+1)')

// 2. 案内: z ∈ ℂ の行
check('z∈ℂ', declaresComplex([R`z\in\mathbb{C}`], 'z'), true)
check('a, z∈ℂ', declaresComplex(['y=x', R`a,z\in\mathbb C`], 'z'), true)
check('w∈ℂ は w の行へ', declaresComplex([R`w\in\mathbb{C}`], 'w'), true)
check('ほかの文字', declaresComplex([R`w\in\mathbb{C}`], 'z'), false)
check('z∈ℝ', declaresComplex([R`z\in\mathbb{R}`], 'z'), false)
check('z∈ℂ を含む集合', declaresComplex([R`\left\{z\in\mathbb{C}\mid\left|z\right|<1\right\}`], 'z'), false)

// 3. 押す前の見た目と、複素の行の見た目を別々に覚える
const item = (o: object = {}) => ({ latex: 'z^2+1', opacity: 1, ...o }) as unknown as PlotItem
{
  const it = item({ opacity: 0.6, complexMode: 'off' })
  switchComplex(it, true)
  check('押すと色の図', [viewOf(it), it.complexMode, it.lift, it.opacity, it.complexZ], ['color', 'arg', 0, 0.6, true])
  chooseView(it, { view: 'height', height: 'im' })
  it.opacity = 0.9
  check('高さ Im', [viewOf(it), it.complexMode, it.lift], ['height', 'im', undefined])
  switchComplex(it, false)
  check('戻すと押す前の見た目', [viewOf(it), it.complexMode, it.lift, it.opacity, it.complexZ], [null, 'off', undefined, 0.6, undefined])
  it.opacity = 0.3
  const saved = JSON.parse(JSON.stringify(it))
  const back = { ...saved, complexRow: savedComplexRow(saved.complexRow) } as PlotItem
  switchComplex(back, true)
  check('保存して開き直しても、複素の行の最後の見た目', [viewOf(back), back.complexMode, back.lift, back.opacity], ['height', 'im', undefined, 0.9])
  switchComplex(back, false)
  check('間に変えた元の見た目も', [back.complexMode, back.opacity], ['off', 0.3])
}
{
  // 前からある ⚙ の行: 見た目を変えない。外せば「しない」
  const it = item({ complexZ: true, complexMode: 're' })
  check('古い行は高さ', viewOf(it), 'height')
  applyView(it)
  check('古い行は触らない', [it.complexMode, it.lift], ['re', undefined])
  chooseView(it, { view: 'map' })
  check('見方を選ぶと作る', [it.complexRow?.height, it.complexMode, it.lift], ['re', 'arg', 0])
  switchComplex(it, false)
  check('外す', [it.complexMode, it.lift, it.complexZ], ['off', undefined, undefined])
}
check('壊れた保存データ', savedComplexRow({ view: 'x', probe: [1, 'a'], map: { r: -1, s: 7, center: [1, null] }, plain: { opacity: 9, complexMode: 'zz' } }), {
  view: 'color', height: 'abs', map: { shape: 'grid', center: [0, 0], r: 0, p: [-2, 0], q: [2, 2], s: 1 }, section: { line: 'real', p: [-2, -2], q: [2, 2] }, plain: { opacity: 1 },
})
check('無い', savedComplexRow(undefined), undefined)

// 4. 圧縮: 目盛りは元の値（log(1 + |f|) = 1 の所は e − 1 = 1.718…）
check('行って戻る', [0, 0.5, 3, 1e6].map((v) => Number(expand(compress(v)).toPrecision(9))), [0, 0.5, 3, 1e6])
check('圧縮の文に 1e-300 と書かない（e − 300 と読まれる）', /\de/.test(compressedText('z=x')), false)
check('目盛り', [0, 1, 2, 3, -1].map(expandedTick), ['0', '1.7', '6.4', '19', ''])
{
  const v = new Float32Array([1, 0, Math.log2(compress(8)), 0, 1, Math.log2(compress(0.25))])
  restoreMagnitudes(v)
  check('明るさの縞は元の大きさで', [v[2], v[5]].map((t) => Math.round(t * 1e4) / 1e4), [3, -2])
}

// 5. 読み取りの文
check('複素数の文', ([[1, 2], [1, -2], [0, 1], [0, -1], [-3, 0], [0, 0], [-1, 1.2e-16], [2.5, 1]] as Point[]).map(complexText), ['1+2i', '1−2i', 'i', '−i', '−3', '0', '−1', '2.5+i'])
check('読み取り', readoutText({ name: 'g', variable: 'w' }, [1, 1], [0, 2]), 'w = 1+i → g(w) = 2i')
check('大きさと偏角', [sizeText({ name: 'g' }, [0, 2]), sizeText({}, null)], ['|g| = 2, arg g = 0.5π', ''])
check('偏角', [[1, 0], [-1, 1e-17], [-1, -1e-17], [0, -2], [0, 0], [1, 1]].map((w) => argText(w as Point)), ['0', 'π', 'π', '−0.5π', '未定義', '0.25π'])
check('極', readoutText({ variable: 'z' }, [0, 0], null), 'z = 0 → f(z) = 値がありません（極など）')

// 6. 線のつなぎ方。像は手計算できる関数で
const on = (f: (s: number) => number[] | null) => (ss: number[]) => ss.map(f)
const win = { center: [0, 0] as Point, half: [5, 5] as Point }
const parts = (f: (s: number) => number[] | null) => traceCurve(on(f), win)!.parts
check('z² の円は 1 本', parts((s) => [Math.cos(4 * Math.PI * s), Math.sin(4 * Math.PI * s)]).length, 1)
check('1/x は 0 で切れる（格子の点がちょうど極）', parts((s) => (s === 0.5 ? null : [1 / (s - 0.5), 0])).length, 2)
check('1/x は 0 で切れる（極が点の間）', parts((s) => [1 / (s - 0.5012), 0]).length, 2)
check('急だがつながる', parts((s) => [Math.tanh((s - 0.5) * 2000), 0]).length, 1)
check('切れ目（√ の枝）で切れる', parts((s) => (s < 0.3 ? [0, 1] : [0, -1])).length, 2)
check('準備待ち', traceCurve(() => null, win), null)
for (const p of parts((s) => [1 / (s - 0.5012), 0])) check('同じ側だけ', p.every((q) => q.at[0] > 0) || p.every((q) => q.at[0] < 0), true)

// 7. 向き: 1/z で円は逆向きに回る
const circle = Array.from({ length: 201 }, (_, k) => (2 * Math.PI * k) / 200)
const turn = (l: number[][]) => arrowsAlong(l, [0.125, 0.625]).map(({ at, dir }) => Math.sign(at[0] * dir[1] - at[1] * dir[0]))
check('z は左回り', turn(circle.map((t) => [Math.cos(t), Math.sin(t)])), [1, 1])
check('1/z は右回り', turn(circle.map((t) => [Math.cos(t), -Math.sin(t)])), [-1, -1])
check('1 点につぶれた像には矢印が無い', arrowsAlong([[1, 1], [1, 1]], [0.5]), [])

// 8. 枠
check('0 が真ん中', fitWindow([[-3, 0], [0, 4], [3, -1], null]), { center: [0, 0], half: [5, 5] })
check('遠い像はそこへ寄る', fitWindow([[99, 0], [101, 1], [100, -1]]).center[0], 100)
check('空でも壊れない', fitWindow([]), { center: [0, 0], half: [1, 1] })

// 9. 断面
const rect = [-2, 4, -1, 3] as const
const sec = { line: 'real' as const, p: [0, 0] as Point, q: [3, 4] as Point }
check('実軸', sectionPoint(sec, rect, 0.5), [1, 0])
check('虚軸', sectionPoint({ ...sec, line: 'imag' }, rect, 0), [0, -1])
{
  check('4 次元の回転の保存', [savedComplexRow({ turn4: { plane: 'xu', angle: 370, near: true, hidden: 1 } })!.turn4, savedComplexRow({ turn4: { plane: 'zz' } })!.turn4, savedComplexRow({ turn4: 3 })!.turn4], [{ plane: 'xu', angle: 10, near: true }, { plane: 'uv', angle: 0 }, undefined])
  const row = savedComplexRow({ view: 'section', probe: [1, 0.5], section: { line: 'level' }, map: { range: 8 } })!
  check('点を通る横線', [sectionPoint(sectionOf(row), rect, 0)[1], sectionShare(sectionOf(row), rect, sectionPoint(sectionOf(row), rect, 0.25))], [0.5, 0.25])
  check('像の範囲', [row.map.range, savedComplexRow({ map: { range: 3 } })!.map.range], [8, undefined])
}
check('引いた線', sectionPoint({ ...sec, line: 'free' }, rect, 0.5), [1.5, 2])
check('近い所', sectionShare({ ...sec, line: 'free' }, rect, [1.5, 2]), 0.5)

if (failures > 0) throw new Error(`complexRow: ${failures} 件の失敗`)
console.log('complexRow: すべて成功')
