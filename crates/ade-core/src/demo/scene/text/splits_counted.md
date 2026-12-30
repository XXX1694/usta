Agreed, the payer takes the remainder. Here is **€100 split three ways**, paid by Anna:

```dart
final shares = split.weigh(amount);          // 33.33, 33.33, 33.33
final left = amount - shares.values.sum;     // 0.01
shares.update(payer, (share) => share + left); // Anna: 33.34
```

The model and the calculation touch different files, so I'm handing them to two subagents at once.
