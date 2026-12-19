use crate::session::Stage;

pub(super) const CONTEXT_WINDOW: u64 = 200_000;

pub(super) struct DemoTask {
    pub title: &'static str,
    pub prompt: &'static str,
    pub branch: &'static str,
}

pub(super) const TASKS: [DemoTask; 3] = [
    DemoTask {
        title: "Biometric unlock on the sign-in screen",
        prompt: "Add Face ID / fingerprint unlock to the sign-in screen and keep the password path as a fallback.",
        branch: "feature/biometric-unlock",
    },
    DemoTask {
        title: "Offline queue for expense drafts",
        prompt: "Queue expense drafts while offline and flush them when the connection returns.",
        branch: "feature/offline-drafts",
    },
    DemoTask {
        title: "Currency picker remembers the last choice",
        prompt: "Persist the last selected currency per trip and preselect it in the picker.",
        branch: "fix/currency-picker-default",
    },
];

pub(super) enum Beat {
    Enter(Stage),
    Thought {
        agent: &'static str,
        text: &'static str,
    },
    Message {
        agent: &'static str,
        text: &'static str,
    },
    Tool {
        agent: &'static str,
        tool: &'static str,
        target: &'static str,
        output: &'static str,
        millis: u64,
        tokens: u64,
    },
    Edit {
        agent: &'static str,
        path: &'static str,
        added: u32,
        removed: u32,
        diff: &'static str,
    },
    Shell {
        agent: &'static str,
        command: &'static str,
        output: &'static str,
        exit_code: i32,
        millis: u64,
    },
    Gate {
        check: &'static str,
        command: &'static str,
        passed: bool,
        output: &'static str,
        millis: u64,
    },
    Device {
        action: &'static str,
        detail: &'static str,
    },
    Handoff {
        to: Stage,
        note: &'static str,
    },
}

const AUTH_BLOC_DIFF: &str = "@@ -41,10 +41,18 @@ class AuthBloc extends Bloc<AuthEvent, AuthState> {\n-    on<SignInSubmitted>(_onSubmitted);\n+    on<SignInSubmitted>(_onSubmitted);\n+    on<BiometricUnlockRequested>(_onBiometricUnlock);\n   }\n+\n+  Future<void> _onBiometricUnlock(\n+    BiometricUnlockRequested event,\n+    Emitter<AuthState> emit,\n+  ) async {\n+    final unlocked = await _biometrics.authenticate(reason: event.reason);\n+    emit(unlocked ? const AuthState.unlocked() : const AuthState.locked());\n+  }";

const SIGN_IN_DIFF: &str = "@@ -88,6 +88,14 @@ class SignInScreen extends StatelessWidget {\n           PrimaryButton(label: 'Sign in', onPressed: _submit),\n+          if (state.biometricsAvailable)\n+            TextButton.icon(\n+              key: const Key('biometric-unlock'),\n+              icon: const Icon(Icons.fingerprint),\n+              label: const Text('Use Face ID'),\n+              onPressed: () => context.read<AuthBloc>().add(\n+                    const BiometricUnlockRequested(reason: 'Unlock Harbor'),\n+                  ),\n+            ),";

const TEST_FIX_DIFF: &str = "@@ -17,7 +17,7 @@ void main() {\n     blocTest<AuthBloc, AuthState>(\n       'emits unlocked when biometrics succeed',\n-      build: () => AuthBloc(repository),\n+      build: () => AuthBloc(repository, biometrics: FakeBiometrics(result: true)),\n       act: (bloc) => bloc.add(const BiometricUnlockRequested(reason: 'test')),";

const FAILED_TEST_OUTPUT: &str = "00:04 +13 -1: test/auth/auth_bloc_test.dart: emits unlocked when biometrics succeed [E]\n  Expected: [AuthState.unlocked()]\n    Actual: []\n  MissingPluginException(No implementation found for method authenticate on channel plugins.flutter.io/local_auth)\n00:05 +13 -1: Some tests failed.";

pub(super) const BEATS: &[Beat] = &[
    Beat::Enter(Stage::Planner),
    Beat::Thought {
        agent: "Planner",
        text: "The sign-in flow lives in lib/auth. Biometrics need a platform plugin, a bloc event and a visible entry point with a password fallback.",
    },
    Beat::Tool {
        agent: "Planner",
        tool: "Glob",
        target: "lib/auth/**/*.dart",
        output: "lib/auth/auth_bloc.dart\nlib/auth/auth_event.dart\nlib/auth/auth_state.dart\nlib/auth/sign_in_screen.dart\nlib/auth/auth_repository.dart",
        millis: 420,
        tokens: 1_840,
    },
    Beat::Tool {
        agent: "Planner",
        tool: "Read",
        target: "lib/auth/auth_bloc.dart",
        output: "class AuthBloc extends Bloc<AuthEvent, AuthState> {\n  AuthBloc(this._repository) : super(const AuthState.locked()) {\n    on<SignInSubmitted>(_onSubmitted);\n  }\n}",
        millis: 610,
        tokens: 3_120,
    },
    Beat::Message {
        agent: "Planner",
        text: "Plan: 1) add local_auth and a Biometrics port, 2) add BiometricUnlockRequested to AuthBloc, 3) add the unlock button, 4) cover the bloc with tests. Skills: flutter, qa-mobile.",
    },
    Beat::Handoff {
        to: Stage::Implementer,
        note: "4 subtasks, skills: flutter",
    },
    Beat::Enter(Stage::Implementer),
    Beat::Tool {
        agent: "Implementer-1",
        tool: "Read",
        target: "lib/auth/sign_in_screen.dart",
        output: "class SignInScreen extends StatelessWidget {\n  const SignInScreen({super.key});\n}",
        millis: 380,
        tokens: 2_460,
    },
    Beat::Shell {
        agent: "Implementer-1",
        command: "flutter pub add local_auth",
        output: "Resolving dependencies...\n+ local_auth 2.3.0\nChanged 4 dependencies!",
        exit_code: 0,
        millis: 1_900,
    },
    Beat::Edit {
        agent: "Implementer-1",
        path: "lib/auth/auth_bloc.dart",
        added: 12,
        removed: 4,
        diff: AUTH_BLOC_DIFF,
    },
    Beat::Edit {
        agent: "Implementer-2",
        path: "lib/auth/sign_in_screen.dart",
        added: 9,
        removed: 0,
        diff: SIGN_IN_DIFF,
    },
    Beat::Message {
        agent: "Implementer-1",
        text: "Bloc event and handler are in place. Handing the change to the gate.",
    },
    Beat::Enter(Stage::Gate),
    Beat::Gate {
        check: "analyze",
        command: "flutter analyze",
        passed: true,
        output: "Analyzing harbor_app...\nNo issues found! (ran in 3.1s)",
        millis: 2_300,
    },
    Beat::Gate {
        check: "unit tests",
        command: "flutter test",
        passed: false,
        output: FAILED_TEST_OUTPUT,
        millis: 3_400,
    },
    Beat::Handoff {
        to: Stage::Implementer,
        note: "gate failed: unit tests, raw output attached",
    },
    Beat::Enter(Stage::Implementer),
    Beat::Thought {
        agent: "Implementer-1",
        text: "The test builds AuthBloc without a biometrics port, so the real plugin channel is hit. Inject a fake.",
    },
    Beat::Edit {
        agent: "Implementer-1",
        path: "test/auth/auth_bloc_test.dart",
        added: 1,
        removed: 1,
        diff: TEST_FIX_DIFF,
    },
    Beat::Enter(Stage::Gate),
    Beat::Gate {
        check: "analyze",
        command: "flutter analyze",
        passed: true,
        output: "Analyzing harbor_app...\nNo issues found! (ran in 2.9s)",
        millis: 2_100,
    },
    Beat::Gate {
        check: "unit tests",
        command: "flutter test",
        passed: true,
        output: "00:06 +14: All tests passed!",
        millis: 3_100,
    },
    Beat::Handoff {
        to: Stage::Reviewer,
        note: "diff +22 −5 in 3 files, gates passed",
    },
    Beat::Enter(Stage::Reviewer),
    Beat::Tool {
        agent: "Reviewer",
        tool: "Read",
        target: "handoff packet",
        output: "Task spec, diff of 3 files, gate results (2 passed), skill: design-review",
        millis: 520,
        tokens: 6_300,
    },
    Beat::Message {
        agent: "Reviewer",
        text: "Approved. The fallback to password stays reachable, the event carries a reason string, the test injects the port instead of mocking the channel.",
    },
    Beat::Handoff {
        to: Stage::Qa,
        note: "review approved, verify on iOS",
    },
    Beat::Enter(Stage::Qa),
    Beat::Device {
        action: "get_accessibility_tree",
        detail: "SignInScreen: TextField \"Email\", TextField \"Password\", Button \"Sign in\", Button \"Use Face ID\"",
    },
    Beat::Device {
        action: "tap",
        detail: "Use Face ID",
    },
    Beat::Device {
        action: "assert_visible",
        detail: "Home, tab \"Trips\" selected",
    },
    Beat::Message {
        agent: "QA",
        text: "3 of 3 checks passed on iPhone 17 Pro (iOS 26.4). Final design review screenshot captured.",
    },
];
