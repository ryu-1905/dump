# Frontend Architecture & Tech Stack

This document describes the technology stack, folder structure, data flow, and architectural patterns used in the `frontend/` application.

## 1. Technology Stack

| Layer | Technology | Version (from `package.json` / `versions.json`) | Purpose |
| :--- | :--- | :--- | :--- |
| **Runtime & Package Manager** | Node.js / npm | `26.7.0` / `11.19.0` | Local tooling, Vite dev server, and production builds |
| **UI Framework** | Svelte (Runes mode) | `^5.57.3` | Reactive UI with `$state`, `$state.raw`, `$derived`, `$effect`, `$props`, `{@attach}` |
| **App Framework** | SvelteKit | `^3.2.0` | File-based routing, `$app/env/public`, `$app/paths`, `$app/state`, `$app/navigation` |
| **Bundler** | Vite | `^8.3.8` | Fast HMR dev server and SSR/client production bundling |
| **Styling** | Tailwind CSS v4 (`@tailwindcss/vite`) | `^4.3.5` | CSS-first utility styling and dark-mode `@theme` design tokens |
| **Markdown Parser** | `marked` (`marked.lexer`) | `^18.3.0` | CommonMark/GFM tokenization for safe Svelte Community Note rendering |
| **Language** | TypeScript (`strict: true`) | `^6.0.3` | End-to-end type safety with discriminated unions & `ApiError` guards |
| **Linting & Formatting** | ESLint + Prettier (`prettier-plugin-tailwindcss`) | `^10.15.0` / `^3.10.1` | Code quality, Svelte 5 lint rules, and consistent formatting |
| **Type Diagnostics** | `svelte-check` | `^4.7.8` | Static template and TypeScript verification |

---

## 2. Directory Structure

```text
frontend/
├── vite.config.ts                  # Vite + SvelteKit config (@sveltejs/adapter-node, env.dir = '..')
├── tsconfig.json                   # TypeScript config with #lib/* path aliases
├── eslint.config.js                # ESLint flat config
└── src/
    ├── app.html, env.ts            # Root shell & SvelteKit 3 defineEnvVars
    ├── routes/
    │   ├── layout.css              # Tailwind v4 @import & dark-mode @theme tokens
    │   ├── +layout.svelte          # App shell (Header, main)
    │   ├── +page.svelte            # Home: server-driven exam list with infinite scroll
    │   └── exams/[id]/
    │       ├── +page.svelte        # Exam Overview orchestrator
    │       └── practice/+page.svelte # Practice & Mock Report orchestrator
    └── lib/
        ├── api/                    # http.ts, client.ts (ApiError + AbortSignal + ensureClientIdReady), identity.ts, notes.ts, exams.ts (lazy mocks)
        ├── mocks/                  # Lazy-loaded when PUBLIC_TEST_FLAG=Y: fixtures.ts, store.ts, generators.ts, report.ts, notes.ts, exams.ts
        ├── types/                  # client.ts, note.ts, mock-exam.ts, question.ts (discriminated union), exam.ts (barrel)
        ├── state/                  # header.svelte.ts, mock-timer.svelte.ts, practice-session.svelte.ts
        ├── utils/                  # client-id.ts, focus-trap.ts, format.ts, practice-answers.ts, practice-url.ts, series-note.ts, sanitize-html.ts, markdown-url.ts, markdown-edit.ts, note-tree.ts, drag-drop.ts
        └── components/
            ├── Header.svelte, ClientIdModal.svelte, ExamCard.svelte
            ├── ui/                 # BackLink, Button, ConfirmModal, ErrorCard, Modal, ProgressBar, ToggleSwitch
            ├── exam/               # ExamOverviewCard, ExamBreakdownTabs
            └── practice/           # CaseStudyPanel, ChoiceQuestion, DragDropQuestion, DragDropTargetSlot, HotspotQuestion, MarkdownInsertDialog, MarkdownNoteEditor, MockExamReportView, MockReportQuestionList, MockReportSummaryCard, NoteItem, NoteMarkdown, PracticeTopBar, QuestionCard, QuestionExplanation, QuestionNavigatorDrawer, QuestionNotesCard, RichHtml, ScopeBadges, SeriesNoteBanner, SubmitMockConfirmModal
```

---

## 3. Architecture & Data Flow

- **Server-Driven + Lazy Mocks:** When `PUBLIC_TEST_FLAG=N`, `lib/mocks/*` is never loaded (`import('#lib/mocks/exams')` is dynamic inside mock branches).
- **Client Identity Ready Gate:** On first visit (`localStorage` empty), `ensureClientIdReady()` awaits `POST /client/register` once before any API request sends `X-Client-Id`, preventing orphaned ghost UUIDs.
- **Error Handling:** `lib/api/http.ts` parses backend `{ "error": "..." }` JSON payloads and `lib/api/client.ts` throws `ApiError` (created via `createApiError` + narrowed with `isApiError`, no `class`).
- **XSS Protection:** `RichHtml.svelte` sanitizes HTML via allowlist (`lib/utils/sanitize-html.ts`) and rewrites `/image/` sources safely; `NoteMarkdown.svelte` renders `marked.lexer` tokens purely via Svelte elements.
- **`localStorage` Keys:** `dump_client_id`, `dump_show_vi`, `dump_auto_submit_on_nav`, and `dump_mock_progress_v1` (mock mode only).

---

## 4. Development & Verification Commands

```powershell
Push-Location frontend
npm run dev      # Start Vite dev server
npm run check    # Run svelte-kit sync && svelte-check
npm run lint     # Run Prettier check && ESLint
npm run format   # Auto-format all files with Prettier
npm run build    # Build SSR & client production bundles
Pop-Location
```
