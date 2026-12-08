<script lang="ts">
  // → の左が式の極限の結果（文書 2 docs/plan-analysis.md の X5。D12）。結論と、行き先（g(x) = a の解）ごとの行。
  // 1 変数なら、図の元の関数（点線）の表示の切り替え。言葉は 2.3 の表だけを使う（preimageLimitText.ts）
  import type { PreimageLimitResult } from './types'
  import { branchText, preimageLimitHeadline, preimageTargetText } from './preimageLimitText'

  let {
    result,
    body = null,
    sourceHidden = false,
    onSource,
  }: {
    result: PreimageLimitResult
    /** lim の後の式（数式の表示）。読めなければ null */
    body?: string | null
    sourceHidden?: boolean
    onSource?: (visible: boolean) => void
  } = $props()

  const multi = $derived(result.vars.length > 1)
  /** 根拠の行き先（違う値・振動）の番号 */
  const named = $derived(new Set([result.a, result.b].filter((k) => k >= 0)))
</script>

<div class="preimage-limit" aria-label="→ の左が式の極限の数値判定" aria-live="polite">
  <p class="headline" class:exists={!result.reason}>{preimageLimitHeadline(result)}</p>
  <p class="caption">→ の左の式が {preimageTargetText(result)} に近づく近づき方（行き先）ごとの極限</p>
  <dl>
    {#each result.branches as branch, i (i)}
      <dt><span class="formula">{branch.text}</span></dt>
      <dd class:named={named.has(i)}>
        {branchText(result, branch)}
        {#if branch.detail}<span class="detail">{branch.detail}</span>{/if}
      </dd>
    {/each}
  </dl>
  {#if result.truncated}<p class="note">{result.truncated}</p>{/if}
  {#if !multi}
    <label class="legend">
      <input type="checkbox" checked={!sourceHidden} onchange={(e) => onSource?.(e.currentTarget.checked)} />
      <i class="key" aria-hidden="true"></i>
      元の関数
      {#if body}<span class="body">{@html body}</span>{/if}
    </label>
  {/if}
  <p class="hint">数値判定（行き先ごとに{multi ? '多変数の極限' : '極限'}）。白丸が{multi ? '行き先の点' : '行き先での極限の点'}</p>
</div>

<style>
  .preimage-limit {
    margin-top: 4px;
    font-size: 12px;
    display: grid;
    gap: 2px;
  }
  .preimage-limit p {
    margin: 0;
  }
  .headline {
    font-weight: 600;
  }
  .caption,
  .note {
    color: var(--muted);
  }
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 2px 8px;
    align-items: baseline;
  }
  dt {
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
