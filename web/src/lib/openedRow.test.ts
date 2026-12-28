// 番号ごとの項を開くボタンを出す行（views/openedRow.ts）と、教科書の式が計算エンジンの文になることのテスト。実行: npm test -- openedRow
import { latexToSetText } from './latex.ts'
import { hasFeature } from './views/features.ts'
import { hasFold, isOpenable, isPlainTable, seeCell, sizesOf, toggled } from './views/openedRow.ts'
import { patchView, savedViewSettings, viewRequest } from './views/settings.ts'
import type { PlotItem } from './types.ts'

function check(name: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw Error(`${name}\n    結果: ${JSON.stringify(got)}\n    期待: ${JSON.stringify(want)}`)
}
const row = (latex: string, more: Partial<PlotItem> = {}) => ({ latex, ...more }) as PlotItem
const R = String.raw

// 1. 番号でまとめる式のある行。式の形だけで決まる
for (const l of [R`C_{ij}=\sum_kA_{ik}B_{kj}`, R`\sum_{k=1}^{5}k^2`, R`\max_kP_kQ_{kj}`, R`\min_k\left(c_k+d_{kj}\right)`, R`\bigvee_k\left(R_{ik}\land S_{kj}\right)`, R`\prod_{k\in\varnothing}k`, R`\max_{k\in\{1,2\}}P_k`, R`\sum_{1\le k\le n}k`, R`f(x)=\sum_{k=0}^{3}x^k`, R`\sum\limits_{m=1}^{4}m`]) check(l, hasFold(l), true)
for (const l of [R`C=AB`, R`\int_0^1x\,dx`, R`\max_{t\in[0,1]}t^2`, R`\lim_{x\to0}x`, R`y=x^2`, R`\max(1,2)`]) check(l, hasFold(l), false)

// 2. 行列の積は、値が行列と分かる行だけ（数 A・B の積 AB には出さない）
check('C=AB', isOpenable(row('C=AB', { kind: 'C の定義（行列。矢印は列ベクトル）' })), true)
check('AB', isOpenable(row('AB', { kind: '行列の列ベクトル' })), true)
check('(AB)_{12}', isOpenable(row(R`\left(AB\right)_{12}`, { kind: 'z = f(x, y)' })), true)
check('数の積', isOpenable(row('AB', { kind: 'z = f(x, y)' })), false)
check('スライダー', isOpenable(row('n=3', { param: 'n' } as unknown as Partial<PlotItem>)), false)

// 3. 数だけの表は開けない（⚙ に理由を出す）。開いた行は、誤りでも閉じられる
const plain = row(R`C=\begin{pmatrix}19&22\\43&50\end{pmatrix}`, { kind: '行列の列ベクトル' })
check('数だけの表', [isOpenable(plain), isPlainTable(plain), hasFeature(plain, 'opened')], [false, true, true])
check('開いた行', isOpenable(row('?', { view: { opensum: true }, error: '…' })), true)
check('ただの式', hasFeature(row('y=x^2', { kind: 'y = f(x)' }), 'opened'), false)

// 4. 押すと開き、もう一度で閉じる。閉じても、見ていた成分と見方は残る。保存・計算エンジンへの文
const open = patchView({ opcell: 1, opway: 'best' }, toggled(row('C=AB')))
check('開く', open, { opcell: 1, opway: 'best', opensum: true })
check('閉じる', patchView({ ...open, opframe: '0,0,1' }, toggled(row('C=AB', { view: open }))), { opcell: 1, opway: 'best' })
check('保存', savedViewSettings(open), open)
check('文', viewRequest(open, []), 'opcell=1\nopway=best\nopensum=true')

// 5. 計算エンジンの知らせた大きさと、成分の番号
const knob = (key: string, value: number, name = '') => ({ key, name, value, slider: null })
const scene = { feature: 'opened', knobs: [knob('oprows', 2), knob('opcols', 3), knob('oprow0', 1), knob('opcol0', 1), knob('opcell', 5), knob('opcount', 4, 'm'), knob('optables', 1, 'paths'), knob('opway', 1, 'cheap'), knob('opcut', 0), knob('opscale', 7)] }
const s = sizesOf(row('C=AB', { scene } as unknown as Partial<PlotItem>))!
check('大きさ', [s.rows, s.cols, s.at, s.count, s.letter, s.tables, s.paths, s.way, s.cut, s.scale], [2, 3, [2, 3], 4, 'm', true, true, 'cheap', false, 7])
check('成分', [seeCell(s, 1, 2), seeCell(s, 9, -4)], [{ opcell: 1 }, { opcell: 3 }])

// 6. 教科書の式が届く文
check('Σ', latexToSetText(R`C_{ij}=\sum_kA_{ik}B_{kj}`).replace(/\s/g, ''), 'C_(ij)=@sumset(k;⊤)A_(ik)B_(kj)')
check('max', latexToSetText(R`\max_kP_kQ_{kj}`).replace(/\s/g, ''), '@choicemax(k)P_(k)Q_(kj)')
check('min', latexToSetText(R`\min_k(c_k+d_{kj})`).replace(/\s/g, ''), '@choicemin(k)(c_(k)+d_(kj))')
check('∨', latexToSetText(R`\bigvee_k(R_{ik}\land S_{kj})`).replace(/\s/g, ''), '@bigcup(k;⊤)(R_(ik)∧S_(kj))')
// ∀i,k の k は、積の k でなく変数（前は k·A_{ik} > 2 と読んだ）
check('∀i,k', latexToSetText(R`\forall i,k\ A_{ik}>2`).replace(/\s/g, ''), '@forall(i∈ℤ)@forall(k∈ℤ)A_(ik)>2')
check('∀m,n', latexToSetText(R`\forall m,n\quad m+n=n+m`).replace(/\s/g, ''), '@forall(m∈ℤ)@forall(n∈ℤ)m+n=n+m')
check('∀x の後の積', latexToSetText(R`\forall x,a\,x^2\ge0`).replace(/\s/g, ''), '@forall(x)ax^(2)>=0')
console.log('ok')
