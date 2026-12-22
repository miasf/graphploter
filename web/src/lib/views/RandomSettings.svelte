<script lang="ts">
  // 乱数の ⚙ の項目（文書 25 の FV1）: 標本の数・種の「引き直す」・束の幅・見せ方（密度・累積・上側・大きい順）・何本目か
  // 値は item.view に入れる（onView({ 鍵: 値 })。計算エンジンには「鍵=値」の行で届く）。出す行は features.ts が決める
  import type { ViewPanelProps } from './panels'

  let {}: ViewPanelProps = $props()
</script>
