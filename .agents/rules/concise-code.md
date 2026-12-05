---
trigger: always_on
---

# Concise Code Policy

- **Minimize Line Count:** Prioritize keeping files and functions short and direct without sacrificing readability or type safety.
- **Avoid Unnecessary Boilerplate:** Do not add single-use wrapper functions, trivial intermediate variables, speculative abstractions, or redundant guards (e.g., `typeof window !== 'undefined'` inside browser-only `$effect` or event handlers).
- **Eliminate Repetition:** Deduplicate repeated markup, class lists, and logic using constants, lookup maps, loops, or Svelte `{#snippet}` blocks.
- **Keep Expressions Direct:** Inline simple one-line expressions and callbacks when a separate declaration adds lines without improving clarity.
