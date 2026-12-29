// 特異点のまわりの ⚙（views/germRow.ts）: 行の見分け・見せ方・保存
import { GERM, GERM_ANGLE, GERM_MODE, GERM_MODES, germMode, germOn, isGermRow } from './views/germRow.ts'
import { hasFeature } from './views/features.ts'
import { patchView, savedViewSettings } from './views/settings.ts'
import { SAMPLES } from './samples/views/germ.ts'

function check(name: string, actual: unknown, expected: unknown) {
  if (JSON.stringify(actual) !== JSON.stringify(expected)) throw new Error(`${name}: ${JSON.stringify(actual)} → expected ${JSON.stringify(expected)}`)
}

const action = { label: '特異点のまわりを見る', set: [GERM, 'true'] }
const row = (latex: string, view?: Record<string, string | number | boolean>, actions: unknown[] = []) => ({ latex, view, scene: { feature: 'singular', actions } }) as never

check('ボタンの付いた行', isGermRow(row('z^2=w^3', undefined, [action])), true)
check('ボタンの無い行', isGermRow(row('x^2+y^2=z^2')), false)
check('入れてある行', isGermRow(row('z^2=w^3', { [GERM]: true })), true)
check('⚙ を出すのも同じ', [hasFeature(row('z^2=w^3', undefined, [action]), 'singular'), hasFeature(row('x^2+y^2=z^2'), 'singular')], [true, false])

const told = (name: string, value: number, view?: Record<string, string>) => germMode({ view, scene: { knobs: [{ key: GERM, name, value }] } } as never)
check('見せ方の既定', germMode({ scene: undefined }), { mode: 'link', free: true })
for (const [m] of GERM_MODES) check(`見せ方 ${m}`, told(m, 1, { [GERM_MODE]: m }), { mode: m, free: true })
check('知らない見せ方', told('link', 1, { [GERM_MODE]: 'x' }).mode, 'link')
check('実数の曲線は開くだけ', told('blow', 0, { [GERM_MODE]: 'page' }), { mode: 'blow', free: false })
check('球面のある行は切るだけ', told('link', 0, { [GERM_MODE]: 'page' }), { mode: 'link', free: false })

// 保存して開き直しても残り、しまうと消える（見せ方は残る）
const kept = savedViewSettings(JSON.parse(JSON.stringify({ [GERM]: true, [GERM_MODE]: 'page', [GERM_ANGLE]: 1.5 })))
check('保存', kept, { germ: true, germv: 'page', germt: 1.5 })
check('しまう', [germOn(kept), germOn(patchView(kept, { [GERM]: undefined })), patchView(kept, { [GERM]: undefined })?.[GERM_MODE]], [true, false, 'page'])

// サンプルは 1 つの題に 1 つ、4 つの見せ方の全部
const used = Object.values(SAMPLES).flat().flatMap((s) => s.items.filter((i) => i.options?.view?.[GERM]).map((i) => String(i.options!.view![GERM_MODE] ?? 'blow')))
check('サンプルの見せ方', used.sort(), GERM_MODES.map((m) => m[0]).sort())
console.log('ok')
