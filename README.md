# Job Tracker

A tracker for job applications. It replaces the spreadsheet most job searches start in: every application, its status, the interviews and assignments along the way, and what was said, in one searchable place.

**[Open it in your browser](https://rasoulrahimii.github.io/job-tracker/).** There is nothing to install and no account. Everything you enter is stored in your own browser and never leaves your device.

![The applications list: every stage of the search as a line with stops, and each application's place on it](.github/screenshots/applications.jpg)

![One application: its stage, details, notes and timeline](.github/screenshots/application.jpg)

You can also [run it yourself](#running-it-yourself) as a small server with a SQLite file, which adds sign-in and keeps the data outside the browser.

The rules of the tracker are written in Rust once and used both ways: compiled natively behind the server ([Laravel for Rust](https://laravel.com/rust)), and compiled to WebAssembly for the browser. The interface is Inertia, React, TypeScript and Tailwind.

## What it does

- **Applications** with the fields a job search needs: company, position, status, category, applied date, location, work mode, salary, visa sponsorship, job posting link, company website, where you found it, notes, cover letter, and a copy of the job posting.
- **Search** across everything, including notes, cover letters, job posting text and timeline entries. Press `/` to start typing, `⌘K` (or `Ctrl K`) to jump anywhere, and `N` for a new application.
- **Stages** from Saved to Accepted, drawn as a line with stops, plus Rejected, Withdrawn and No response. Click a stop to see who is waiting there; change an application's stage from the list, the board or its own page.
- **Save a job from its posting**: a bookmark that reads the job page you are on and opens a new application with the company, position, location, salary and posting text filled in. Set it up under Settings.
- **"You have applied here before"**: typing a company you already track shows the earlier applications and how they ended.
- **Timeline** per application: recruiter contact, HR calls, technical interviews, assignments, offers, rejections and notes, each with a date and free text. Adding an interview moves the application to Interviewing; adding a rejection closes it.
- **Categories** you define, for separate job searches or markets.
- **Board** view with drag and drop between statuses.
- **Insights**: response rate, funnel, applications per month, and how each category is doing.
- **Reminders** for follow-up dates and upcoming interviews.
- **Import** from a spreadsheet (CSV) with column mapping, and **export** everything back to CSV.
- **Backup and restore** of everything as one file. The browser version reminds you when the last backup is getting old.
- **AI assistant access**: Claude and other assistants can search and update the tracker, through an MCP server when you run the server and from the page itself in the browser version.
- **Optional sign-in** when you run the server: a password, and fingerprint or passkey sign-in on top (Touch ID, Face ID, Windows Hello, security keys).
- Light and dark themes.

## Using it in the browser

Open <https://rasoulrahimii.github.io/job-tracker/> and start adding applications, import a spreadsheet, or load the sample data to look around.

What to know about browser storage:

- The data lives in this one browser on this one device. Another browser, another device or a private window starts empty.
- Clearing the site's data deletes it, and some browsers clear data for sites you haven't visited in a while. Use **Settings → Download a backup** regularly; **Restore a backup** brings everything back, here or on another device.
- Nothing is sent anywhere. The page is static files; there is no server behind it.

## Running it yourself

Run the server version when you want the data in a file you control, sign-in, or one tracker reachable from several devices.

### From a release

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

Then open <http://localhost:8000>. Neither Rust nor Node is needed. The archives are not signed, so macOS may refuse to open the program the first time; building from source avoids that.

### From source

Requirements:

- [Rust](https://rustup.rs) 1.99 or later
- [Node.js](https://nodejs.org) 22.18 or later
- Optional: the [Laravel CLI](https://laravel.com/rust/docs/installation), which gives you `laravel dev` and `laravel migrate`. Every command below also works as `cargo run -- <command>`.

```bash
git clone https://github.com/rasoulrahimii/job-tracker.git
cd job-tracker
npm install
cargo run -- key:generate
cargo run -- migrate
npm run build
cargo run
```

`key:generate` creates `.env` from `.env.example`. Then open <http://localhost:8000>.

To look around with made-up data first:

```bash
cargo run -- db:seed
```

The seeder only fills an empty tracker; it never touches existing applications.

## Importing a spreadsheet

Export each sheet or tab as CSV (in Google Sheets: File → Download → Comma-separated values), then use **Import** in the app. You choose what each column means; the guesses come from the column names.

The importer understands:

- cells with line breaks, and several dates in one cell (the first is the applied date, the rest become "Applied again" timeline entries);
- most date formats (`Apr 11, 2024`, `2024/04/11`, `11 Apr 2024`, `4/11/2024`);
- date columns that become timeline entries, such as "HR interview" or "Technical interview";
- a result or outcome column: "Rejected on Oct 12" sets the status to Rejected and adds a dated timeline entry;
- work mode from cells like "Fully remote" or "Hybrid".

With the server version, the same importer runs from the command line:

```bash
cargo run -- applications:import applications.csv --category "Remote roles" --dry-run
cargo run -- applications:import applications.csv --category "Remote roles" --stale-after-days 60
```

`--dry-run` shows how the columns would be read. `--map "Column name=target"` overrides a guess, and `--stale-after-days` marks applications that are still waiting after that many days as No response. Run with `--help` for every option.

## Sign-in

Sign-in belongs to the server version; the browser version has no server to sign in to. The server starts without a login, which suits a tool that only listens on your own machine. To lock it, open **Settings → Sign-in** and set a username and password. After that you can add fingerprint or passkey sign-in from the same page.

Passkeys are tied to the address in `APP_URL`, and browsers only allow them on HTTPS or on `http://localhost`. Open the tracker at exactly that address (not `127.0.0.1`).

There is no password reset by email. If you are locked out, turn sign-in off from the command line and set a new password:

```bash
cargo run -- sign-in:disable
```

The tracker has a single owner account. It is not a multi-user application.

## Using it from an AI assistant

An assistant such as Claude can work with your tracker: "log the application I just sent to Acme", "what did we discuss in the Globex interview?", "which applications should I follow up on?".

It gets seven tools: search applications, read one in full, add and update applications, add timeline events (interviews, assignments, offers, rejections, notes), list categories and read the insights. It cannot delete anything. The tools are the same in both versions; how the assistant reaches them differs.

### With the server (MCP)

The server version includes a [Model Context Protocol](https://modelcontextprotocol.io) server. The assistant starts it itself, as a local process:

```bash
cargo build --release
```

Then register this command with your assistant, replacing the path with where you cloned the tracker:

```bash
sh -c 'cd /path/to/job-tracker && exec ./target/release/job-tracker mcp:serve'
```

The `cd` matters: the tracker finds `.env` and its database relative to its own folder.

- **Claude Code:** `claude mcp add --scope user job-tracker -- sh -c 'cd /path/to/job-tracker && exec ./target/release/job-tracker mcp:serve'`
- **Claude Desktop and other clients that take a JSON config:**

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

Things to know:

- It works whether or not the web server is running; both read the same SQLite file.
- It reads the database file directly, so sign-in does not apply to it. Anyone who can run commands as you on this machine can already read that file.
- Links it gives to applications use `APP_URL`.

### With the browser version

A browser tab cannot accept connections, so there is no MCP server to register. Instead the page offers the same tools to an assistant that is working in that browser, such as Claude in Chrome:

- **From the page's JavaScript.** `await window.jobTracker.call('search_applications', { query: 'acme' })` answers `{ ok: true, result }` or `{ ok: false, error }`. `window.jobTracker.tools` lists every tool with its arguments, and the page on screen refreshes when a tool changes something.
- **Through WebMCP**, where the browser has it. The page registers the tools with the browser's model context, so a built-in assistant finds them without being told. Browsers are still experimenting with this API and it may change; it has not been tested against a shipping browser.

The assistant has to use the same browser profile you keep the tracker in, because that is where the data is. Nothing leaves the tab either way.

### Skills for Claude

Three [skills](https://code.claude.com/docs/en/skills) come as a plugin, so you can use them without cloning this repository:

- **`track-applications`**: "I have an interview at Acme on Thursday", "what should I follow up on?".
- **`apply-job`**: give it a link to an application form. It researches the company, drafts answers in your voice from your profile and your past applications in the tracker, and fills the form in your browser. By default it never submits, uploads files or ticks consent boxes; those stay with you.
- **`log-application`**: run it after reviewing the form. It reads your final answers from the open tab and records the application in the tracker: details, questions and answers, cover letter and a copy of the posting.

In Claude Code:

```bash
claude plugin marketplace add rasoulrahimii/job-tracker
```

```bash
claude plugin install job-tracker@job-tracker
```

On claude.ai or in the desktop app, open **Customize → Plugins**, choose **Add → Add marketplace** and enter `rasoulrahimii/job-tracker`.

The skills use the browser version at <https://rasoulrahimii.github.io/job-tracker/> unless you say otherwise, or the MCP server (above) if you run the server. The plugin does not install or register the server. For the browser version, Claude has to control the browser you keep the tracker in, for example with [Claude in Chrome](https://claude.com/chrome); a chat without a browser cannot reach your data.

`apply-job` needs your profile: contact details, standard answers, writing style and work history. Copy [profile.example.md](plugin/skills/apply-job/profile.example.md) to `~/.job-tracker/profile.md` and fill it in, or attach your copy to the conversation where Claude cannot read your files. It will not fill a form from the example, because the person in it is made up.

`apply-job` has three opt-in modes, which only you can switch on by typing them when you start it:

| You type | What happens |
| --- | --- |
| `/apply-job <link>` | Fills the form and leaves it open for you to review and submit. |
| `/apply-job <link> --log` | Fills the form and records the application in the tracker. Does not submit. |
| `/apply-job <link> --force` | Fills the form, attaches the CV your profile names, ticks the acknowledgements the form requires, and submits. |
| `/apply-job <link> --force --log` | Records the application first (a submitted form can no longer be read), submits, then marks it as applied. |

Installed as a plugin, the command is `/job-tracker:apply-job`; the flags are the same.

With `--force` the assistant sends an application in your name without you reading it first. It still stops, leaving the form filled, when something is not covered by your profile, and it never signs in, creates accounts, solves a CAPTCHA, or enters payment or ID details. Your assistant's own rules may also have it ask you once before it submits.

## Your data

In the browser version, see [Using it in the browser](#using-it-in-the-browser). With the server, everything is in `storage/app/database.sqlite`. To back up, copy that file while the app is stopped, or use **Export CSV**. The file, uploads and `.env` are ignored by git.

If you expose the tracker beyond your own machine, turn sign-in on, serve it over HTTPS, and set `APP_ENV=production`, `APP_DEBUG=false` and `APP_URL` to the public address.

## Development

```bash
laravel dev          # the server version, with hot reload (or: npm run dev)
npm run dev:web      # the browser version, with hot reload
```

`npm run dev:web` and `npm run build:web` compile the Rust backend to WebAssembly first, which needs the `wasm32-unknown-unknown` target:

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

Where things are:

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

### How the browser version works

The pages are written for Inertia: they ask a server for a page and get back a component name and its data. In the browser build, `@inertiajs/react` is swapped for a small layer that sends the same requests to the Rust backend running as WebAssembly in the tab. The backend answers from memory and reports which records changed; the page writes those to IndexedDB. On the next visit the stored records are loaded back into the backend.

## License

MIT. See [LICENSE.md](LICENSE.md).

Created by [Rasoul Rahimi](https://github.com/rasoulrahimii).
