# Prove it

A change is not done when it compiles. Before you call a task finished or open a pull request:

- Name a ready condition another agent can check. Elapsed time is not a ready condition.
- Prefer a test that failed before the fix, or a new test that holds the behaviour.
- For anything a person sees, open `.claude/skills/verify-usta/SKILL.md` and follow it (picture, film or script); keep the feature map true in the same commit. Do not invoke that skill through the Skill tool: it sets `disable-model-invocation`.
- Put the proof in the PR: command and last line, test name, or path to the artifact.
- Unattended work also keeps a decision log (`overnight-usta`).

Review reads the artifacts. Missing proof for a behavioural claim is a required finding (`review-usta`).
