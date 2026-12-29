<script lang="ts">
  // 押した点の札の中の、段ごとの像と倍率の表（中身は ndStages.ts）。行の数は次元だけで決まり、点を選び直しても高さが変わらない
  import type { StageLine } from './ndStages'

  interface Props {
    lines: StageLine[]
    /** 重なっている点の名前。2 つ以上なら、見る点を選べる */
    labels: string[]
    now: number
    onChoose: (k: number) => void
  }
  let { lines, labels, now, onChoose }: Props = $props()
</script>

<div class="nd-stages" role="group" aria-label="画面に写るまでの段ごとの座標と倍率">
  <div class="head">
    <span>写るまでの座標</span>
    {#if labels.length > 1}
      <select aria-label="段ごとの像を見る点" value={now} onchange={(e) => onChoose(Number(e.currentTarget.value))}>
        {#each labels as l, k (k)}<option value={k}>{l}</option>{/each}
      </select>
    {/if}
  </div>
  <dl>
    {#each lines as l, k (k)}
      <dt>{l.head}</dt>
      <dd><b title={l.text}>{l.text}</b><small title={l.more}>{l.more}</small></dd>
    {/each}
  </dl>
</div>

<style>
  .nd-stages { margin-top: 4px; padding-top: 4px; border-top: 1px solid var(--border); font: 12px/1.35 system-ui, sans-serif }
  .head { display: flex; align-items: center; gap: 8px; min-height: 32px; font-weight: 600 }
  select { flex: 1; min-width: 0; height: 30px; font: inherit; font-weight: 400; color: var(--text); background: var(--panel); border: 1px solid var(--border-strong); border-radius: 6px }
  dl { display: grid; grid-template-columns: 92px minmax(0, 1fr); gap: 2px 8px; max-height: 236px; margin: 0; overflow-y: auto }
  /* 狭い画面では、上の欄と下のシートの間に札が収まる高さにして、中を流す */
  @media (max-width: 500px) { dl { max-height: 130px } }
  dt { color: var(--muted) }
  dd { margin: 0; min-width: 0; font-variant-numeric: tabular-nums }
  b, small { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis }
  b { font-weight: 600 }
  small { min-height: 1.35em; color: var(--muted); font-size: 11px }
</style>
