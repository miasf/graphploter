<script lang="ts">
  // 格子の漸化式の ⚙ の項目（文書 25 の FV22）: 格子の大きさ・端の扱い（0・輪・写す）・段の数
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  import type { ViewPanelProps } from './panels'

  let {}: ViewPanelProps = $props()
</script>
