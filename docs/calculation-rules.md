# Calculation rules (engine v1)

The debt engine's assumptions are explicit; each saved plan stores its `calc_version` and the
inputs used, so its result can be reproduced. The product page in Notion holds the same rules in
Portuguese; this file is the reference for the code.

1. **Money**: amounts persisted in cents (`i64`); rates and intermediate values in `Decimal`.
   Half-up rounding to cents at the end of each month.
2. **Rate**: given as an effective monthly rate. When annual: `i_m = (1 + i_a)^(1/12) − 1`.
3. **Month t, per debt**: `interest_t = round(balance_{t−1} × i)`;
   `payment_t = min(allocated_t, balance_{t−1} + interest_t)`;
   `balance_t = balance_{t−1} + interest_t − payment_t`. Simple monthly interest per period, no
   daily pro rata in v1.
4. **Allocation**: every debt first receives its minimum payment. What is left of the budget goes
   to the strategy's target debt. When a debt is paid off, its freed payment rolls over to the next.
   - **Avalanche**: highest rate first (tie-break: smallest balance).
   - **Snowball**: smallest balance first (tie-break: highest rate).
   - **Minimums only**: the baseline for comparison.
5. **Scenarios**: one-off extra payments (month, amount) and budget changes from a given month.
6. **Infeasibility**: when the budget is below the sum of the minimums, or a balance grows
   indefinitely, the result is `infeasible`, with the reason. Maximum horizon: 600 months.
7. **Outputs**: month-by-month schedule per debt, term (months and date), total interest, total paid
   and monthly payment.
8. **Required income**: the smallest monthly budget (binary search in cents) that pays everything
   off within N months with the chosen strategy, plus essential expenses. The Price formula
   `PMT = S·i / (1 − (1+i)^−N)` (or `S/N` when `i = 0`) checks it for a single debt.
9. **Due dates**: a fixed due day; in months without that day, the last day of the month.

## Tested invariants

- `Σ payments = Σ initial balances + Σ interest`
- the balance is never negative; a zero rate means zero interest
- reference cases checked against a spreadsheet (golden tests)
