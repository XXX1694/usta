## Offline queue for expense drafts

An expense saved without a connection is lost today: `ExpenseRepository.save` throws and the form closes.

### Steps

1. Add `DraftQueue`, a small box on disk that keeps drafts in the order they were made
2. In `ExpenseRepository.save`, put the draft in the queue when there is no connection and return `ExpenseResult.queued`
3. Flush the queue when the connection returns, one draft at a time, and stop at the first failure
4. Show queued expenses in the trip with a clock instead of a check

### What does not change

- The API and its error messages
- Expenses that are already saved

### How I will check it

`flutter test test/expenses`, with cases for a closed app, a second failure and two drafts for one trip.
