<script lang="ts">
  // テイラー展開の行の ⚙: 見せるもの（元の式・1 項・足した所まで・差）・項の選び方・収束する範囲・中心のつまみ。
  // 値は item.view に入れる。鍵と既定は core/src/expansion/view.rs と同じ。
  // どの欄もいつも同じ所に出し、使わないときは薄くするだけ（選んでもほかの欄の位置が動かない。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'
  import { isPowersRow, monomialName, monomials, pickDegree, pickShow, SHOWS, variableCount, writtenOrder } from './taylorTerms'

  let { item, onView, field }: ViewPanelProps = $props()

  const show = $derived(String(item.view?.tyshow ?? ''))
  const powers = $derived(isPowersRow(item))
  const count = $derived(variableCount(item))
  const most = $derived(Math.max(8, writtenOrder(item) ?? 0))
  const degree = $derived.by(() => {
    const v = Number(item.view?.tyk ?? writtenOrder(item) ?? 1)
    return Number.isFinite(v) ? v : 1
  })
  const picking = $derived(show === 'term')
  const bound = $derived(item.fieldExprs?.['view.tyk'] !== undefined)
  const word = $derived(powers ? '乗' : '次')
</script>

<label class="row">
  <span class="name">見せるもの</span>
  <select value={show} onchange={(e) => onView(pickShow(e.currentTarget.value, degree, item.view?.tyk))}>
    {#each SHOWS as [key, name] (key)}
      <option value={key}>{name}</option>
    {/each}
  </select>
</label>
<div class="row" class:off={!picking}>
  <span class="name">選ぶ項（{word}）</span>
  <input
    type="range"
    min="0"
    max={most}
    step="1"
    value={degree}
    disabled={!picking || bound}
    title={bound ? '欄に式を書いています（欄に数を書くと式が外れます）' : undefined}
    aria-label="選ぶ項の{word}数"
    oninput={(e) => onView(pickDegree(e.currentTarget.valueAsNumber))}
  />
  <EditableValue chars={4} value={degree} label="選ぶ項の{word}数（0 以上の整数）" disabled={!picking} onChange={(v) => v >= 0 && onView(pickDegree(Math.round(v)))} {...field('view.tyk')} />
</div>
<label class="row" class:off={!picking || count < 2}>
  <span class="name">混合項</span>
  <select value={String(item.view?.tymono ?? '')} disabled={!picking || count < 2} onchange={(e) => onView({ tymono: e.currentTarget.value || undefined })}>
    <option value="">{degree} {word}の全部</option>
    {#each count < 2 ? [] : monomials(Math.min(degree, 20), count) as m (m)}
      <option value={m}>{monomialName(m)}</option>
    {/each}
  </select>
</label>
<label class="row" class:off={!powers}>
  <span class="name">横の軸</span>
  <select value={String(item.view?.tyaxis ?? '')} disabled={!powers} onchange={(e) => onView({ tyaxis: e.currentTarget.value || undefined })}>
    <option value="">x</option>
    <option value="u">u = φ(x) − φ(a)</option>
  </select>
</label>
<label class="check">
  <input type="checkbox" checked={item.view?.tyrange === true} onchange={(e) => onView({ tyrange: e.currentTarget.checked || undefined })} />
  無限に足したときの、収束する範囲
</label>
<label class="check">
  <input type="checkbox" checked={item.view?.tycenter === true} onchange={(e) => onView({ tycenter: e.currentTarget.checked || undefined })} />
  中心を図の上でつかんで動かす
</label>
<p class="hint">足す項の数は、行の最後に書いた次数（スライダーにすると ▶ で増える）</p>

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 32px;
    font-size: 13px;
  }

  .name {
    flex: 0 0 7em;
  }

  .row input,
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }

  .hint {
    margin: 4px 0 0;
    font-size: 12px;
    opacity: 0.75;
  }

  .off {
    opacity: 0.5;
  }
</style>
