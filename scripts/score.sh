#!/usr/bin/env bash
# Run the exercise tests and report a score.
# Same command locally and on GitHub:  bash scripts/score.sh
# Writes a Markdown summary to $GITHUB_STEP_SUMMARY when it is set (GitHub Actions),
# otherwise to the terminal. Exit status 0 only at full marks.
set -uo pipefail

TEST=test_functions
OUT=$(mktemp)
trap 'rm -f "$OUT"' EXIT
SUMMARY=${GITHUB_STEP_SUMMARY:-/dev/stdout}

cargo test --test "$TEST" --no-fail-fast --color never >"$OUT" 2>&1
cat "$OUT"

# Number of #[test] functions, counted from the test file so a build failure still has a total.
TOTAL=$(grep -c '^#\[test\]' "tests/$TEST.rs")
RESULT=$(grep -E '^test result: ' "$OUT" | tail -1)

{
  echo "## p020_functions"
  echo
  if [ -z "$RESULT" ]; then
    echo "**Score: 0/$TOTAL** -- the code does not compile, so no test could run."
    echo "코드가 컴파일되지 않아 테스트를 실행할 수 없습니다. 점수: **0/$TOTAL**"
    echo
    echo "First compiler error / 첫 번째 컴파일 오류:"
    echo
    echo '```text'
    awk '/^error/{p=1} p&&/^$/{exit} p' "$OUT" | head -20
    echo '```'
    PASSED=0
  else
    PASSED=$(sed -E 's/.* ([0-9]+) passed.*/\1/' <<<"$RESULT")
    echo "**Score: $PASSED/$TOTAL** / 점수: **$PASSED/$TOTAL**"
    echo
    FAILED=$(grep -E '^test .* \.\.\. FAILED$' "$OUT" | sed -E 's/^test (.*) \.\.\. FAILED$/\1/')
    if [ -n "$FAILED" ]; then
      echo "Failing tests (read them in \`tests/$TEST.rs\`) / 통과하지 못한 테스트:"
      echo
      while read -r t; do echo "- \`$t\`"; done <<<"$FAILED"
    else
      echo "All tests pass. 모든 테스트를 통과했습니다."
    fi
  fi
} >>"$SUMMARY"

[ "$PASSED" -eq "$TOTAL" ] && [ "$TOTAL" -gt 0 ]
