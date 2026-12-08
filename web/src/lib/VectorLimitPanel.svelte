<script lang="ts">
  // 中身がベクトルの極限の結果（文書 2 docs/plan-analysis.md の X6。D13）。結論と、成分ごとの行（今の極限のパネルの行を成分の数だけ）。
  // 1 変数で 2〜3 成分なら、図の曲線 t ↦ F(t)（点線）の表示の切り替え。言葉は 2.3 の表だけを使う（vectorLimitText.ts）
  import type { VectorLimitResult } from './types'
  import { partText, vectorLimitHeadline } from './vectorLimitText'
  import { formatNumber } from './valueText'

  let {
    result,
    components = null,
    sourceHidden = false,
    onSource,
  }: {
    result: VectorLimitResult
    /** 成分ごとの式（数式の表示）。lim の後に組で書いていなければ null（F₁ などと出す） */
    components?: string[] | null
    sourceHidden?: boolean
    onSource?: (visible: boolean) => void
  } = $props()

  const number = (v: number) => (Number.isFinite(v) ? formatNumber(v) : v < 0 ? '−∞' : '+∞')
  const multi = $derived(result.vars.length > 1)
  /** lim の下の「t → 0⁺」「(x, y) → (0, 0)」 */
  const approach = $derived.by(() => {
    if (multi) return `(${result.vars.join(', ')}) → (${result.point.map(number).join(', ')})`
    const mark = Number.isFinite(result.point[0]) ? (result.side > 0 ? '⁺' : result.side < 0 ? '⁻' : '') : ''
    return `${result.vars[0]} → ${number(result.point[0])}${mark}`
  })
  const subscripts = ['₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉']
  const args = $derived(result.vars.join(', '))
  /** 図の曲線を描く行か（1 変数で 2〜3 成分） */
  const drawn = $derived(!multi && result.parts.length >= 2 && result.parts.length <= 3)
</script>

<div class="vector-limit" aria-label="ベクトルの極限の数値判定" aria-live="polite">
  <p class="headline" class:exists={result.failed < 0}>{vectorLimitHeadline(result)}</p>
  <dl>
    {#each result.parts as part, i (i)}
      <dt>
        {i + 1} つ目の成分
        <span class="formula">lim<sub>{approach}</sub></span>
        {#if components?.[i]}<span class="body">{@html components[i]}</span>{:else}<span class="formula">F{subscripts[i] ?? `_${i + 1}`}({args})</span>{/if}
      </dt>
      <dd class:named={i === result.failed}>
        {partText(result, part)}
        {#if part.state === 'finite' && !multi}<span class="state">収束</span>{/if}
        {#if part.detail}<span class="detail">{part.detail}</span>{/if}
      </dd>
    {/each}
  </dl>
  {#if drawn}
    <label class="legend">
      <input type="checkbox" checked={!sourceHidden} onchange={(e) => onSource?.(e.currentTarget.checked)} />
      <i class="key" aria-hidden="true"></i>
      元の曲線 {args} ↦ F({args})（近づく先の前後）
    </label>
  {/if}
  <p class="hint">数値判定（成分ごとに{multi ? '多変数の極限' : '極限'}）{drawn && result.failed < 0 ? '。白丸が極限の点' : ''}</p>
</div>

<style>
  .vector-limit {
    margin-top: 4px;
    font-size: 12px;
    display: grid;
    gap: 2px;
  }
  .vector-limit p {
    margin: 0;
  }
  .headline {
    font-weight: 600;
  }
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 8px;
    align-items: baseline;
  }
  dt {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: 4px;
    color: var(--muted);
  }
  dd {
    margin: 0;
    overflow-wrap: anywhere;
  }
  dd.named {
    font-weight: 600;
  }
  .formula {
    font-family: var(--mono);
    color: var(--text, inherit);
  }
  .body {
    font-family: initial;
    font-size: 14px;
    color: var(--text, inherit);
  }
  .state {
    margin-left: 4px;
    color: var(--muted);
  }
  .detail {
    display: block;
    font-weight: normal;
    color: var(--muted);
  }
  .legend {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .legend input {
    margin: 0;
  }
  .key {
    width: 16px;
    border-top: 2px dashed currentColor;
  }
  .hint {
    font-size: 11px;
    color: var(--muted);
  }
</style>
