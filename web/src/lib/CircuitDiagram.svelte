<script lang="ts">
  // 2 段の回路図（計画 docs/plan-logic-circuits.md の BL5・BL6）。ゲートは MIL 記号（D9）。
  // 左に入力の縦線（否定の線は上に NOT）、1 段目のゲート、出力ごとの 2 段目のゲート。線は直角に曲げる。
  // 多出力では 1 段目のゲートを共有し、2 つ以上の出力が使う行に「共有」の印を付ける
  import { gateCounts, sharedRows, type Diagram, type GateType } from './circuit'

  let { diagram, names }: { diagram: Diagram; names: string[] } = $props()

  const BUS = 20
  const LEFT = 16
  const TOP = 46
  const GW = 40
  const ROW = 44

  const busX = (j: number) => LEFT + j * BUS
  const gateX = $derived(LEFT + diagram.lits.length * BUS + 30)
  const rowY = (i: number) => TOP + 20 + i * ROW
  const wires = $derived(diagram.outputs.reduce((s, o) => s + o.rows.length, 0))
  const secondX = $derived(gateX + GW + 30 + wires * 5)
  const shared = $derived(sharedRows(diagram))
  const counts = $derived(gateCounts(diagram))

  function gateH(inputs: number) {
    return Math.max(26, inputs * 11 + 6)
  }
  /** 出力ごとの 2 段目のゲートの位置（中心 y・高さ）。入力の行の真ん中に置き、前の出力と重ならないように下げる */
  const placed = $derived.by(() => {
    const out: { y: number; h: number }[] = []
    let bottom = -Infinity
    for (const o of diagram.outputs) {
      const ys = o.rows.map(rowY)
      const h = o.second ? Math.max(30, o.rows.length * 12 + 10) : 0
      let y = ys.length ? (Math.min(...ys) + Math.max(...ys)) / 2 : (out.at(-1)?.y ?? TOP) + ROW
      if (y - h / 2 < bottom + 14) y = bottom + 14 + h / 2
      bottom = y + h / 2
      out.push({ y, h })
    }
    return out
  })
  const height = $derived(Math.max(rowY(Math.max(diagram.rows.length, 1) - 1), ...placed.map((p) => p.y + p.h / 2)) + 30)
  const width = $derived(secondX + GW + 70)

  /** ゲートの形（左上 x, 中心 y, 高さ h） */
  function body(type: GateType, x: number, yc: number, h: number): string {
    const y0 = yc - h / 2
    const y1 = yc + h / 2
    if (type === 'AND' || type === 'NAND') return `M${x},${y0} H${x + GW - h / 2} A${h / 2},${h / 2} 0 0 1 ${x + GW - h / 2},${y1} H${x} Z`
    return `M${x},${y0} Q${x + GW * 0.6},${y0} ${x + GW},${yc} Q${x + GW * 0.6},${y1} ${x},${y1} Q${x + GW * 0.28},${yc} ${x},${y0} Z`
  }
  const bubble = (type: GateType | null) => type === 'NAND' || type === 'NOR'
  const inputY = (yc: number, h: number, count: number, i: number) => yc - h / 2 + ((i + 1) * h) / (count + 1)
  /** OR の左の曲線の上の x（入力の線の終わり） */
  function leftEdge(type: GateType, x: number, yc: number, h: number, y: number) {
    if (type === 'AND' || type === 'NAND') return x
    const t = (y - (yc - h / 2)) / h
    return x + GW * 0.28 * 2 * t * (1 - t)
  }
  /** 出力 j の入力 i の縦の線の x */
  function channel(j: number, i: number) {
    const before = diagram.outputs.slice(0, j).reduce((s, o) => s + o.rows.length, 0)
    return gateX + GW + 14 + (before + i) * 5
  }
</script>

<svg {width} {height} viewBox={`0 0 ${width} ${height}`} role="img" aria-label={`${diagram.outputs.map((o) => o.name).join(', ')} の回路図`}>
  <!-- 入力の縦線 -->
  {#each diagram.lits as l, j (j)}
    {@const x = busX(j)}
    <text {x} y="12" text-anchor="middle" class="name">{names[l.k]}</text>
    {#if l.pos}
      <line x1={x} y1="18" x2={x} y2={height - 10} class="wire" />
    {:else}
      <line x1={x} y1="16" x2={x} y2="20" class="wire" />
      <path d={`M${x - 6},20 L${x + 6},20 L${x},31 Z`} class="gate" />
      <circle cx={x} cy="34" r="3" class="gate" />
      <line x1={x} y1="37" x2={x} y2={height - 10} class="wire" />
    {/if}
  {/each}
  <!-- 行: 1 段目のゲートか、直接入る文字 -->
  {#each diagram.rows as row, i (i)}
    {@const yc = rowY(i)}
    {#if 'gate' in row}
      {@const g = diagram.first[row.gate]}
      {@const h = gateH(g.inputs.length)}
      {#each g.inputs as j, p (p)}
        {@const y = inputY(yc, h, g.inputs.length, p)}
        <line x1={busX(j)} y1={y} x2={leftEdge(g.type, gateX, yc, h, y)} y2={y} class="wire" />
        <circle cx={busX(j)} cy={y} r="2.2" class="dot" />
      {/each}
      <path d={body(g.type, gateX, yc, h)} class="gate" />
      {#if bubble(g.type)}<circle cx={gateX + GW + 3} cy={yc} r="3" class="gate" />{/if}
      <line x1={gateX + GW + (bubble(g.type) ? 6 : 0)} y1={yc} x2={gateX + GW + 8} y2={yc} class="wire" />
    {:else}
      <line x1={busX(row.lit)} y1={yc} x2={gateX + GW + 8} y2={yc} class="wire" />
      <circle cx={busX(row.lit)} cy={yc} r="2.2" class="dot" />
    {/if}
    {#if shared.includes(i)}<text x={gateX + GW / 2} y={yc - gateH(2) / 2 - 3} text-anchor="middle" class="shared">共有</text>{/if}
  {/each}
  <!-- 出力ごとの 2 段目 -->
  {#each diagram.outputs as o, j (j)}
    {@const pos = placed[j]}
    {#if o.constant !== null}
      <text x={secondX} y={pos.y + 4} class="name">{o.name} = {o.constant}</text>
    {:else if o.second}
      {@const st = o.second}
      {#each o.rows as r, i (i)}
        {@const yin = inputY(pos.y, pos.h, o.rows.length, i)}
        {@const xc = channel(j, i)}
        <path d={`M${gateX + GW + 8},${rowY(r)} H${xc} V${yin} H${leftEdge(st, secondX, pos.y, pos.h, yin)}`} class="wire" />
        {#if diagram.outputs.length > 1}<circle cx={xc} cy={rowY(r)} r="2" class="dot" />{/if}
      {/each}
      <path d={body(st, secondX, pos.y, pos.h)} class="gate" />
      {#if bubble(st)}<circle cx={secondX + GW + 3} cy={pos.y} r="3" class="gate" />{/if}
      <line x1={secondX + GW + (bubble(st) ? 6 : 0)} y1={pos.y} x2={secondX + GW + 26} y2={pos.y} class="wire" />
      <text x={secondX + GW + 30} y={pos.y + 4} class="name">{o.name}</text>
    {:else if o.rows.length === 1}
      {@const xc = channel(j, 0)}
      <path d={`M${gateX + GW + 8},${rowY(o.rows[0])} H${xc} V${pos.y} H${secondX + GW + 26}`} class="wire" />
      <text x={secondX + GW + 30} y={pos.y + 4} class="name">{o.name}</text>
    {/if}
  {/each}
</svg>
<p class="muted">
  ゲート: {Object.entries(counts.gates).map(([t, c]) => `${t} ${c}`).join('・') || 'なし'}{counts.not > 0 ? `・NOT ${counts.not}` : ''}（入力の数の合計 {counts.inputs}）
</p>

<style>
  svg {
    display: block;
    max-width: 100%;
    height: auto;
    font-size: 13px;
  }
  .wire {
    stroke: var(--text, #222);
    stroke-width: 1.3;
    fill: none;
  }
  .gate {
    fill: var(--panel, #fff);
    stroke: var(--text, #222);
    stroke-width: 1.6;
  }
  .dot {
    fill: var(--text, #222);
  }
  .name {
    fill: var(--text, #222);
    font-style: italic;
  }
  .shared {
    fill: #d35400;
    font-size: 10px;
  }
  .muted {
    margin: 0.2rem 0 0;
    color: var(--muted, #777);
  }
</style>
