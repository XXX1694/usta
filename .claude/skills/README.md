# Skills for agents that work on Usta

Skills live in this folder as `<name>/SKILL.md`. Claude Code and Cursor both read them. Call one by name when the task matches its description; `usta-work` picks for you when the kind of work is unclear.

| Skill | Use when |
| - | - |
| [`usta-work`](usta-work/SKILL.md) | Any non-trivial change: routes to the playbook below |
| [`how-usta`](how-usta/SKILL.md) | You must understand a subsystem before changing it |
| [`design-usta`](design-usta/SKILL.md) | Types, ownership or crate boundaries are not settled |
| [`build-usta`](build-usta/SKILL.md) | New or changed behaviour in the app |
| [`fix-usta`](fix-usta/SKILL.md) | A defect with a symptom you can show |
| [`review-usta`](review-usta/SKILL.md) | A pull request needs an independent look |
| [`correct-usta`](correct-usta/SKILL.md) | The same agent mistake has happened twice |
| [`overnight-usta`](overnight-usta/SKILL.md) | Unattended or overnight work with a checkable finish condition |
| [`verify-usta`](verify-usta/SKILL.md) | A screen, click path or film must prove the change (read the file; it is not Skill-invocable) |
| [`gpui-kit`](gpui-kit/SKILL.md) | Code that touches GPUI Kit APIs or patterns |
| [`gpui-kit-design-guides`](gpui-kit-design-guides/SKILL.md) | Layout, spacing, components or visible copy |

Start from `usta-work` when unsure. Principles: `usta-work/references/principles.md`. For a visible change, open and follow `verify-usta/SKILL.md` (it sets `disable-model-invocation`, so do not call it through the Skill tool). Standing rules: `CLAUDE.md`, `AGENTS.md`, and `.claude/rules/`.
