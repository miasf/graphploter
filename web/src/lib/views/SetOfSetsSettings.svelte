<script lang="ts">
  // 集合の集合の行の ⚙ の項目（文書 31 の LF7）: 見せ方（ふつうの図・包含の図・∈ の図 3 つ）・札の書き方・押した点を戻す。
  // 値は item.view に入れる（onView({ 鍵: 値 })。読む側は core/src/views/set_of_sets/universe.rs の view・digits・picked）
  import type { ViewPanelProps } from './panels'

  let { item, onView }: ViewPanelProps = $props()

  /** 図のある行（集合の集合・冪集合・ω）か。真偽の行には項目が無い */
  const drawn = $derived(/(?:^|（)(?:集合の集合|冪集合|フォン・ノイマンの自然数の集合)/.test(item.kind ?? ''))
  const draw = $derived(String(item.view?.draw ?? ''))
  /** ∈ の図でないか（札の書き方と、押した点の光は、∈ の図だけ） */
  const plain = $derived(draw === '' || draw === 'order')
  const picked = $derived(item.view?.pick !== undefined)
</script>

{#if drawn}
  <label class="row">
    <span class="name">図</span>
    <!-- 見せ方が変わると点の番号も変わるので、押した点は戻す -->
    <select value={draw} aria-label="集合の集合の図" onchange={(e) => onView({ draw: e.currentTarget.value || undefined, pick: undefined })}>
      <option value="">自動（V の元の組なら頂点と辺、ほかは ⊆）</option>
      <option value="order">⊆ で結ぶ（元どうしの包含）</option>
      <option value="in">∈ で結ぶ（元だけの小さい世界）</option>
      <option value="nest">∈ で結ぶ（この集合の中身を底まで）</option>
      <option value="tree">括弧の入れ子のままの木</option>
    </select>
  </label>
  <!-- ∈ の図でないときも場所を空けておく（選び直しても、下の項目が動かないように） -->
  <label class="row">
    <span class="name">札</span>
    <select value={String(item.view?.names ?? '')} aria-label="集合の札" disabled={plain} onchange={(e) => onView({ names: e.currentTarget.value || undefined })}>
      <option value="">0, 1, 2 に見えるものは数</option>
      <option value="braces">∅ と括弧だけ</option>
    </select>
  </label>
  <div class="row">
    <span class="name">押した点</span>
    <button type="button" disabled={plain || !picked} onclick={() => onView({ pick: undefined })}>光を消す</button>
  </div>
  <p class="hint">∈ の図の点を押すと、その集合の元（下）と、それを元に持つ集合（上）が光ります。</p>
{/if}

<style>
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .name {
    flex: 0 0 auto;
    min-width: 6em;
  }
  .row select {
    flex: 1 1 0;
    min-width: 0;
  }
</style>
