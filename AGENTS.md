# Job Tracker

A job application tracker that ships two ways from one codebase: a self-hosted server (Laravel for Rust, SQLite) and a browser-only static site (the same Rust rules compiled to WebAssembly, data in IndexedDB), both with the same Inertia + React + TypeScript + Tailwind pages. It is an open-source project, so nothing personal belongs in the repository: no real applications, names or credentials in code, tests, seeders or docs. Demo and test data use invented companies.

## Project Layout

- `crates/core/` — Framework-free rules shared by both builds: `Status`/`WorkMode`/`EventKind`, timeline rules, attached files (`attachments.rs`: limits, names, which types may open in the browser), spreadsheet parsing, import drafting, insights, CSV export, demo data, and `tools.rs`, the names and arguments of the assistant's tools. Change behaviour here first; it must keep compiling for `wasm32-unknown-unknown` (no clock, no randomness, no I/O).
- `crates/web/` — The browser's backend: in-memory `Store`, `App::handle`, which answers the same routes as the server with the same page names and props, and `App::tool` (`tools.rs`), which carries out the assistant's tools through those routes. Built as WebAssembly by `npm run build:wasm`.
- `src/app.rs` — Server configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/web.rs` — Every server route. All pages sit behind the `require_owner` middleware, which only asks for a sign-in once an owner account exists.
- `src/http/handlers/` — Server request handlers organized by resource.
- `src/models/` — `JobApplication`, `TimelineEvent`, `Attachment` (its bytes are in `AttachmentContent`, in the same database), `Category`, `User` (the single owner), `Passkey`.
- `src/actions/` — Status changes with timeline logging, and persisting imported drafts.
- `src/support/` — WebAuthn verification, and conversions between the framework's dates and the core crate's `Day`.
- `src/console/` — Console commands (`applications:import`, `sign-in:disable`, `mcp:serve`).
- `src/mcp/` — The MCP server: `mod.rs` speaks JSON-RPC over stdin/stdout (nothing else may be written to stdout while it runs), `tools.rs` defines what an assistant can do. Tools return errors the assistant can act on as text, never internal details.
- `database/migrations/`, `database/seeders/` — Server schema and demo data.
- `resources/js/pages/` — Page components, shared by both builds; shared pieces live in `resources/js/components/`, `layouts/` and `lib/`. Pages read the shared `storage` prop (`'server'` or `'browser'`) where the two builds differ.
- `resources/js/web/` — Browser-build only: the WebAssembly loader, IndexedDB storage, `files.ts` (attached files, which never enter WebAssembly), `inertia.tsx`, which stands in for `@inertiajs/react` (aliased in `vite.web.config.ts`), and `assistant.ts`, which offers the tools as `window.jobTracker` and through WebMCP.
- `resources/css/app.css` — The design tokens. `accent` is the pen (links, focus, selection). `marker` is the highlighter: the `mark` utility goes on the current place in the navigation, the selected stage, and things that are due, and nowhere else. Headings and large figures use the `display` utility. Status colours come from `resources/js/lib/statuses.ts`; the stage line lives in `resources/js/components/track.tsx`.
- `plugin/` — Skills for people who use the tracker with Claude (`apply-job`, `log-application`, `track-applications`), in `plugin/skills/`, published as a plugin that `.claude-plugin/marketplace.json` lists; raise `version` in `plugin/.claude-plugin/plugin.json` when one changes. They are shipped to users, not instructions for working on this codebase (those are under `.agents/skills/`). They must stay free of personal details: anything about the applicant comes from a profile the user creates from `profile.example.md` and keeps outside the repository. The tools are defined once, in `crates/core/src/tools.rs`, and implemented twice: `src/mcp/tools.rs` for the server and `crates/web/src/tools.rs` for the browser. A change to a tool's name, arguments or result must be made in all three, and in the skills.
- `tests/` — Server feature tests (`#[laravel::test]`) on in-memory SQLite. `crates/web/tests/` drives the browser backend the same way the page does.

A change to what a page receives, or to a route, must be made in both `src/http/handlers/` and `crates/web/src/app.rs`.

## Commands

- Run tests: `cargo test --workspace` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --workspace --all-targets`
- Format Rust: `cargo fmt --all`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)
- Build the browser-only site into `dist/`: `npm run build:web` (needs `rustup target add wasm32-unknown-unknown`)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
