<script lang="ts">
  // 状態図（計画 docs/plan-logic-circuits.md の SQ0）。状態を円に並べ、矢印に「入力/出力」（ミーリ）か入力（ムーア。出力は状態の円の中）。
  // 自分への矢印は外側の輪。行きと帰りがある 2 つの状態の矢印は、少し曲げて重ならないようにする
  import type { FsmTable } from './types'

  let { fsm }: { fsm: FsmTable } = $props()

  const R = 20
  const n = $derived(fsm.states.length)
  const radius = $derived(Math.max(70, n * 22))
  const cx = $derived(radius + 60)
  const cy = $derived(radius + 50)
  const pos = $derived(
    fsm.states.map((_, k) => {
      const a = -Math.PI / 2 + (2 * Math.PI * k) / Math.max(n, 1)
      return { x: cx + radius * Math.cos(a), y: cy + radius * Math.sin(a), a }
    }),
  )
  const plain = (l: string) => l.replace(/\\([A-Za-z]+)/g, '$1').replace(/[{}]/g, '').replace(/_(\w+)/, '$1')
  /** (始め, 終わり) ごとにまとめた矢印と札 */
  const edges = $derived.by(() => {
    const map = new Map<string, { s: number; t: number; labels: string[] }>()
    fsm.next.forEach((row, s) =>
      row.forEach((t, i) => {
        const key = `${s}-${t}`
        const label = fsm.moore ? fsm.inputs[i] : `${fsm.inputs[i]}/${fsm.out[s][i]}`
        const e = map.get(key) ?? { s, t, labels: [] }
        if (label) e.labels.push(label)
        map.set(key, e)
      }),
    )
    return [...map.values()]
  })
  const hasReverse = (s: number, t: number) => edges.some((e) => e.s === t && e.t === s)

  function path(s: number, t: number): { d: string; lx: number; ly: number } {
    const p = pos[s]
    const q = pos[t]
    if (s === t) {
      // 外向きの輪
      const ox = Math.cos(p.a)
      const oy = Math.sin(p.a)
      const bx = p.x + ox * R
      const by = p.y + oy * R
      const nx = -oy
      const ny = ox
      const x1 = bx + nx * 9
      const y1 = by + ny * 9
      const x2 = bx - nx * 9
      const y2 = by - ny * 9
      const c1x = x1 + ox * 42 + nx * 18
      const c1y = y1 + oy * 42 + ny * 18
      const c2x = x2 + ox * 42 - nx * 18
      const c2y = y2 + oy * 42 - ny * 18
      return { d: `M${x1},${y1} C${c1x},${c1y} ${c2x},${c2y} ${x2},${y2}`, lx: bx + ox * 44, ly: by + oy * 44 }
    }
    const dx = q.x - p.x
    const dy = q.y - p.y
    const len = Math.hypot(dx, dy) || 1
    const ux = dx / len
    const uy = dy / len
    const bend = hasReverse(s, t) ? 22 : 0
    const mx = (p.x + q.x) / 2 - uy * bend
    const my = (p.y + q.y) / 2 + ux * bend
    // 円の縁から縁へ
    const sx = p.x + ((mx - p.x) / Math.hypot(mx - p.x, my - p.y)) * R
    const sy = p.y + ((my - p.y) / Math.hypot(mx - p.x, my - p.y)) * R
    const ex = q.x + ((mx - q.x) / Math.hypot(mx - q.x, my - q.y)) * R
    const ey = q.y + ((my - q.y) / Math.hypot(mx - q.x, my - q.y)) * R
    return { d: `M${sx},${sy} Q${mx},${my} ${ex},${ey}`, lx: (sx + 2 * mx + ex) / 4 - uy * 8, ly: (sy + 2 * my + ey) / 4 + ux * 8 }
  }
</script>

<svg width={2 * cx} height={2 * cy - 20} viewBox={`0 0 ${2 * cx} ${2 * cy - 20}`} role="img" aria-label="状態図">
  <defs>
    <marker id="fsm-arrow" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse">
      <path d="M0,0 L10,5 L0,10 z" class="head" />
    </marker>
  </defs>
  {#each edges as e (e.s + '-' + e.t)}
    {@const g = path(e.s, e.t)}
    <path d={g.d} class="edge" marker-end="url(#fsm-arrow)" />
    {#if e.labels.length}<text x={g.lx} y={g.ly + 4} text-anchor="middle" class="label">{e.labels.join(', ')}</text>{/if}
  {/each}
  {#each fsm.states as s, k (k)}
    <circle cx={pos[k].x} cy={pos[k].y} r={R} class="node" class:start={k === 0} />
    <text x={pos[k].x} y={pos[k].y + (fsm.moore && fsm.out[k][0] ? 0 : 4)} text-anchor="middle" class="state">{plain(fsm.latex[k] ?? s)}</text>
    {#if fsm.moore && fsm.out[k][0]}<text x={pos[k].x} y={pos[k].y + 13} text-anchor="middle" class="label">{fsm.out[k][0]}</text>{/if}
  {/each}
</svg>

<style>
  svg {
    display: block;
    max-width: 100%;
    height: auto;
    font-size: 12px;
  }
  .edge {
    fill: none;
    stroke: var(--text, #222);
    stroke-width: 1.3;
  }
  .head {
    fill: var(--text, #222);
  }
  .node {
    fill: var(--panel, #fff);
    stroke: var(--text, #222);
    stroke-width: 1.6;
  }
  .node.start {
    stroke-width: 3;
  }
  .state {
    fill: var(--text, #222);
    font-style: italic;
  }
  .label {
    fill: var(--muted, #777);
  }
</style>
