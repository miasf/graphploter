<script lang="ts">
  // 掃き出しの手順の表（文書 37 の LN3）: 今の手の後の行列・基本行列・ここまでの積・det の倍率と、次の 1 手を自分で選ぶ欄、文字の値による場合の木。
  // 手の番号は、式の下の ▶ の棒（item.viewFrame）と同じ。表の幅は全部の手でいちばん長い成分に合わせるので、手を進めても何も動かない
  import { keptLook } from '../rowLooks.svelte'
  import { untrack } from 'svelte'
  import type { ViewPanelProps } from './panels'
  import { part } from './scene'
  import { cssOf, rgbOf, toneColor } from './sceneColors'
  import { circled, coefficient, gridAt, movesDone, treeLines, widths, withMove, type Elimination } from './elimination'

  let { item, onView, ask, onFrame }: ViewPanelProps = $props()

  const scene = $derived(!item.error && item.scene?.feature === 'elimination' ? item.scene : null)
  let table = $state<Elimination | null>(null)
  let turn = 0
  /** 手を選んだ直後: 計算し直した絵が届いたら、棒をこの手の後へ */
  let pending: number | null = null
  $effect(() => {
    const now = scene
    const mine = ++turn
    if (!now) {
      table = null
      return
    }
    if (pending !== null) {
      const n = pending
      pending = null
      untrack(() => go(n))
    }
    // 計算し直した絵のたびに、表も頼み直す（前の表は、届くまで残す）
    ask('elimination', '')
      .then((a) => {
        if (mine === turn) table = a.head as unknown as Elimination
      })
      .catch(() => {
        if (mine === turn) table = null
      })
  })

  const times = $derived(scene?.frames ? part(scene, scene.frames.times) : new Float32Array())
  const frame = $derived(Math.min(Math.max(times.length - 1, 0), item.viewFrame ?? scene?.frames?.start ?? 0))
  const k = $derived(table ? Math.min(table.moves.length, movesDone(times[frame] ?? 0)) : 0)
  const move = $derived(table && k > 0 ? table.moves[k - 1] : null)
  const grid = $derived(table ? gridAt(table, k) : [])
  const wide = $derived(table ? widths([table.start, ...table.moves.map((m) => m.grid)], table.cols) : [])
  const side = $derived(table ? widths([Array(table.rows ** 2).fill('0'), ...table.moves.flatMap((m) => [m.elementary, m.product])], table.rows) : [])
  const unit = $derived(table ? Array.from({ length: table.rows ** 2 }, (_, i) => (Math.floor(i / table!.rows) === i % table!.rows ? '1' : '0')) : [])
  /** 終わりの行列で、ピボットに印を付ける */
  const pivot = (i: number, j: number) => table !== null && k === table.moves.length && table.pivots[i] === j

  /** 棒を n 手の後のコマへ */
  function go(n: number) {
    const at = times.findIndex((t) => Math.abs(t - n) < 1e-4)
    if (at >= 0) onFrame?.(at)
  }

  // 次の 1 手: 行の番号を押すか、行をつかんでほかの行の上で放す
  let to = $state(1)
  let from = $state(0)
  let typed = $state<string | null>(null)
  let held = $state<number | null>(null)
  const rowsOk = $derived(table !== null && to < table.rows && from < table.rows && to !== from)
  const suggested = $derived(table && rowsOk ? ((v) => (v === '' || v === '0' ? '1' : v))((k > 0 ? table.moves[k - 1].clear : table.clear)[to][from]) : '1')
  const factor = $derived(typed ?? suggested)
  const c = $derived(coefficient(factor))
  const zero = $derived(c !== null && Number(c.split('/')[0]) === 0)

  function pick(code: string) {
    if (!table) return
    typed = null
    pending = k + 1
    onView({ elimops: withMove(table, k, code), elimat: k + 1 })
  }
  function choose(a: number, b: number) {
    if (a === b) return
    from = a
    to = b
    typed = null
  }
  function rowUnder(e: PointerEvent): number | null {
    const el = document.elementFromPoint(e.clientX, e.clientY)?.closest<HTMLElement>('[data-elim-row]')
    return el && el.closest('.elim')?.id === `elim-${item.id}` ? Number(el.dataset.elimRow) : null
  }
  function grab(e: PointerEvent, i: number) {
    held = i
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
  }
  function drop(e: PointerEvent) {
    const i = held
    held = null
    if (i === null) return
    const j = rowUnder(e)
    if (j !== null && j !== i) choose(i, j)
    // 動かさずに押しただけなら、足される行に選ぶ
    else if (j === i && i !== to) {
      if (i === from) from = to
      to = i
      typed = null
    }
  }

  const lines = $derived(table?.cases ? treeLines(table.cases) : [])
  /** 場合が多いときは、初めは少しだけ（今の場合は、いつも出す） */
  const FEW = 24
  const all = keptLook('elimination.all', false)
</script>

{#snippet matrix(cells: string[], cols: number, w: number[], bar: number | null, name: string, main: boolean)}
  <table class:main aria-label={name}>
    <tbody>
      {#each Array.from({ length: cells.length / cols }, (_, i) => i) as i (i)}
        <tr data-elim-row={main ? i : undefined} class:changed={main && move?.changed.includes(i)} class:over={main && held !== null && held !== i}>
          {#if main}
            <th>
              <button
                type="button"
                class="grip"
                class:to={!table!.split && i === to}
                class:from={!table!.split && i === from}
                style:color={cssOf(toneColor(i + 1, rgbOf(item.color)))}
                disabled={table!.split || table!.rows < 2}
                title="つかんで、ほかの行の上で放すと、次の手の相手に選べます"
                aria-label="{i + 1} 行目を、次の手で変える行に選ぶ"
                onpointerdown={(e) => grab(e, i)}
                onpointerup={drop}
                onpointercancel={() => (held = null)}
                onkeydown={(e) => {
                  if (e.key === 'Enter' || e.key === ' ') {
                    e.preventDefault()
                    choose(i === from ? to : from, i)
                  }
                }}>{circled(i)}</button
              >
            </th>
          {/if}
          {#each Array.from({ length: cols }, (_, j) => j) as j (j)}
            <td class:bar={bar === j} class:pivot={main && pivot(i, j)} class:zero={cells[i * cols + j] === '0'} style:min-width="calc({w[j]}ch + 13px)">{cells[i * cols + j]}</td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
{/snippet}

{#if scene && table}
  <div class="elim" id="elim-{item.id}">
    <div class="walk">
      <button type="button" disabled={k === 0} onclick={() => go(k - 1)}>◀ 戻す</button>
      <span class="count">{k} / {table.moves.length} 手</span>
      <button type="button" disabled={k >= table.moves.length} onclick={() => go(k + 1)}>次の手 ▶</button>
    </div>
    <div class="wide">
      {@render matrix(grid, table.cols, wide, table.lead < table.cols ? table.lead : null, `${k} 手の後の行列`, true)}
    </div>
    {#if table.moves.length > 0}
      <div class="pair wide">
        <figure>
          {@render matrix(move?.elementary ?? unit, table.rows, side, null, 'この手の基本行列', false)}
          <figcaption>この手の E</figcaption>
        </figure>
        <figure>
          {@render matrix(move?.product ?? unit, table.rows, side, null, 'ここまでの基本行列の積', false)}
          <figcaption>ここまでの積 E⋯E₁</figcaption>
        </figure>
      </div>
    {/if}
    {#if table.square}
      <p class="det"><span>det の倍率: この手 <b>{move?.factor ?? '1'}</b>、ここまで <b>{move?.total ?? '1'}</b></span><span>はじめの行列の det = {table.det ?? '—'}</span></p>
    {/if}

    {#if !table.split && table.rows > 1}
      <div class="own" role="group" aria-label="次の 1 手を自分で選ぶ">
        <div class="line">
          <select bind:value={to} aria-label="変える行" onchange={() => (typed = null)}>
            {#each Array.from({ length: table.rows }, (_, i) => i) as i (i)}<option value={i}>{circled(i)}</option>{/each}
          </select>
          <span>に</span>
          <select bind:value={from} aria-label="足す行" onchange={() => (typed = null)}>
            {#each Array.from({ length: table.rows }, (_, i) => i) as i (i)}<option value={i}>{circled(i)}</option>{/each}
          </select>
          <span>の</span>
          <input type="text" class:bad={c === null} value={factor} aria-label="何倍" autocomplete="off" oninput={(e) => (typed = e.currentTarget.value)} />
          <span>倍を</span>
          <button type="button" disabled={!rowsOk || c === null || zero} onclick={() => pick(`a${to},${from},${c}`)}>足す</button>
        </div>
        <div class="line">
          <button type="button" disabled={!rowsOk} onclick={() => pick(`s${to},${from}`)}>{circled(to)} と {circled(from)} を入れ替える</button>
          <button type="button" disabled={to >= table.rows || c === null || zero} onclick={() => pick(`m${to},${c}`)}>{circled(to)} だけを倍にする</button>
          <button type="button" disabled={table.own === 0} onclick={() => onView({ elimops: undefined, elimat: undefined })}>手を自動に戻す</button>
        </div>
      </div>
    {/if}

    {#if table.casesProblem}
      <p class="note">{table.casesProblem}</p>
    {:else if table.cases}
      <div class="cases">
        <p class="head">{table.cases.length > 1 ? '文字の値で場合が分かれます（文字は実数。印は今のスライダーの値）' : '文字の値で場合は分かれません'}</p>
        <ul>
          {#each lines as l, n (n)}
            {@const one = l.leaf === null ? null : table.cases[l.leaf]}
            {#if all.value || n < FEW || one?.now}
              <li style:padding-left="{12 * l.depth}px" class:now={one?.now} class:leaf={one !== null}>
                {#if one}
                  <span class="mark" aria-hidden="true">{one.now ? '▶' : ''}</span>
                  <span>{one.conditions.join('、') || 'いつも'}: rank {one.rank}{one.verdict ? `。${one.verdict}` : ''}</span>
                {:else}
                  <span class="ask">{l.ask} のとき</span>
                {/if}
              </li>
            {/if}
          {/each}
        </ul>
        {#if lines.length > FEW}
          <button type="button" onclick={() => (all.value = !all.value)}>{all.value ? '少しだけ出す' : `全部の場合を出す（${table.cases.length} 個）`}</button>
        {/if}
      </div>
    {/if}
  </div>
{/if}

<style>
  .elim {
    display: grid;
    gap: 6px;
    margin-top: 6px;
    font-size: 12px;
    min-width: 0;
  }
  .walk,
  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 4px 6px;
  }
  .count {
    min-width: 5.5em;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  button {
    min-height: 26px;
    padding: 2px 8px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg);
    color: inherit;
    font-size: 12px;
    cursor: pointer;
  }
  button:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .wide {
    overflow-x: auto;
    max-width: 100%;
  }
  .pair {
    display: flex;
    gap: 14px;
  }
  figure {
    margin: 0;
  }
  figcaption {
    color: var(--muted);
    text-align: center;
  }
  table {
    border-collapse: collapse;
    border-left: 1.5px solid currentcolor;
    border-right: 1.5px solid currentcolor;
    border-radius: 6px;
    font: 12px var(--mono);
  }
  table.main {
    border-left: 0;
    font-size: 13px;
  }
  td {
    padding: 2px 6px;
    text-align: right;
    white-space: nowrap;
  }
  th {
    padding: 0 6px 0 0;
    border-right: 1.5px solid currentcolor;
  }
  td.bar {
    border-left: 1px dashed currentcolor;
  }
  td.zero {
    color: var(--muted);
  }
  td.pivot {
    font-weight: 700;
    text-decoration: underline;
  }
  tr.changed {
    background: color-mix(in srgb, #fa7e19 18%, transparent);
  }
  tr.over {
    cursor: copy;
  }
  .grip {
    min-width: 28px;
    padding: 2px 4px;
    border-color: transparent;
    font-size: 15px;
    line-height: 1;
    cursor: grab;
    touch-action: none;
  }
  /* 次の手で変える行は実線、足す行は破線（字の色は、図の線・矢印の色） */
  .grip.from {
    border: 1px dashed currentcolor;
  }
  .grip.to {
    border: 1px solid currentcolor;
  }
  .own {
    display: grid;
    gap: 4px;
  }
  .own select,
  .own input {
    min-height: 26px;
    font-size: 13px;
  }
  .own input {
    width: 5em;
    text-align: right;
  }
  .own input.bad {
    outline: 1.5px solid #c74440;
  }
  p {
    margin: 0;
  }
  .det {
    display: grid;
    overflow-x: auto;
    white-space: nowrap;
  }
  .note,
  .head {
    color: var(--muted);
  }
  ul {
    margin: 2px 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    gap: 4px;
    overflow-wrap: anywhere;
  }
  li.now {
    font-weight: 700;
  }
  .mark {
    flex: none;
    width: 1em;
  }
  .ask {
    color: var(--muted);
  }
</style>
