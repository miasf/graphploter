<script lang="ts">
  // 作用の ⚙ の項目（文書 25 の FV6）: 語の長さ（写像を続けて何回使うか）・色分け
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く。読む側は core/src/views/act.rs の length・color）。
  // 項目は、ほかの項目の値で出し入れしない（押した所の位置が動かないように。docs/ui-layout.md）
  import EditableValue from '../EditableValue.svelte'
  import type { ViewPanelProps } from './panels'

  let { item, onView, field }: ViewPanelProps = $props()

  /** 0 は自動（閉じるか、画面が埋まるか、十分に多くなるまで） */
  const length = $derived(Math.max(0, Math.round(Number(item.view?.length ?? 0)) || 0))
  const setLength = (v: number) => onView({ length: v >= 1 ? Math.round(v) : undefined })
</script>

<div class="sliders">
  <span class="label">語の長さ</span>
  <input
    type="range"
    min="0"
    max="30"
    step="1"
    value={length}
    aria-label="語の長さ（0 は自動）"
    disabled={field('view.length').expr !== undefined}
    oninput={(e) => setLength(e.currentTarget.valueAsNumber)}
  />
  <span class="value"><EditableValue chars={5} value={length} label="語の長さ（0 は自動）" onChange={setLength} {...field('view.length')} /></span>
</div>
<div class="sliders">
  <span class="label">色</span>
  <select value={String(item.view?.color ?? '')} aria-label="写しの色" onchange={(e) => onView({ color: e.currentTarget.value || undefined })}>
    <option value="">語の長さごと</option>
    <option value="last">最後に使った写像ごと</option>
    <option value="flip">裏返っているか</option>
    <option value="none">1 色</option>
  </select>
</div>
<p class="hint">語の長さは、写像か逆を続けて使う回数です。0 は自動（閉じるか、画面が埋まるか、十分に多くなるまで）。数の欄には 30 より大きい数も書けます。</p>
