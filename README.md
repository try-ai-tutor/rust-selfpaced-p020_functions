# p020_functions — declaring functions, typed params, and return types<br>함수 선언, 타입이 지정된 매개변수, 그리고 반환 타입

A self-paced Rust exercise. Make your own copy, write the code, push, and
GitHub checks it for you. No sign-up and no class roster needed.

스스로 진도를 정해 푸는 Rust 연습 문제입니다. 자신의 사본을 만들고, 코드를
작성하고, 푸시하면 GitHub이 자동으로 확인해 줍니다. 가입이나 수강 명단은
필요 없습니다.

## Start<br>시작하기

1. Click **Use this template** → **Create a new repository**. Make it
   **Public** (in a public repository the checks cost you nothing).
2. Edit `src/lib.rs` in the browser (pencil icon), or clone your new repository to your
   computer, or open it in a Codespace.

<br>

1. **Use this template** → **Create a new repository**를 누르세요.
   **Public**으로 만드세요 (공개 저장소에서는 자동 확인에 비용이 들지 않습니다).
2. 웹 화면에서 `src/lib.rs`를 편집하거나(연필 아이콘), 새 저장소를 컴퓨터로 clone하거나,
   Codespace에서 여세요.

## The task<br>과제

Open `src/lib.rs` and complete two functions:

`src/lib.rs` 파일을 열고 두 함수를 완성하세요.

```rust
pub fn is_even(num: i64) -> bool {
    todo!("return whether num is even")
}

pub fn sale_price(price: i64) -> i64 {
    todo!("subtract 10 when is_even(price), otherwise subtract 3")
}
```

1. Implement `is_even`: return `true` when `num` is even, `false` otherwise
   (hint: `num % 2 == 0`).
2. Implement `sale_price`: this store has a sale — if the price is even you
   get **10** Rustbucks off, if it is odd you get **3** Rustbucks off. Decide
   even-vs-odd by **calling `is_even`** rather than recomputing `% 2`.

<br>

1. `is_even`을 구현하세요. `num`이 짝수이면 `true`를, 그렇지 않으면 `false`를
   반환합니다 (힌트: `num % 2 == 0`).
2. `sale_price`를 구현하세요. 이 가게는 할인 중입니다. 가격이 짝수이면 **10**
   Rustbucks를 깎아 주고, 홀수이면 **3** Rustbucks를 깎아 줍니다. 짝수인지
   홀수인지는 `% 2`를 다시 계산하지 말고 **`is_even`을 호출**해서 판단하세요.

**Examples**<br>**예시**

- `sale_price(24) == 14`
- `sale_price(51) == 48`
- `sale_price(0) == -10`

## Check your work<br>확인하기

On your computer, run (this needs Rust: <https://rustup.rs>):

컴퓨터에서 다음을 실행하세요 (Rust가 필요합니다: <https://rustup.rs>).

```bash
cargo test
```

The tests are in `tests/test_functions.rs`. They are the **same tests** GitHub
runs, so you can read them to see exactly what is expected. Please don't edit
them — change `src/lib.rs` until they pass.

테스트는 `tests/test_functions.rs`에 있습니다. GitHub이 실행하는 것과 **같은
테스트**이므로, 무엇을 기대하는지 직접 읽어 볼 수 있습니다. 테스트는 고치지
말고, 통과할 때까지 `src/lib.rs`를 고치세요.

## Push and see your score<br>푸시하고 점수 확인하기

Commit and push. Then open the **Actions** tab, click the newest run, and read
the **Summary**: it shows your score (for example `3/4`) and which tests still
fail. If the code does not compile, the Summary shows the first compiler error.
No Rust on your computer? Skip the step above: push, and read the result on GitHub.

커밋하고 푸시하세요. **Actions** 탭에서 가장 최근 실행(run)을 누르고
**Summary**를 보세요. 점수(예: `3/4`)와 아직 통과하지 못한 테스트가 나옵니다.
코드가 컴파일되지 않으면 첫 번째 컴파일 오류가 나옵니다.
컴퓨터에 Rust가 없으면 위 단계는 건너뛰고, 푸시한 뒤 GitHub에서 결과를 확인하세요.

If a run shows **0/4** with a red ✗, that is expected while the functions still
say `todo!()`. The mark turns green ✓ at **4/4**.

실행 결과가 빨간 ✗와 함께 **0/4**로 나오면, 함수가 아직 `todo!()`인 동안에는
정상입니다. **4/4**가 되면 초록 ✓로 바뀝니다.

## Credit<br>출처

Exercise adapted from [`rust-lang/rustlings`](https://github.com/rust-lang/rustlings) chapter `02_functions` (MIT).

이 문제는 [`rust-lang/rustlings`](https://github.com/rust-lang/rustlings)의 `02_functions` 장을 각색한 것입니다 (MIT).
