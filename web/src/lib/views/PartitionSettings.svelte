<script lang="ts">
  // 分割 Δ の ⚙ の項目（文書 28 の 2.2）: 刻み方（書いたとおり・等分・等比・片寄せ・乱数）・区間の数 n・比・強さ・種・置く軸
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。鍵と既定の値は core/src/views/partition.rs と同じ。
  // 使えない項目は消さずに薄くする（刻み方を選び直しても、ほかの項目の位置が動かない。docs/ui-layout.md）
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  const kind = $derived(String(item.view?.split ?? ''))
  /** 今の区間の数（種類の文から。欄の薄い字に出す） */
  const now = $derived(/分割（(\d+) 個の区間/.exec(item.kind ?? '')?.[1] ?? '')
  const shown = (key: string) => String(item.view?.[key] ?? '')

  /** 数の欄: 空なら既定に戻す。条件に合わない数は入れず、前の値に戻す */
  function change(key: string, input: HTMLInputElement, ok: (v: number) => boolean, whole = false) {
    const text = input.value.trim()
    const v = whole ? Math.floor(Number(text)) : Number(text)
    if (text === '') onView({ [key]: undefined })
    else if (Number.isFinite(v) && ok(v)) onView({ [key]: v })
    input.value = shown(key)
  }
</script>

{#snippet number(key: string, label: string, usual: string, used: boolean, ok: (v: number) => boolean, whole = false)}
  <label class="row">
    <span class="name">{label}</span>
    <input type="text" inputmode="decimal" value={shown(key)} placeholder={usual} disabled={!used} onchange={(e) => change(key, e.currentTarget, ok, whole)} />
  </label>
{/snippet}

<label class="row">
  <span class="name">刻み方</span>
  <select value={kind} onchange={(e) => onView({ split: e.currentTarget.value || undefined })}>
    <option value="">書いたとおり（点はつかんで動かせる）</option>
    <option value="even">等分</option>
    <option value="geometric">等比（幅が同じ比で変わる）</option>
    <option value="lean">片寄せ（端の近くを細かく）</option>
    <option value="random">乱数</option>
  </select>
</label>
{@render number('n', '区間の数 n', now, kind !== '', (v) => v >= 1, true)}
{@render number('ratio', '隣の幅の比', '自動', kind === 'geometric', (v) => v > 0)}
{@render number('power', '片寄せの強さ', '2', kind === 'lean', (v) => v > 0)}
<div class="row">
  <span class="name">乱数の種</span>
  <button type="button" disabled={kind !== 'random'} onclick={() => onView({ seed: Number(item.view?.seed ?? 1) + 1 })}>引き直す</button>
</div>
<label class="row">
  <span class="name">置く軸</span>
  <select value={shown('axis')} onchange={(e) => onView({ axis: e.currentTarget.value || undefined })}>
    <option value="">自動（点が y_k なら縦）</option>
    <option value="x">横の軸</option>
    <option value="y">縦の軸（値を刻む）</option>
  </select>
</label>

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

  .row select,
  .row input {
    flex: 1 1 0;
    min-width: 0;
  }

  .row:has(:disabled) {
    opacity: 0.5;
  }
</style>
