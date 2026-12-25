use super::beat::{Hire, on_the_phone};
use super::receipts_steps::{read, runs, search};
use crate::demo::script::Step;

pub(super) const LOOKS: Step = search("SignInScreen");
pub(super) const READS_THE_SCREEN: Step = read("lib/auth/sign_in_screen.dart");
pub(super) const READS_THE_BLOC: Step = read("lib/auth/auth_bloc.dart");
pub(super) const ADDS_THE_PACKAGE: Step = runs(
    "flutter pub add local_auth",
    "Resolving dependencies...\n+ local_auth 2.3.0\nChanged 4 dependencies!",
);

pub(super) const PORT: Step = Step::Edit {
    path: "lib/auth/face_id.dart",
    added: 11,
    removed: 0,
    diff: "@@ -0,0 +1,11 @@\n+import 'package:local_auth/local_auth.dart';\n+\n+abstract interface class FaceId {\n+  Future<bool> get isReady;\n+  Future<bool> unlock();\n+}\n+\n+class PhoneFaceId implements FaceId {\n+  PhoneFaceId(this._phone);\n+  final LocalAuthentication _phone;\n+}",
};

pub(super) const BUTTON: Step = Step::Edit {
    path: "lib/auth/sign_in_screen.dart",
    added: 6,
    removed: 0,
    diff: "@@ -88,3 +88,9 @@ class SignInScreen extends StatelessWidget {\n           PrimaryButton(label: 'Sign in', onPressed: _submit),\n+          if (state.hasFaceId)\n+            TextButton.icon(\n+              icon: const Icon(Icons.face),\n+              label: const Text('Use Face ID'),\n+              onPressed: _unlock,\n+            ),\n         ],\n       ),",
};

pub(super) const UNLOCK: Step = Step::Edit {
    path: "lib/auth/auth_bloc.dart",
    added: 5,
    removed: 0,
    diff: "@@ -41,2 +41,7 @@ class AuthBloc extends Bloc<AuthEvent, AuthState> {\n     on<SignInSubmitted>(_onSubmitted);\n+    on<FaceIdAsked>(_onFaceId);\n   }\n+\n+  Future<void> _onFaceId(FaceIdAsked event, Emitter<AuthState> emit) async {\n+    emit(await _faceId.unlock() ? const AuthState.open() : state);\n+  }",
};

pub(super) const TESTS: Step = Step::Edit {
    path: "test/auth/auth_bloc_test.dart",
    added: 8,
    removed: 0,
    diff: "@@ -0,0 +1,8 @@\n+void main() {\n+  blocTest<AuthBloc, AuthState>(\n+    'Face ID opens the trips',\n+    build: () => AuthBloc(repository, faceId: FakeFaceId(answers: true)),\n+    act: (bloc) => bloc.add(const FaceIdAsked()),\n+    expect: () => [const AuthState.open()],\n+  );\n+}",
};

pub(super) const ALL_TESTS: Step = Step::Gate {
    check: "tests",
    command: "flutter test",
    passed: true,
    verdict: "tests passed (14)",
    output: "00:06 +14: All tests passed!",
    millis: 3_100,
};

pub(super) const HIRED: [Hire; 4] = [
    Hire {
        id: "a5c0de1f00d4a2b61",
        name: None,
        role: "Implementer",
        task: "Put Face ID behind a small port",
    },
    Hire {
        id: "a5c0de1f00d4a2b62",
        name: None,
        role: "Implementer",
        task: "Add the button to the sign-in screen",
    },
    Hire {
        id: "a5c0de1f00d4a2b63",
        name: None,
        role: "QA",
        task: "Walk through sign-in on the phone",
    },
    Hire {
        id: "a5c0de1f00d4a2b64",
        name: None,
        role: "Reviewer",
        task: "Review the change",
    },
];

pub(super) const TYPES_THE_EMAIL: Step = on_the_phone("type", "anya@harbor.example");
pub(super) const TYPES_THE_PASSWORD: Step = on_the_phone("type", "password ••••");
pub(super) const TAPS_FACE_ID: Step = on_the_phone("tap", "Use Face ID");
pub(super) const LOOKS_AT_THE_PHONE: Step = on_the_phone("tap", "Face ID");
pub(super) const SEES_THE_TRIPS: Step =
    on_the_phone("check_passed", "Trips are shown after Face ID");
pub(super) const BOTH_WAYS_WORK: Step = on_the_phone("verify_finish", "3 passed, 0 failed");
