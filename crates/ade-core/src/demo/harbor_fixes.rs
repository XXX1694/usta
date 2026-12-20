use super::script::{Job, Step};

pub(super) const CURRENCY_PICKER: Job = Job {
    title: "Currency picker remembers the last choice",
    prompt: "Persist the last selected currency per trip and preselect it in the picker.",
    branch: "fix/currency-picker-default",
    opening: "I'll store the last currency per trip in TripPreferences and preselect it when the picker opens:\n\n```dart\nfinal code = preferences.lastCurrency(tripId) ?? currencies.first; // per trip\n```",
    closing: "The picker now opens on the currency last used for that trip. Checked on Pixel 9 Pro with two trips.",
    tasks: &[
        "Store the last currency per trip",
        "Preselect it in the picker",
    ],
    steps: &[
        Step::TaskStart(0),
        Step::Begin {
            role: "Implementer",
            text: "working on TripPreferences",
        },
        Step::Tool {
            tool: "Read",
            target: "lib/trips/trip_preferences.dart",
            output: "class TripPreferences {\n  TripPreferences(this._prefs);\n  final SharedPreferences _prefs;\n}",
            millis: 450,
            tokens: 980,
        },
        Step::Edit {
            path: "lib/trips/trip_preferences.dart",
            added: 14,
            removed: 0,
            diff: "@@ -6,3 +6,17 @@ class TripPreferences {\n+  String? lastCurrency(String tripId) => _prefs.getString('currency.$tripId');\n+\n+  Future<void> rememberCurrency(String tripId, String code) =>\n+      _prefs.setString('currency.$tripId', code);",
        },
        Step::End("finished TripPreferences (1 file)"),
        Step::TaskDone(0),
        Step::TaskStart(1),
        Step::Begin {
            role: "Implementer",
            text: "working on CurrencyPicker",
        },
        Step::Edit {
            path: "lib/expenses/currency_picker.dart",
            added: 8,
            removed: 2,
            diff: "@@ -40,5 +40,11 @@ class CurrencyPicker extends StatelessWidget {\n-      initialValue: currencies.first,\n+      initialValue: preferences.lastCurrency(tripId) ?? currencies.first,\n+      onChanged: (code) => preferences.rememberCurrency(tripId, code),",
        },
        Step::End("finished CurrencyPicker (1 file)"),
        Step::TaskDone(1),
        Step::Gate {
            check: "tests",
            command: "flutter test test/expenses",
            passed: true,
            verdict: "tests passed (15)",
            output: "00:03 +15: All tests passed!",
            millis: 2_600,
        },
        Step::Begin {
            role: "QA",
            text: "checking the picker on Android",
        },
        Step::Device {
            platform: "android",
            action: "get_accessibility_tree",
            detail: "NewExpenseScreen: Spinner \"Currency\" value \"EUR\", EditText \"Amount\"",
        },
        Step::Device {
            platform: "android",
            action: "tap",
            detail: "Currency",
        },
        Step::Device {
            platform: "android",
            action: "assert_visible",
            detail: "Currency \"KZT\" preselected after reopening the trip",
        },
        Step::End("3 checks passed on Pixel 9 Pro"),
    ],
};

pub(super) const TRIP_TOTALS: Job = Job {
    title: "Trip summary shows totals per currency",
    prompt: "Show one total per currency in the trip summary instead of a single mixed sum.",
    branch: "feature/trip-totals",
    opening: "I'll group expenses by currency in the summary and render one total per currency.",
    closing: "The trip summary shows one total per currency, sorted by amount, instead of a mixed sum.",
    tasks: &[
        "Group expenses by currency",
        "Render one total per currency",
    ],
    steps: &[
        Step::TaskStart(0),
        Step::Begin {
            role: "Implementer",
            text: "working on TripSummary totals",
        },
        Step::Edit {
            path: "lib/trips/trip_summary.dart",
            added: 21,
            removed: 6,
            diff: "@@ -18,8 +18,23 @@ class TripSummary {\n-  double get total => expenses.fold(0, (sum, e) => sum + e.amount);\n+  Map<String, double> get totals {\n+    final totals = <String, double>{};\n+    for (final expense in expenses) {\n+      totals.update(expense.currency, (sum) => sum + expense.amount,\n+          ifAbsent: () => expense.amount);\n+    }\n+    return totals;\n+  }",
        },
        Step::End("finished TripSummary totals (1 file)"),
        Step::TaskDone(0),
        Step::TaskStart(1),
        Step::Begin {
            role: "Implementer",
            text: "working on TripSummaryCard",
        },
        Step::Edit {
            path: "lib/trips/trip_summary_card.dart",
            added: 13,
            removed: 4,
            diff: "@@ -27,6 +27,15 @@ class TripSummaryCard extends StatelessWidget {\n-        Text(formatAmount(summary.total)),\n+        for (final entry in summary.totals.entries)\n+          Text(formatAmount(entry.value, currency: entry.key)),",
        },
        Step::End("finished TripSummaryCard (1 file)"),
        Step::TaskDone(1),
        Step::Gate {
            check: "tests",
            command: "flutter test test/trips",
            passed: true,
            verdict: "tests passed (11)",
            output: "00:02 +11: All tests passed!",
            millis: 2_200,
        },
    ],
};
