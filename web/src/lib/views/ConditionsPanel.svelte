<script lang="ts">
  // 同値な条件の表（文書 37 の LN8）: 可逆と同値な 8 つの条件を並べ、行列を動かすと同時に切り替わる。
  // どの行も高さは決まっていて、根拠の長い文は横に送る。だから行列を動かしても、下の行の位置は変わらない（docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'
  import { counted, MARKS, switched, type Condition, type Conditions } from './conditions'

  let { item, ask }: ViewPanelProps = $props()

  const scene = $derived(!item.error && item.scene?.feature === 'conditions' ? item.scene : null)
  /** 真偽だけの行（A⁻¹ ∈ ℤ²ˣ²）には、表が無い */
  const tabled = $derived(scene !== null && !/^(?:成り立[つた]|決められ)[^:]*$/.test(item.kind ?? ''))
  let table = $state<Conditions | null>(null)
  let lit = $state<string[]>([])
  let turn = 0
  $effect(() => {
    const now = tabled ? scene : null
    const mine = ++turn
    if (!now) {
      table = null
      return
    }
    // 計算し直した絵のたびに、表も頼み直す（前の表は、届くまで残す）
    ask('conditions', '')
      .then((a) => {
        if (mine !== turn) return
        const next = a.head as unknown as Conditions
        const changed = switched(table, next)
        if (changed.length > 0) lit = changed
        table = next
      })
      .catch(() => {
        if (mine === turn) table = null
      })
  })
</script>

{#snippet line(l: Condition)}
  <tr class={l.truth} class:lit={lit.includes(l.key)}>
    <td class="mark"><span aria-hidden="true">{MARKS[l.truth].mark}</span><span class="read">{MARKS[l.truth].ja}</span></td>
    <td class="text">
      <div class="what">{l.what}</div>
      <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
      <div class="why" title={l.why} tabindex="0" role="note">{l.why}</div>
    </td>
  </tr>
{/snippet}

{#if table}
  <div class="conditions">
    <p class="head">{table.rows === table.cols ? '可逆と同値な条件' : '長方形では、可逆の条件が分かれる'}<span>{counted(table)}</span></p>
    <table aria-label="{table.label} の、可逆と同値な条件">
      <tbody>
        {#each table.lines as l (l.key)}{@render line(l)}{/each}
      </tbody>
    </table>
    <p class="apart">{table.apart}</p>
    <p class="head">整数の行列では</p>
    <table aria-label="{table.label} の、整数の行列の条件">
      <tbody>
        {#each table.whole as l (l.key)}{@render line(l)}{/each}
      </tbody>
    </table>
    <p class="apart fixed">成分が整数なら、逆行列も整数になるのは det が 1 か −1 のときだけ</p>
  </div>
{/if}

<style>
  .conditions {
    display: grid;
    gap: 4px;
    margin-top: 6px;
    font-size: 12px;
    min-width: 0;
  }
  p {
    margin: 0;
  }
  .head {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 0 8px;
    font-weight: 600;
  }
  .head span {
    font-weight: 400;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  /* 長方形・正方形のどちらの文でも、2 行ぶんの高さを空けておく */
  .apart {
    min-height: calc(2 * 1.45em);
    line-height: 1.45;
    color: var(--muted);
  }
  .apart.fixed {
    min-height: 0;
  }
  table {
    width: 100%;
    table-layout: fixed;
    border-collapse: collapse;
  }
  tr {
    border-top: 1px solid var(--border);
  }
  td {
    padding: 2px 4px;
    vertical-align: middle;
  }
  td.mark {
    width: 24px;
    text-align: center;
    font-size: 15px;
    font-weight: 700;
  }
  .yes .mark {
    color: #2d7d46;
  }
  .no .mark {
    color: #c74440;
  }
  .unsure .mark,
  .absent .mark {
    color: var(--muted);
  }
  .absent .what {
    color: var(--muted);
  }
  .lit {
    background: color-mix(in srgb, #fa7e19 14%, transparent);
  }
  .what,
  .why {
    height: 1.5em;
    line-height: 1.5em;
    white-space: nowrap;
  }
  .what {
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .why {
    overflow-x: auto;
    scrollbar-width: none;
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .why::-webkit-scrollbar {
    display: none;
  }
  .read {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
  }
</style>
