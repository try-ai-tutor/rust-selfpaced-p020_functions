# p020_functions — declaring functions, typed params, and return types<br>함수 선언, 타입이 지정된 매개변수, 그리고 반환 타입

A self-paced Rust exercise: no deadline, no grade, and nobody collecting your work. Make your own copy of this repository, write a little Rust, push it, and GitHub runs the tests for you. The tests are visible on purpose: they are the specification.

혼자서 하는 Rust 연습 문제입니다. 기한도, 성적도, 제출을 받는 사람도 없습니다. 이 저장소를 여러분의 계정으로 복사해 Rust 코드를 조금 작성하고 푸시하면, GitHub이 테스트를 대신 실행해 줍니다. 테스트는 일부러 공개해 두었으며, 테스트가 곧 문제의 명세입니다.

## Start<br>시작하기

1. Click **Use this template** at the top right, then **Create a new repository**. Public or private is your choice.
2. Edit `src/lib.rs`, in the browser (pencil icon) or on your own computer.
3. Check your work on your computer with `cargo test`, or commit it and let GitHub run the tests: open the **Actions** tab, then the newest run.

<br>

1. 오른쪽 위의 **Use this template**을 누른 뒤 **Create a new repository**를 선택합니다. 공개/비공개는 직접 고르세요.
2. `src/lib.rs`를 편집합니다. 웹 화면의 연필 아이콘을 쓰거나 여러분의 컴퓨터에서 편집하면 됩니다.
3. 컴퓨터에서 `cargo test`로 확인하거나, 커밋해서 GitHub이 테스트를 실행하게 하세요. **Actions** 탭에서 가장 최근 실행(run)을 열면 결과를 볼 수 있습니다.

The first run is red: both functions start as `todo!()`, so all 4 tests fail (0/4). That red is the starting point; your goal is to turn it green.

처음에는 두 함수가 모두 `todo!()`이므로 테스트 4개가 모두 실패(0/4)하여 빨간색으로 나옵니다. 이것이 출발점이며, 이 빨간색을 초록색으로 바꾸는 것이 목표입니다.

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

   `is_even`을 구현하세요. `num`이 짝수이면 `true`를, 그렇지 않으면 `false`를
   반환합니다 (힌트: `num % 2 == 0`).

   `sale_price`를 구현하세요. 이 가게는 할인 중입니다. 가격이 짝수이면 **10**
   Rustbucks를 깎아 주고, 홀수이면 **3** Rustbucks를 깎아 줍니다. 짝수인지
   홀수인지는 `% 2`를 다시 계산하지 말고 **`is_even`을 호출**해서 판단하세요.

**Examples**<br>**예시**

- `sale_price(24) == 14`
- `sale_price(51) == 48`
- `sale_price(0) == -10`

## Credit<br>출처

Exercise adapted from [`rust-lang/rustlings`](https://github.com/rust-lang/rustlings) chapter `02_functions` (MIT).

이 문제는 [`rust-lang/rustlings`](https://github.com/rust-lang/rustlings)의 `02_functions` 장을 각색한 것입니다 (MIT).
