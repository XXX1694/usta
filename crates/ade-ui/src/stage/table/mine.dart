import 'package:flutter/material.dart';

import 'package:harbor/trips/trip_preferences.dart';

const currencies = ['EUR', 'USD', 'KZT', 'GEL', 'TRY'];

class CurrencyPicker extends StatefulWidget {
  const CurrencyPicker({
    super.key,
    required this.tripId,
    required this.preferences,
    required this.onChosen,
  });

  final String tripId;
  final TripPreferences preferences;
  final ValueChanged<String> onChosen;

  @override
  State<CurrencyPicker> createState() => _CurrencyPickerState();
}

class _CurrencyPickerState extends State<CurrencyPicker> {
  late String code =
      widget.preferences.lastCurrency(widget.tripId) ?? currencies.first;

  void choose(String next) {
    setState(() => code = next);
    widget.onChosen(next);
  }

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        for (final currency in currencies)
          ListTile(
            title: Text(nameOf(currency)),
            subtitle: Text(currency),
            selected: currency == code,
            onTap: () => choose(currency),
          ),
      ],
    );
  }
}
