# 例題の表の出典とライセンス

`*.tsv` は `tools/exact/cases.py` が作る（手で直さない）。答えは SymPy 1.13.3 と mpmath で 30 桁まで確かめてある
（不定積分は、答えを微分して中身と 3 点で一致することを確かめる。微分方程式は、答えを方程式に入れて 0 になることを
定数と点の値の組で確かめる。ラプラス変換は、$\int_0^\infty e^{-st}f(t)\,dt$ を mpmath の数値積分で 3 つの $s$ について計算し、
答えと相対 $10^{-15}$ で比べる。ベクトル解析（重積分・線積分・面積分）は、範囲を手で累次積分の端に直し、曲線・曲面を媒介変数の形に直して SymPy で積分した値と比べる。「存在しない」の行は確かめない）。

| 出典 | 意味 | ライセンス |
|---|---|---|
| 自作 | この表のために作った問題（教科書によくある型の数を変えたものを含む） | このリポジトリと同じ |
| Rubi（Stewart） | 不定積分の例題。Rubi の `MathematicaSyntaxTestSuite` の `0 Independent test suites/Stewart Problems.m`（James Stewart, Calculus (1987) の問題を Rubi が集めたもの）から、教養の範囲（初等関数で答えが書けるもの）を抜き出した。問題の式は写し、答えの形は教科書の形（文書 7 の D5）に書き直した。`sech` の行と、5 乗根の和の 2 問は除いた | MIT（下） |
| SymPy（ode） | 1 階の微分方程式の例題（文書 8 の OD0）。SymPy の `sympy/solvers/ode/tests/test_single.py`（変数分離形・1 階線形・ベルヌーイ形・同次形・完全微分形の例）から、初等関数で解が書けるものを選んだ。方程式は写し（$y'$ について解いた形や移項した形に書き換えたものを含む）、答えの形は教科書の形（積分定数 $C_1$ を和の最後に・失う解を添える）に書き直した | BSD-3（下） |

| SymPy（ode 2 階以上） | 2 階以上の線形の微分方程式の例題（文書 8 の OD1）。SymPy の `sympy/solvers/ode/tests/test_single.py` の定数係数の同次・未定係数法・定数変化法・オイラー型の例から、2〜4 階で根を根号で書けるものを選んだ。方程式は写し（`f(x)` を `y` に、移項した形に書き換えたものを含む）、答えの形は厳密値の道の形（同次解を特性方程式の根の順に並べ、特殊解を後ろに）に書き直した | BSD-3（下） |
| SymPy（連立） | 連立の定数係数の線形の微分方程式の例題（文書 8 の OD1）。SymPy の `sympy/solvers/ode/tests/test_systems.py` の `test_sysode_linear_neq_order1_type1` などの例から選んだ。方程式は写し（`x(t)` を `x` に）、答えの形は厳密値の道の形に書き直した | BSD-3（下） |

外から写した行を足すときは、出典の列にその名前を書き、下にライセンスの文を残す。

- SymPy のテスト（`sympy/*/tests/`）: BSD-3（Copyright (c) 2006-2023 SymPy Development Team）

  ```text
  Copyright (c) 2006-2023 SymPy Development Team

  All rights reserved.

  Redistribution and use in source and binary forms, with or without
  modification, are permitted provided that the following conditions are met:

    a. Redistributions of source code must retain the above copyright notice,
       this list of conditions and the following disclaimer.
    b. Redistributions in binary form must reproduce the above copyright
       notice, this list of conditions and the following disclaimer in the
       documentation and/or other materials provided with the distribution.
    c. Neither the name of SymPy nor the names of its contributors
       may be used to endorse or promote products derived from this software
       without specific prior written permission.


  THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
  AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
  IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
  ARE DISCLAIMED. IN NO EVENT SHALL THE REGENTS OR CONTRIBUTORS BE LIABLE FOR
  ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
  DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
  SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER
  CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
  LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
  OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH
  DAMAGE.
  ```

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
