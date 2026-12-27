---
name: design-usta
description: "Settle types, ownership and crate boundaries for an Usta change before writing logic. Use when a feature crosses modules, when state has more than one writer, or when two designs are plausible. Produces a short design, not a large plan document."
---

# Design Usta

Design in code-shaped decisions, not a long plan. The best specification is types and tests that can land.

## Before sketches

1. Run `how-usta` on the area if ownership or flow is unclear.
2. List the behaviours a person or caller must observe when you are done.
3. Name the ready condition that will prove the change (`build-usta`, or follow `verify-usta/SKILL.md` for a screen).

## Settle the shape

Choose, in order:

1. **Data.** Structs and enums in the owning crate, usually `ade-core` for domain facts. Make illegal states unrepresentable.
2. **Owner.** One writer per piece of state. GPUI entities hold UI state; background work returns through channels / `cx.spawn`, never blocks the main thread.
3. **Boundary.** Where input from disk, network, PTY, git or a device becomes typed values. Fail there with `thiserror` in libraries.
4. **Crate.** Follow the workspace arrows toward `ade-core`. Only `ade-ui` may use `gpui-kit`. No new empty crate.

When two designs fit, write both as type outlines (names and fields, no full bodies) and keep the one with less hidden state and fewer layers. Prefer redesigning as if the requirement had always been there over a compatibility shim an agent will copy.

## Output

At most one screen:

- Types and owners (bullet list).
- Module or crate placement.
- What is deleted or narrowed.
- How it will be proven (test name, `check.sh`, or a feature under `verify-usta`).
- Open product choices only the person can make.

Then stop. Implementation belongs to `build-usta` or `fix-usta`.
