# 例題の表の出典とライセンス

`*.tsv` は `tools/exact/cases.py` が作る（手で直さない）。答えは SymPy 1.13.3 と mpmath で 30 桁まで確かめてある
（不定積分は、答えを微分して中身と 3 点で一致することを確かめる。「存在しない」の行は確かめない）。

| 出典 | 意味 | ライセンス |
|---|---|---|
| 自作 | この表のために作った問題（教科書によくある型の数を変えたものを含む） | このリポジトリと同じ |
| Rubi（Stewart） | 不定積分の例題。Rubi の `MathematicaSyntaxTestSuite` の `0 Independent test suites/Stewart Problems.m`（James Stewart, Calculus (1987) の問題を Rubi が集めたもの）から、教養の範囲（初等関数で答えが書けるもの）を抜き出した。問題の式は写し、答えの形は教科書の形（文書 7 の D5）に書き直した。`sech` の行と、5 乗根の和の 2 問は除いた | MIT（下） |

外から写した行を足すときは、出典の列にその名前を書き、下にライセンスの文を残す。

- SymPy のテスト（`sympy/*/tests/`）: BSD-3（Copyright (c) 2006-2023 SymPy Development Team）
- Rubi の `MathematicaSyntaxTestSuite`: MIT（https://github.com/RuleBasedIntegration/MathematicaSyntaxTestSuite）

  ```text
  MIT License

  Copyright (c) 2018 Rule-based Integration

  Permission is hereby granted, free of charge, to any person obtaining a copy
  of this software and associated documentation files (the "Software"), to deal
  in the Software without restriction, including without limitation the rights
  to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
  copies of the Software, and to permit persons to whom the Software is
  furnished to do so, subject to the following conditions:

  The above copyright notice and this permission notice shall be included in all
  copies or substantial portions of the Software.

  THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
  IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
  FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
  AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
  LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
  OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
  SOFTWARE.
  ```
