<script lang="ts">
  // 2 段の回路図（計画 docs/plan-logic-circuits.md の BL5）。ゲートは MIL 記号（D9）。
  // 左に入力の縦線（否定の線は上に NOT）、1 段目のゲート、2 段目のゲート、出力。線は直角に曲げる
  import { gateCounts, type GateType, type Netlist } from './circuit'

  let { net, names, output }: { net: Netlist; names: string[]; output: string } = $props()

  const BUS = 20
  const LEFT = 16
  const TOP = 46
  const GW = 40
  const ROW = 44

  const busX = (j: number) => LEFT + j * BUS
  const gateX = $derived(LEFT + net.lits.length * BUS + 30)
  /** 行（1 段目のゲートか、2 段目へ直接入る文字）の数 */
  const rows = $derived(net.first.length + net.direct.length)
  const rowY = (i: number) => TOP + 20 + i * ROW
  const secondX = $derived(gateX + GW + 30 + rows * 6)
  const secondY = $derived(rows > 0 ? (rowY(0) + rowY(rows - 1)) / 2 : TOP + 20)
  const secondH = $derived(Math.max(30, rows * 12 + 10))
  const height = $derived(rowY(Math.max(rows, 1) - 1) + 40)
  const width = $derived(secondX + GW + 60)
  const counts = $derived(gateCounts(net))

  function gateH(inputs: number) {
    return Math.max(26, inputs * 11 + 6)
  }
  /** ゲートの形（左上 x, 中心 y, 高さ h）。NAND・NOR は出力に丸 */
  function body(type: GateType, x: number, yc: number, h: number): string {
    const y0 = yc - h / 2
    const y1 = yc + h / 2
    if (type === 'AND' || type === 'NAND') return `M${x},${y0} H${x + GW - h / 2} A${h / 2},${h / 2} 0 0 1 ${x + GW - h / 2},${y1} H${x} Z`
    return `M${x},${y0} Q${x + GW * 0.6},${y0} ${x + GW},${yc} Q${x + GW * 0.6},${y1} ${x},${y1} Q${x + GW * 0.28},${yc} ${x},${y0} Z`
  }
  const bubble = (type: GateType | null) => type === 'NAND' || type === 'NOR'
  /** ゲートの入力の y（h の中に等間隔） */
  const inputY = (yc: number, h: number, count: number, i: number) => yc - h / 2 + ((i + 1) * h) / (count + 1)
  /** OR の左の曲線の上の x（入力の線の終わり） */
  const leftEdge = (type: GateType, x: number, yc: number, h: number, y: number) => {
    if (type === 'AND' || type === 'NAND') return x
    const t = (y - (yc - h / 2)) / h
    return x + GW * 0.28 * 2 * t * (1 - t)
  }
</script>

{#if net.constant !== null}
  <p class="muted">{output} = {net.constant}（定数なのでゲートは要りません）</p>
{:else}
  <svg {width} {height} viewBox={`0 0 ${width} ${height}`} role="img" aria-label={`${output} の 2 段の回路図`}>
    <!-- 入力の縦線 -->
    {#each net.lits as l, j (j)}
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
    <!-- 1 段目のゲート -->
    {#each net.first as g, i (i)}
      {@const yc = rowY(i)}
      {@const h = gateH(g.inputs.length)}
      {#each g.inputs as j, p (p)}
        {@const y = inputY(yc, h, g.inputs.length, p)}
        <line x1={busX(j)} y1={y} x2={leftEdge(g.type, gateX, yc, h, y)} y2={y} class="wire" />
        <circle cx={busX(j)} cy={y} r="2.2" class="dot" />
      {/each}
      <path d={body(g.type, gateX, yc, h)} class="gate" />
      {#if bubble(g.type)}<circle cx={gateX + GW + 3} cy={yc} r="3" class="gate" />{/if}
    {/each}
    <!-- 2 段目へ直接入る文字 -->
    {#each net.direct as j, i (i)}
      {@const y = rowY(net.first.length + i)}
      <line x1={busX(j)} y1={y} x2={gateX + GW + 6} y2={y} class="wire" />
      <circle cx={busX(j)} cy={y} r="2.2" class="dot" />
    {/each}
    {#if net.second}
      {@const st = net.second}
      <!-- 行の出力から 2 段目の入力へ（直角に曲げる） -->
      {#each Array.from({ length: rows }, (_, i) => i) as i (i)}
        {@const y = rowY(i)}
        {@const yin = inputY(secondY, secondH, rows, i)}
        {@const xc = gateX + GW + 12 + (i < rows / 2 ? i : rows - 1 - i) * 6}
        <path d={`M${gateX + GW + 6},${y} H${xc} V${yin} H${leftEdge(st, secondX, secondY, secondH, yin)}`} class="wire" fill="none" />
      {/each}
      <path d={body(st, secondX, secondY, secondH)} class="gate" />
      {#if bubble(st)}<circle cx={secondX + GW + 3} cy={secondY} r="3" class="gate" />{/if}
      <line x1={secondX + GW + (bubble(st) ? 6 : 0)} y1={secondY} x2={secondX + GW + 26} y2={secondY} class="wire" />
      <text x={secondX + GW + 30} y={secondY + 4} class="name">{output}</text>
    {:else}
      <line x1={gateX + GW + 6} y1={rowY(0)} x2={gateX + GW + 26} y2={rowY(0)} class="wire" />
      <text x={gateX + GW + 30} y={rowY(0) + 4} class="name">{output}</text>
    {/if}
  </svg>
  <p class="muted">
    ゲート: {Object.entries(counts.gates).map(([t, c]) => `${t} ${c}`).join('・')}{counts.not > 0 ? `・NOT ${counts.not}` : ''}（入力の数の合計 {counts.inputs}）
  </p>
{/if}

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
  .muted {
    margin: 0.2rem 0 0;
    color: var(--muted, #777);
  }
</style>
