// キーの名前の吹き出し（mathSetup.ts の setupKeyTips）の、文と置き場所。
// 長押しで候補の欄が出ている間は、候補を 1 つも隠さない（2026-12-25: 幅の狭い画面で「横」に置いた吹き出しが、候補の上に重なっていた）

export type Box = { left: number; top: number; right: number; bottom: number }

/** 候補の欄が見えている間の短い文: 「長押しで …」の一覧を省く（候補そのものが見えているので） */
export function shortTip(name: string): string {
  const at = name.indexOf('長押しで')
  if (at < 0) return name
  const head = name.slice(0, at).replace(/[\s。、（(・]+$/u, '')
  if (!head) return name
  // 省いた所に閉じ括弧があったら、閉じておく
  const open = [...head].reduce((n, c) => n + (c === '（' ? 1 : c === '）' ? -1 : 0), 0)
  return head + '）'.repeat(Math.max(open, 0))
}

const GAP = 6
const EDGE = 4

const clamp = (x: number, lo: number, hi: number) => Math.max(lo, Math.min(x, hi))

/**
 * 大きさ w × h の吹き出しの左上。`panel` は候補の欄（出ていなければ null）、`key` は押したキー、`view` は画面の大きさ。
 * 候補の欄があれば、その上 → キーの下 → 欄の横 の順で、欄に重ならず画面に収まる所。どこにも無ければ null（出さない）
 */
export function placeTip(w: number, h: number, key: Box, panel: Box | null, view: { width: number; height: number }): { left: number; top: number } | null {
  const across = (b: Box) => clamp((b.left + b.right) / 2 - w / 2, EDGE, Math.max(EDGE, view.width - w - EDGE))
  if (!panel) return { left: across(key), top: Math.max(key.top - h - GAP, EDGE) }
  const middle = clamp((panel.top + panel.bottom) / 2 - h / 2, EDGE, Math.max(EDGE, view.height - h - EDGE))
  const spots = [
    { left: across(panel), top: panel.top - h - GAP },
    { left: across(key), top: Math.max(key.bottom, panel.bottom) + GAP },
    { left: panel.right + GAP, top: middle },
    { left: panel.left - w - GAP, top: middle },
  ]
  return spots.find((s) => s.left >= EDGE && s.top >= EDGE && s.left + w <= view.width - EDGE && s.top + h <= view.height - EDGE) ?? null
}
