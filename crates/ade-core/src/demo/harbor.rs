use super::harbor_fixes::{CURRENCY_PICKER, TRIP_TOTALS};
use super::script::{Job, ProjectSpec, Step, Track};
use crate::asked::AskedKind;
use crate::model::Effort;
use crate::project::Surface;
use crate::session::AgentKind;

pub(super) const PROJECT: ProjectSpec = ProjectSpec {
    name: "harbor_app",
    stack: "Flutter",
    surfaces: &[Surface::IosSim, Surface::Android],
    max_slots: 2,
    tracks: &[
        Track {
            agent: AgentKind::Claude,
            model: "Opus 5.5",
            effort: Some(Effort::High),
            slot: Some(1),
            start_after_millis: 0,
            pace_percent: 100,
            plan: (41, 18),
            jobs: &[BIOMETRIC_UNLOCK, OFFLINE_DRAFTS],
        },
        Track {
            agent: AgentKind::Claude,
            model: "Sonnet 5.5",
            effort: Some(Effort::High),
            slot: Some(2),
            start_after_millis: 4_200,
            pace_percent: 135,
            plan: (41, 18),
            jobs: &[CURRENCY_PICKER, TRIP_TOTALS],
        },
    ],
    past: None,
};

const AUTH_BLOC_DIFF: &str = "@@ -41,10 +41,18 @@ class AuthBloc extends Bloc<AuthEvent, AuthState> {\n-    on<SignInSubmitted>(_onSubmitted);\n+    on<SignInSubmitted>(_onSubmitted);\n+    on<BiometricUnlockRequested>(_onBiometricUnlock);\n   }\n+\n+  Future<void> _onBiometricUnlock(\n+    BiometricUnlockRequested event,\n+    Emitter<AuthState> emit,\n+  ) async {\n+    final unlocked = await _biometrics.authenticate(reason: event.reason);\n+    emit(unlocked ? const AuthState.unlocked() : const AuthState.locked());\n+  }";

const BIOMETRICS_DIFF: &str = "@@ -0,0 +1,24 @@\n+import 'package:local_auth/local_auth.dart';\n+\n+abstract interface class Biometrics {\n+  Future<bool> get available;\n+  Future<bool> authenticate({required String reason});\n+}\n+\n+class LocalAuthBiometrics implements Biometrics {\n+  LocalAuthBiometrics(this._auth);\n+  final LocalAuthentication _auth;\n+}";

const SIGN_IN_DIFF: &str = "@@ -88,6 +88,14 @@ class SignInScreen extends StatelessWidget {\n           PrimaryButton(label: 'Sign in', onPressed: _submit),\n+          if (state.biometricsAvailable)\n+            TextButton.icon(\n+              key: const Key('biometric-unlock'),\n+              icon: const Icon(Icons.fingerprint),\n+              label: const Text('Use Face ID'),\n+              onPressed: () => context.read<AuthBloc>().add(\n+                    const BiometricUnlockRequested(reason: 'Unlock Harbor'),\n+                  ),\n+            ),";

const BLOC_TEST_DIFF: &str = "@@ -0,0 +1,31 @@\n+void main() {\n+  late AuthRepository repository;\n+\n+  blocTest<AuthBloc, AuthState>(\n+    'emits unlocked when biometrics succeed',\n+    build: () => AuthBloc(repository),\n+    act: (bloc) => bloc.add(const BiometricUnlockRequested(reason: 'test')),\n+    expect: () => [const AuthState.unlocked()],\n+  );\n+}";

const BLOC_TEST_FIX_DIFF: &str = "@@ -17,7 +17,7 @@ void main() {\n     blocTest<AuthBloc, AuthState>(\n       'emits unlocked when biometrics succeed',\n-      build: () => AuthBloc(repository),\n+      build: () => AuthBloc(repository, biometrics: FakeBiometrics(result: true)),\n       act: (bloc) => bloc.add(const BiometricUnlockRequested(reason: 'test')),";

const FAILED_TEST_OUTPUT: &str = "00:04 +13 -1: test/auth/auth_bloc_test.dart: emits unlocked when biometrics succeed [E]\n  Expected: [AuthState.unlocked()]\n    Actual: []\n  MissingPluginException(No implementation found for method authenticate on channel plugins.flutter.io/local_auth)\n00:05 +13 -1: Some tests failed.";

pub(super) const BIOMETRIC_UNLOCK: Job = Job {
    title: "Biometric unlock on the sign-in screen",
    prompt: "Add Face ID / fingerprint unlock to the sign-in screen and keep the password path as a fallback.",
    branch: "feature/biometric-unlock",
    opening: "I'll read the sign-in flow first, then put biometrics behind a small port so `AuthBloc` stays testable. The password path stays as it is.",
    closing: "Biometric unlock is in.\n\n- A `Biometrics` port over `local_auth`\n- Two new `AuthBloc` events\n- A **Face ID** button on `SignInScreen`, shown only when the device supports it\n\nAnalyze and all 14 tests pass, and the flow was checked on iPhone 17 Pro.",
    tasks: &[
        "Add a Biometrics port over local_auth",
        "Handle BiometricUnlockRequested in AuthBloc",
        "Add the unlock button to SignInScreen",
        "Cover the bloc with tests",
    ],
    steps: &[
        Step::Begin {
            role: "Planner",
            text: "reading the sign-in flow",
        },
        Step::Tool {
            tool: "Glob",
            target: "lib/auth/**/*.dart",
            output: "lib/auth/auth_bloc.dart\nlib/auth/auth_event.dart\nlib/auth/auth_state.dart\nlib/auth/sign_in_screen.dart\nlib/auth/auth_repository.dart",
            millis: 420,
            tokens: 1_840,
        },
        Step::Tool {
            tool: "Read",
            target: "lib/auth/auth_bloc.dart",
            output: "class AuthBloc extends Bloc<AuthEvent, AuthState> {\n  AuthBloc(this._repository) : super(const AuthState.locked()) {\n    on<SignInSubmitted>(_onSubmitted);\n  }\n}",
            millis: 610,
            tokens: 3_120,
        },
        Step::Think(
            "Biometrics need a platform plugin behind a port, a bloc event and a visible entry point. The password path stays as the fallback.",
        ),
        Step::End("split the task into 4 parts"),
        Step::Question {
            question: "What should happen on a device with no biometrics enrolled?",
            options: &[
                "Hide the biometric button",
                "Show it and explain how to enrol",
                "Fall back to the passcode prompt",
            ],
            wait_millis: 22_000,
        },
        Step::TaskStart(0),
        Step::Begin {
            role: "Implementer",
            text: "working on the Biometrics port",
        },
        Step::Shell {
            command: "flutter pub add local_auth",
            output: "Resolving dependencies...\n+ local_auth 2.3.0\nChanged 4 dependencies!",
            exit_code: 0,
            millis: 1_900,
        },
        Step::Edit {
            path: "lib/auth/biometrics.dart",
            added: 24,
            removed: 0,
            diff: BIOMETRICS_DIFF,
        },
        Step::End("finished the Biometrics port (1 file)"),
        Step::TaskDone(0),
        Step::TaskStart(1),
        Step::Begin {
            role: "Implementer",
            text: "working on AuthBloc",
        },
        Step::Edit {
            path: "lib/auth/auth_bloc.dart",
            added: 12,
            removed: 4,
            diff: AUTH_BLOC_DIFF,
        },
        Step::Edit {
            path: "lib/auth/auth_event.dart",
            added: 7,
            removed: 0,
            diff: "@@ -22,3 +22,10 @@\n+final class BiometricUnlockRequested extends AuthEvent {\n+  const BiometricUnlockRequested({required this.reason});\n+  final String reason;\n+}",
        },
        Step::End("finished AuthBloc (2 files)"),
        Step::TaskDone(1),
        Step::TaskStart(2),
        Step::Begin {
            role: "Implementer",
            text: "working on SignInScreen",
        },
        Step::Edit {
            path: "lib/auth/sign_in_screen.dart",
            added: 9,
            removed: 0,
            diff: SIGN_IN_DIFF,
        },
        Step::End("finished SignInScreen"),
        Step::TaskDone(2),
        Step::TaskStart(3),
        Step::Begin {
            role: "Implementer",
            text: "writing AuthBloc tests",
        },
        Step::Edit {
            path: "test/auth/auth_bloc_test.dart",
            added: 31,
            removed: 0,
            diff: BLOC_TEST_DIFF,
        },
        Step::End("added 3 bloc tests"),
        Step::Gate {
            check: "analyze",
            command: "flutter analyze",
            passed: true,
            verdict: "analyze passed",
            output: "Analyzing harbor_app...\nNo issues found! (ran in 3.1s)",
            millis: 2_300,
        },
        Step::Gate {
            check: "tests",
            command: "flutter test",
            passed: false,
            verdict: "tests failed (1 of 14)",
            output: FAILED_TEST_OUTPUT,
            millis: 3_400,
        },
        Step::Begin {
            role: "Implementer",
            text: "fixing the failing bloc test",
        },
        Step::Think(
            "The test builds AuthBloc without a biometrics port, so the real plugin channel is hit. Inject a fake.",
        ),
        Step::Edit {
            path: "test/auth/auth_bloc_test.dart",
            added: 1,
            removed: 1,
            diff: BLOC_TEST_FIX_DIFF,
        },
        Step::End("fixed auth_bloc_test"),
        Step::Gate {
            check: "tests",
            command: "flutter test",
            passed: true,
            verdict: "tests passed (14)",
            output: "00:06 +14: All tests passed!",
            millis: 3_100,
        },
        Step::TaskDone(3),
        Step::Begin {
            role: "Reviewer",
            text: "reviewing the diff",
        },
        Step::Tool {
            tool: "Bash",
            target: "git diff main...HEAD --stat",
            output: " lib/auth/auth_bloc.dart        | 16 +++++---\n lib/auth/auth_event.dart       |  7 ++++\n lib/auth/biometrics.dart       | 24 ++++++++++++\n lib/auth/sign_in_screen.dart   |  9 +++++\n test/auth/auth_bloc_test.dart  | 32 ++++++++++++++++",
            millis: 520,
            tokens: 6_300,
        },
        Step::Say(
            "The password fallback stays reachable, the event carries a reason string, and the test injects the port instead of mocking the channel.",
        ),
        Step::End("approved the diff (5 files)"),
        Step::Begin {
            role: "QA",
            text: "walking through Sign in on iOS",
        },
        Step::Device {
            platform: "ios",
            action: "get_accessibility_tree",
            detail: "SignInScreen: TextField \"Email\", TextField \"Password\", Button \"Sign in\", Button \"Use Face ID\"",
        },
        Step::Device {
            platform: "ios",
            action: "tap",
            detail: "Use Face ID",
        },
        Step::Device {
            platform: "ios",
            action: "assert_visible",
            detail: "Home, tab \"Trips\" selected",
        },
        Step::End("3 checks passed on iPhone 17 Pro"),
    ],
};

const DRAFTS_PLAN: &str = "## Offline queue for expense drafts\n\n1. Keep drafts in a local `DraftQueue`\n2. Flush it in order when the connection returns\n3. Cover both paths with tests";

const REPOSITORY_CHANGE: &str = "-    return _api.create(draft);\n+    if (!await _connectivity.online) {\n+      await _queue.enqueue(draft);\n+      return ExpenseResult.queued(draft.id);\n+    }\n+    return _api.create(draft);";

const OFFLINE_DRAFTS: Job = Job {
    title: "Offline queue for expense drafts",
    prompt: "Queue expense drafts while offline and flush them when the connection returns.",
    branch: "feature/offline-drafts",
    opening: "I'll add a small persistent queue for drafts and flush it when connectivity comes back.",
    closing: "Drafts are queued while offline and sent in order on reconnect. Nothing is dropped if the app is closed in between.",
    tasks: &[
        "Persist drafts in a local queue",
        "Flush the queue on reconnect",
    ],
    steps: &[
        Step::Begin {
            role: "Planner",
            text: "reading the expense repository",
        },
        Step::Tool {
            tool: "Grep",
            target: "class ExpenseRepository",
            output: "lib/expenses/expense_repository.dart:14:class ExpenseRepository {",
            millis: 380,
            tokens: 1_260,
        },
        Step::End("split the task into 2 parts"),
        Step::Review {
            tool: "ExitPlanMode",
            detail: "Offline queue for expense drafts",
            kind: AskedKind::Plan,
            path: "~/.claude/plans/offline-drafts.md",
            text: DRAFTS_PLAN,
            wait_millis: 30_000,
        },
        Step::TaskStart(0),
        Step::Begin {
            role: "Implementer",
            text: "working on DraftQueue",
        },
        Step::Edit {
            path: "lib/expenses/draft_queue.dart",
            added: 58,
            removed: 0,
            diff: "@@ -0,0 +1,58 @@\n+class DraftQueue {\n+  DraftQueue(this._box);\n+  final Box<ExpenseDraft> _box;\n+\n+  Future<void> enqueue(ExpenseDraft draft) => _box.put(draft.id, draft);\n+  Iterable<ExpenseDraft> get pending => _box.values;\n+}",
        },
        Step::End("finished DraftQueue (1 file)"),
        Step::TaskDone(0),
        Step::TaskStart(1),
        Step::Review {
            tool: "Edit",
            detail: "lib/expenses/expense_repository.dart",
            kind: AskedKind::Change,
            path: "lib/expenses/expense_repository.dart",
            text: REPOSITORY_CHANGE,
            wait_millis: 30_000,
        },
        Step::Begin {
            role: "Implementer",
            text: "working on the reconnect flush",
        },
        Step::Edit {
            path: "lib/expenses/expense_repository.dart",
            added: 26,
            removed: 5,
            diff: "@@ -31,9 +31,30 @@ class ExpenseRepository {\n-    return _api.create(draft);\n+    if (!await _connectivity.online) {\n+      await _queue.enqueue(draft);\n+      return ExpenseResult.queued(draft.id);\n+    }\n+    return _api.create(draft);",
        },
        Step::End("finished the reconnect flush (1 file)"),
        Step::TaskDone(1),
        Step::Gate {
            check: "analyze",
            command: "flutter analyze",
            passed: true,
            verdict: "analyze passed",
            output: "Analyzing harbor_app...\nNo issues found! (ran in 2.8s)",
            millis: 2_100,
        },
        Step::Gate {
            check: "tests",
            command: "flutter test",
            passed: true,
            verdict: "tests passed (19)",
            output: "00:07 +19: All tests passed!",
            millis: 3_300,
        },
    ],
};
