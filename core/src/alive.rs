//! 計算が途中で止まった（WASM の trap・スタックあふれ）かどうかの印。
//!
//! 途中で止まった計算エンジンは、借りたままの RefCell・戻っていないスタックの位置を抱えていて、その後の頼みの答えを信じられない。
//! 計算担当（画面の Worker）は、頼みの前と後で [`stack_mark`] を見比べ、違っていれば自分を作り直してもらう（`web/src/lib/engineAlive.ts`）。

use wasm_bindgen::prelude::*;

/// 今のスタックの位置。どの頼みの間でもない所で呼べば、いつも同じ値になる。途中で止まった頼みがあると、その深さの分だけずれたままになる
#[wasm_bindgen]
pub fn stack_mark() -> u32 {
    let here = 0u8;
    std::hint::black_box(&here) as *const u8 as usize as u32
}
