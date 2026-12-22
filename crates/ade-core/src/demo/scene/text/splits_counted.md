Договорились, остаток получает тот, кто платил. Вот расчёт для **100 € на троих**, платила Аня:

```dart
final shares = split.weigh(amount);          // 33.33, 33.33, 33.33
final left = amount - shares.values.sum;     // 0.01
shares.update(payer, (share) => share + left); // Аня: 33.34
```

Модель и расчёт не пересекаются по файлам, поэтому отдаю их двум субагентам сразу.
