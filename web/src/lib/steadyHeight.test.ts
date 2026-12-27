// 式の下の欄の高さを留める仕組み（steadyHeight.ts）。画面の要素の代わりに、高さと幅だけを持つものを渡す
import { forgetHeights, holdHeights, nextHeight, steadyHeight } from './steadyHeight.ts'

const eq = (what: string, got: unknown, want: unknown) => {
  if (JSON.stringify(got) !== JSON.stringify(want)) throw new Error(`${what}: ${JSON.stringify(got)}（正しくは ${JSON.stringify(want)}）`)
}
eq('伸びる', nextHeight(20, 40), 40)
eq('縮めない', nextHeight(40, 20), 40)
eq('小数の揺れ', nextHeight(40, 40.3), 40)

const watchers: (() => void)[] = []
Object.assign(globalThis, {
  ResizeObserver: class { constructor(f: () => void) { watchers.push(f) } observe() {} disconnect() {} },
  addEventListener: () => {},
})
/** 中身の高さ content を持つ欄（min-height が効く） */
const makeBox = () => {
  const b = { content: 16, clientWidth: 300, style: { minHeight: '' }, getBoundingClientRect: () => ({ height: Math.max(b.content, parseFloat(b.style.minHeight) || 0), top: 0 }) }
  return b
}
const box = makeBox()
const act = steadyHeight(box as unknown as HTMLElement, 'y=ax')
const show = (h: number) => {
  box.content = h
  watchers.forEach((f) => f())
  return box.getBoundingClientRect().height
}
eq('動かす前は中身のとおり', [show(32), show(16), show(48), show(16)], [32, 16, 48, 16])
holdHeights()
// 説明が 1 行 ⇄ 3 行に変わっても、往復しない
eq('動かしている間', [show(16), show(48), show(16), show(32), show(0), show(48)], [16, 48, 48, 48, 48, 48])
holdHeights()
eq('続けて動かしても戻らない', show(16), 48)
box.clientWidth = 200
eq('幅が変わったら測り直す', [show(32), show(16)], [32, 32])
act.update('y=ax')
eq('同じ式', show(16), 32)
act.update('y=bx')
eq('式を書き換えた', [show(16), show(32), show(16)], [16, 32, 16])
holdHeights()
show(40)
forgetHeights()
eq('ほかの行の式を書き換えた', show(16), 16)
act.destroy()
holdHeights()
eq('消した行には触らない', box.style.minHeight, '')
console.log('steadyHeight: OK')
