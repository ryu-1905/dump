---
trigger: always_on
---

# Frontend TypeScript & Svelte Conventions

When writing or refactoring code in `frontend/src/`:

1. **No `class` Declarations & Prefer Arrow Functions:**
   - Do not use JavaScript/TypeScript `class` declarations or class expressions (including custom `Error` subclasses or stateful classes).
   - Prefer arrow functions (`const fn = (...) => ...`) over `function` declarations for module functions and helpers (except when `function` is technically required, such as generators or function overloads).
   - Prefer plain functions, interfaces/types, factory functions, type guards (`isX(value): value is X`), and module-scoped Svelte 5 runes (`$state`, `$derived`) instead.
   - For custom errors (e.g., `ApiError`), define an `interface` extending `Error`, a factory function using `Object.assign(new Error(message), { name: '...', ... })`, and a type guard function (`isApiError`).

2. **Erasable TypeScript Syntax Only (No `enum` or `namespace`):**
   - Avoid TypeScript-only runtime emit features (`enum`, `const enum`, `namespace`).
   - Prefer string literal union types (`type Mode = 'rename' | 'sync'`) or `as const` objects (`const MODES = { ... } as const`) over `enum`.

3. **Strict Type Safety & Modern Narrowing:**
   - Never use `any`; type untrusted inputs (`catch (err)`, `JSON.parse`, external payloads) as `unknown` and narrow with type guards or runtime checks.
   - Avoid non-null assertions (`!`) and unsafe type assertions (`as T`, `as unknown as T`).
   - Use `satisfies` to validate object/config shapes while preserving narrow literal inference, and `<const T>` type parameters when preserving literal types in generic helpers.
   - Model multi-variant state or domain types with discriminated unions and exhaustive `never` checks where appropriate.

4. **Modern Module & Import Style:**
   - Always use `import type` (or inline `type` modifiers) for type-only imports (`verbatimModuleSyntax`-safe).
   - Use `#lib/*` subpath imports and SvelteKit 3 modules (`$app/env/public`, `$app/env/private`, `$app/state`, `$app/paths`, `$app/navigation`) — never deprecated `$env/*` or `$app/stores`.
   - Use the `node:` prefix for Node.js built-ins in server/config files (e.g., `node:path`).

5. **Immutability & Modern ES2024+ Idioms:**
   - Prefer `const` over `let` (use `let` only for reassignment or Svelte 5 `$state`/`$derived`); never use `var`.
   - Prefer `readonly` fields and `readonly T[]` / `Readonly<T>` for pure function inputs and immutable data structures.
   - Prefer non-mutating modern built-ins (`toSorted`, `toReversed`, `toSpliced`, `with`, `at`, `Object.groupBy`, `structuredClone`, `??`, `?.`) over mutating or verbose legacy patterns.
   - Prefer `async`/`await` over `.then()` chains and handle promises explicitly (no unhandled floating promises).
   - Store serialized boolean flags (e.g., in `localStorage` or query params) as `'true'` / `'false'` (`String(flag)` and `=== 'true'`) instead of `'1'` / `'0'` for readability.

6. **Latest Svelte 5 (5.57+) & SvelteKit 3 Features First:**
   - **Runes & Reactivity:** Always use runes (`$state`, `$state.raw` for reassigned API payloads/large immutable objects, `$derived` / `$derived.by`, `$props`, `$bindable`, `$effect`, `$inspect`). Never use legacy Svelte 4 features (`export let`, `$:`, `on:click`, `<slot>`, `<svelte:component>`, `<svelte:self>`, `use:action`, `class:`, `svelte/store`).
   - **Modern Lifecycle & DOM Integration (Prefer over `onMount` / `onDestroy`):**
     - Use `<svelte:window on...={...} />` and `<svelte:document on...={...} />` for global event listeners (`onstorage`, `onkeydown`, `onvisibilitychange`, etc.) instead of `onMount` + `addEventListener`.
     - Use `{@attach ...}` attachments (Svelte 5.29+) instead of `use:action` or `bind:this` + `$effect`/`onMount` for DOM observers (`IntersectionObserver`, `ResizeObserver`) and element lifecycle hooks.
     - Prefer `$effect` (which runs only in the browser and supports cleanup returns) with `untrack` where needed over `onMount` / `onDestroy`.
   - **Templates, Context & Styling:**
     - Use `{#snippet ...}` + `{@render ...}` for reusable markup and children props.
     - Use `clsx`-style array/object `class={[...]}` syntax instead of `class:` directives.
     - Use `createContext` (Svelte 5.40+) instead of `setContext` / `getContext` for scoped context, and module-scoped `$state` objects in `.svelte.ts` (never `class` or `svelte/store`) for shared client state.
     - Always use keyed `{#each items as item (item.id)}` (never index as key).
   - **SvelteKit 3 & Verification:**
     - Always use `$app/state`, `$app/paths` (`resolve`), `$app/navigation`, and `$app/env/public` / `$app/env/private` (`defineEnvVars` in `src/env.ts`).
     - Run `svelte-autofixer` with the exact Svelte version from `frontend/package.json` whenever creating or editing `.svelte` files.
