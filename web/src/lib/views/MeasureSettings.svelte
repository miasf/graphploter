<script lang="ts">
  // 測度と、測度の積分の ⚙ の項目（文書 28 の RL2・RL5・RL7）: 値域の刻み方・見せ方
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  import type { ViewPanelProps } from './panels'

  let {}: ViewPanelProps = $props()
</script>
