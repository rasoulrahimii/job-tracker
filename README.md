<h1 align="center">Job Tracker</h1>

<p align="center">
  <b>Your whole job search in one place.</b><br>
  Every application, interview and follow-up, instead of a spreadsheet you stop updating.
</p>

<p align="center">
  <a href="https://rasoulrahimii.github.io/job-tracker/"><b>Open it in your browser →</b></a>
</p>

<p align="center">No install. No account. Your data never leaves your device.</p>

<p align="center">
  <a href="https://github.com/rasoulrahimii/job-tracker/stargazers"><img src="https://img.shields.io/github/stars/rasoulrahimii/job-tracker?style=flat&logo=github&label=Star&color=f5c518" alt="Star this project on GitHub"></a>
  <a href="LICENSE.md"><img src="https://img.shields.io/badge/license-MIT-2f6f4f" alt="MIT license"></a>
  <a href="https://github.com/rasoulrahimii/job-tracker/actions/workflows/ci.yml"><img src="https://github.com/rasoulrahimii/job-tracker/actions/workflows/ci.yml/badge.svg" alt="Tests"></a>
</p>

<a href="https://rasoulrahimii.github.io/job-tracker/">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/applications-dark.webp">
    <img src=".github/screenshots/applications-light.webp" alt="The applications list: what is coming up, what to follow up on, every stage of the search as a line with stops, and each application's place on it" width="100%">
  </picture>
</a>

## Three ways to use it

| | | Setup |
| --- | --- | --- |
| **[In your browser](#1-in-your-browser)** | Open a link and start. Everything stays in your browser. | None |
| **[With Claude](#2-with-claude)** | Claude fills application forms for you and keeps the tracker up to date. | Two commands |
| **[On your own machine](#3-on-your-own-machine)** | Your data in a file you control, with sign-in and an MCP server for any assistant. | Clone and run |

Use one, or all three together.

### 1. In your browser

**[rasoulrahimii.github.io/job-tracker](https://rasoulrahimii.github.io/job-tracker/)**

- **Private.** The site is static files with no server behind it, so nothing you type is sent anywhere.
- **Instant.** Add an application, import your spreadsheet, or load sample data with one click to look around.
- **Yours.** Download everything as one backup file and restore it in any browser.

Your data lives in that one browser on that one device, and clearing the site's data erases it. Back up from **Settings** now and then; the tracker reminds you.

### 2. With Claude

Install the skills. You don't need to clone anything:

```bash
claude plugin marketplace add rasoulrahimii/job-tracker
```

```bash
claude plugin install job-tracker@job-tracker
```

On claude.ai or in the desktop app: **Customize → Plugins → Add → Add marketplace**, then enter `rasoulrahimii/job-tracker`.

Then just ask:

| You say | Claude does |
| --- | --- |
| `/apply-job <link to the form>` | Researches the company, drafts answers in your voice, and fills the form in your browser. You review and submit. |
| `/log-application` | Reads what you sent and records it: details, your answers, the cover letter and a copy of the posting. |
| "I have an interview at Acme on Thursday" | Adds it to that application's timeline and moves it to Interviewing. |
| "What should I follow up on?" | Goes through your open applications and names the ones that are due or have gone quiet. |

Two things to set up once:

- **Your profile**, so answers sound like you. Copy [profile.example.md](plugin/skills/apply-job/profile.example.md) to `~/.job-tracker/profile.md` and fill it in.
- **A way to reach your tracker.** For the browser version, Claude has to control the browser you keep the tracker in, for example with [Claude in Chrome](https://claude.com/chrome). If you run the server, register its [MCP server](#connect-an-assistant-mcp) instead.

<details>
<summary>Letting <code>apply-job</code> do more</summary>

<br>

By default it never submits, uploads files or ticks consent boxes. Only you can switch on more, by typing a flag when you start it:

| You type | What happens |
| --- | --- |
| `/apply-job <link>` | Fills the form and leaves it open for you to review and submit. |
| `/apply-job <link> --log` | Fills the form and records the application in the tracker. Does not submit. |
| `/apply-job <link> --force` | Fills the form, attaches the CV your profile names, ticks the acknowledgements the form requires, and submits. |
| `/apply-job <link> --force --log` | Records the application first (a submitted form can no longer be read), submits, then marks it as applied. |

Installed as a plugin, the command is `/job-tracker:apply-job`; the flags are the same.

With `--force` the assistant sends an application in your name without you reading it first. It still stops, leaving the form filled, when something is not covered by your profile, and it never signs in, creates accounts, solves a CAPTCHA, or enters payment or ID details. Your assistant's own rules may also have it ask you once before it submits.

It will not fill a form from the example profile, because the person in it is made up. Where Claude cannot read your files, attach your profile to the conversation.

</details>

### 3. On your own machine

Run the server when you want the data in a SQLite file you control, sign-in, or an MCP server that any assistant can use.

```bash
git clone https://github.com/rasoulrahimii/job-tracker.git
cd job-tracker
npm install
cargo run -- key:generate
cargo run -- migrate
npm run build
cargo run
```

Open <http://localhost:8000>. You need [Rust](https://rustup.rs) 1.99 or later and [Node.js](https://nodejs.org) 22.18 or later. To look around with made-up data first, run `cargo run -- db:seed`; it only fills an empty tracker.

<details>
<summary>Without Rust or Node: download a release</summary>

<br>

Each [release](https://github.com/rasoulrahimii/job-tracker/releases) has an archive for Linux (x86-64) and macOS (Apple silicon) with the tracker already built. Unpack it and, in that folder:

```bash
./job-tracker key:generate
```

```bash
./job-tracker migrate
```

```bash
./job-tracker
```

Then open <http://localhost:8000>. The archives are not signed, so macOS may refuse to open the program the first time; building from source avoids that.

</details>

#### Connect an assistant (MCP)

The server includes a [Model Context Protocol](https://modelcontextprotocol.io) server, so Claude and other assistants can search and update your tracker: "log the application I just sent to Acme", "what did we discuss in the Globex interview?".

```bash
cargo build --release
```

```bash
claude mcp add --scope user job-tracker -- sh -c 'cd /path/to/job-tracker && exec ./target/release/job-tracker mcp:serve'
```

Replace the path with where the tracker lives. The assistant gets seven tools: search applications, read one in full, add and update applications, add timeline events, list categories and read the insights. It cannot delete anything.

<details>
<summary>Claude Desktop, other clients, and what to know</summary>

<br>

Clients that take a JSON config:

```json
{
    "mcpServers": {
        "job-tracker": {
            "command": "sh",
            "args": ["-c", "cd /path/to/job-tracker && exec ./target/release/job-tracker mcp:serve"]
        }
    }
}
```

- The `cd` matters: the tracker finds `.env` and its database relative to its own folder. From a release archive the command is `./job-tracker mcp:serve` in the unpacked folder.
- It works whether or not the web server is running; both read the same SQLite file.
- It reads the database file directly, so sign-in does not apply to it. Anyone who can run commands as you on this machine can already read that file.
- Links it gives to applications use `APP_URL`.

</details>

## What you get

**Every application keeps its whole story.** Stage, salary, notes, cover letter, a copy of the posting, and a timeline of every call, interview and assignment.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/application-dark.webp">
  <img src=".github/screenshots/application-light.webp" alt="One application: its stage on the line, its details, the job posting and a timeline of interviews" width="100%">
</picture>

**A board to move things along.** Drag an application from one stage to the next.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/board-dark.webp">
  <img src=".github/screenshots/board-light.webp" alt="The board: one column per stage, with applications as cards" width="100%">
</picture>

**Numbers that tell you what is working.** Response rate, how far applications get, and how each search is doing.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/screenshots/insights-dark.webp">
  <img src=".github/screenshots/insights-light.webp" alt="Insights: how many applications heard back and reached an interview, the funnel, and where they stand now" width="100%">
</picture>

And the rest:

- **Save a job from its posting.** A bookmark reads the job page you are on and opens a new application with the company, position, location, salary and posting text filled in.
- **Search everything**, including notes, cover letters, posting text and timeline entries. `/` to search, `⌘K` to jump anywhere, `N` for a new application.
- **Reminders** for follow-up dates and upcoming interviews.
- **"You have applied here before."** Type a company you already track and see how it went last time.
- **Categories** for separate searches or markets.
- **Import your spreadsheet** (CSV) with column mapping, and export everything back.
- **Backup and restore** as one file.
- **Light and dark themes.**

## Good to know

<details>
<summary><b>Importing a spreadsheet</b></summary>

<br>

Export each sheet or tab as CSV (in Google Sheets: File → Download → Comma-separated values), then use **Import** in the app. You choose what each column means; the guesses come from the column names.

The importer understands:

- cells with line breaks, and several dates in one cell (the first is the applied date, the rest become "Applied again" timeline entries);
- most date formats (`Apr 11, 2024`, `2024/04/11`, `11 Apr 2024`, `4/11/2024`);
- date columns that become timeline entries, such as "HR interview" or "Technical interview";
- a result or outcome column: "Rejected on Oct 12" sets the status to Rejected and adds a dated timeline entry;
- work mode from cells like "Fully remote" or "Hybrid".

With the server, the same importer runs from the command line:

```bash
cargo run -- applications:import applications.csv --category "Remote roles" --dry-run
cargo run -- applications:import applications.csv --category "Remote roles" --stale-after-days 60
```

`--dry-run` shows how the columns would be read. `--map "Column name=target"` overrides a guess, and `--stale-after-days` marks applications that are still waiting after that many days as No response. Run with `--help` for every option.

</details>

<details>
<summary><b>Sign-in and your data on the server</b></summary>

<br>

The server starts without a login, which suits a tool that only listens on your own machine. To lock it, open **Settings → Sign-in** and set a username and password. After that you can add fingerprint or passkey sign-in (Touch ID, Face ID, Windows Hello, security keys) from the same page.

Passkeys are tied to the address in `APP_URL`, and browsers only allow them on HTTPS or on `http://localhost`. Open the tracker at exactly that address (not `127.0.0.1`).

There is no password reset by email. If you are locked out, turn sign-in off from the command line and set a new password:

```bash
cargo run -- sign-in:disable
```

The tracker has a single owner account. It is not a multi-user application.

Everything is in `storage/app/database.sqlite`. To back up, copy that file while the app is stopped, or use **Export CSV**. The file, uploads and `.env` are ignored by git.

If you expose the tracker beyond your own machine, turn sign-in on, serve it over HTTPS, and set `APP_ENV=production`, `APP_DEBUG=false` and `APP_URL` to the public address.

</details>

<details>
<summary><b>How an assistant reaches the browser version</b></summary>

<br>

A browser tab cannot accept connections, so there is no MCP server to register. Instead the page offers the same seven tools to an assistant that is working in that browser, such as Claude in Chrome:

- **From the page's JavaScript.** `await window.jobTracker.call('search_applications', { query: 'acme' })` answers `{ ok: true, result }` or `{ ok: false, error }`. `window.jobTracker.tools` lists every tool with its arguments, and the page on screen refreshes when a tool changes something.
- **Through WebMCP**, where the browser has it. The page registers the tools with the browser's model context, so a built-in assistant finds them without being told. Browsers are still experimenting with this API and it may change; it has not been tested against a shipping browser.

The assistant has to use the same browser profile you keep the tracker in, because that is where the data is. Nothing leaves the tab either way.

</details>

## Development

The rules of the tracker are written in Rust once and used both ways: compiled natively behind the server ([Laravel for Rust](https://laravel.com/rust), SQLite), and compiled to WebAssembly for the browser. The interface is Inertia, React, TypeScript and Tailwind.

```bash
laravel dev          # the server version, with hot reload (or: npm run dev)
npm run dev:web      # the browser version, with hot reload
```

The optional [Laravel CLI](https://laravel.com/rust/docs/installation) gives you `laravel dev` and `laravel migrate`; every command also works as `cargo run -- <command>`. `npm run dev:web` and `npm run build:web` compile the Rust backend to WebAssembly first, which needs the `wasm32-unknown-unknown` target:

```bash
rustup target add wasm32-unknown-unknown
```

`npm run build:web` writes the static site to `dist/`. Pushing to `main` builds and publishes it with GitHub Pages (`.github/workflows/pages.yml`); in a fork, set Pages to use GitHub Actions as its source. Pushing a tag such as `v0.2.0` builds the downloadable archives and attaches them to a release (`.github/workflows/release.yml`).

```bash
cargo test --workspace                      # unit and feature tests
cargo clippy --workspace --all-targets      # lint Rust
cargo fmt --all                             # format Rust
npm run types:check                         # TypeScript
npm run check                               # lint and format the frontend
```

<details>
<summary>Where things are, and how the browser version works</summary>

<br>

| Path | What |
| --- | --- |
| `crates/core/` | The rules, with no framework or database: statuses, timeline rules, spreadsheet parsing, import, insights, CSV export, and the definitions of the assistant's tools. Used by both builds. |
| `crates/web/` | The browser's backend: an in-memory store, request handlers and the assistant's tools, compiled to WebAssembly. |
| `src/` | The server: models, handlers (`src/routes/web.rs` lists the routes), sign-in and passkeys, console commands, and the MCP server (`src/mcp/`). |
| `resources/js/pages/` | The pages (React), shared by both builds. |
| `resources/js/web/` | What replaces the server in the browser: the WebAssembly loader, IndexedDB storage, a stand-in for Inertia, and what offers the tools to an assistant. |
| `resources/css/app.css` | The look: colours, the two typefaces, and the highlighter stroke used for whatever needs attention. |
| `database/migrations/` | The server's schema. |
| `plugin/` | Skills for people using the tracker with Claude, packaged as a plugin and listed in `.claude-plugin/marketplace.json`. Raise `version` in its `plugin.json` when a skill changes, or installed copies stay as they are. |
| `tests/`, `crates/*/tests/` | Feature tests. |

The pages are written for Inertia: they ask a server for a page and get back a component name and its data. In the browser build, `@inertiajs/react` is swapped for a small layer that sends the same requests to the Rust backend running as WebAssembly in the tab. The backend answers from memory and reports which records changed; the page writes those to IndexedDB. On the next visit the stored records are loaded back into the backend.

</details>

## Star this project

If Job Tracker saves you a spreadsheet, **[give it a star ⭐](https://github.com/rasoulrahimii/job-tracker)**. It costs a click and is how other people looking for work find it. Ideas and bug reports are welcome in the [issues](https://github.com/rasoulrahimii/job-tracker/issues).

## License

MIT. See [LICENSE.md](LICENSE.md).

Created by [Rasoul Rahimi](https://github.com/rasoulrahimii).
