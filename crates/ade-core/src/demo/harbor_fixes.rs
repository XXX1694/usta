use super::script::{Job, Part, Step};

const STORAGE: Part = Part {
    role: "Implementer",
    text: "store the last currency per trip",
    ended: "finished TripPreferences (1 file)",
    report: "`TripPreferences` now remembers the last currency of every trip.\n\n- `lastCurrency(tripId)` returns `null` for a trip that never had one\n- `rememberCurrency(tripId, code)` writes it under `currency.<tripId>`\n\n```dart\nString? lastCurrency(String tripId) => _prefs.getString('currency.$tripId');\n```\n\nNo migration is needed: old trips read as `null`.",
    steps: &[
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
        Step::TaskDone(0),
    ],
};

const PICKER: Part = Part {
    role: "Implementer",
    text: "preselect the last currency in the picker",
    ended: "finished CurrencyPicker (2 files)",
    report: "The picker opens on the last currency of the trip and falls back to the first one in the list.\n\nThree widget tests cover a new trip, a remembered one and a currency that is no longer offered.",
    steps: &[
        Step::Tool {
            tool: "Grep",
            target: "CurrencyPicker(",
            output: "lib/expenses/new_expense_screen.dart:71:          CurrencyPicker(\nlib/expenses/edit_expense_screen.dart:64:          CurrencyPicker(",
            millis: 380,
            tokens: 640,
        },
        Step::Tool {
            tool: "Read",
            target: "lib/expenses/currency_picker.dart",
            output: "class CurrencyPicker extends StatelessWidget {\n  const CurrencyPicker({required this.tripId, super.key});\n  final String tripId;\n}",
            millis: 520,
            tokens: 1_140,
        },
        Step::Edit {
            path: "lib/expenses/currency_picker.dart",
            added: 8,
            removed: 2,
            diff: "@@ -40,5 +40,11 @@ class CurrencyPicker extends StatelessWidget {\n-      initialValue: currencies.first,\n+      initialValue: preferences.lastCurrency(tripId) ?? currencies.first,\n+      onChanged: (code) => preferences.rememberCurrency(tripId, code),",
        },
        Step::Edit {
            path: "test/expenses/currency_picker_test.dart",
            added: 27,
            removed: 0,
            diff: "@@ -0,0 +1,27 @@\n+void main() {\n+  testWidgets('opens on the last currency of the trip', (tester) async {\n+    await tester.pumpWidget(picker(remembered: 'KZT'));\n+    expect(find.text('KZT'), findsOneWidget);\n+  });\n+}",
        },
        Step::Shell {
            command: "flutter test test/expenses/currency_picker_test.dart",
            output: "00:03 +3: All tests passed!",
            exit_code: 0,
            millis: 5_200,
        },
        Step::TaskDone(1),
    ],
};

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
        Step::Say(
            "The storage and the picker do not touch the same files, so they go in parallel.",
        ),
        Step::TaskStart(0),
        Step::TaskStart(1),
        Step::Together(&[STORAGE, PICKER]),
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
