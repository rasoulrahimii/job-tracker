# Job Tracker

A tracker for job applications. It replaces the spreadsheet most job searches start in: every application, its status, the interviews and assignments along the way, and what was said, in one searchable place.

**[Open it in your browser →](https://rasoulrahimii.github.io/job-tracker/)** There is nothing to install and no account. Everything you enter is stored in your own browser and never leaves your device.

You can also [run it yourself](#running-it-yourself) as a small server with a SQLite file, which adds sign-in and keeps the data outside the browser.

The rules of the tracker are written in Rust once and used both ways: compiled natively behind the server ([Laravel for Rust](https://laravel.com/rust)), and compiled to WebAssembly for the browser. The interface is Inertia, React, TypeScript and Tailwind.

## What it does

- **Applications** with the fields a job search needs: company, position, status, category, applied date, location, work mode, salary, visa sponsorship, job posting link, company website, where you found it, notes, cover letter, and a copy of the job posting.
- **Search** across everything, including notes, cover letters, job posting text and timeline entries. Press `/` to start typing.
- **Statuses** from Saved to Offer, plus Accepted, Rejected, Withdrawn and No response. Change one from the list, the board or the application page.
- **Timeline** per application: recruiter contact, HR calls, technical interviews, assignments, offers, rejections and notes, each with a date and free text. Adding an interview moves the application to Interviewing; adding a rejection closes it.
- **Categories** you define, for separate job searches or markets.
- **Board** view with drag and drop between statuses.
- **Insights**: response rate, funnel, applications per month, and how each category is doing.
- **Reminders** for follow-up dates and upcoming interviews.
- **Import** from a spreadsheet (CSV) with column mapping, and **export** everything back to CSV.
- **Backup and restore** of everything as one file.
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

`npm run build:web` writes the static site to `dist/`. Pushing to `main` builds and publishes it with GitHub Pages (`.github/workflows/pages.yml`); in a fork, set Pages to use GitHub Actions as its source.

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
| `crates/core/` | The rules, with no framework or database: statuses, timeline rules, spreadsheet parsing, import, insights, CSV export. Used by both builds. |
| `crates/web/` | The browser's backend: an in-memory store and request handlers, compiled to WebAssembly. |
| `src/` | The server: models, handlers (`src/routes/web.rs` lists the routes), sign-in and passkeys, console commands. |
| `resources/js/pages/` | The pages (React), shared by both builds. |
| `resources/js/web/` | What replaces the server in the browser: the WebAssembly loader, IndexedDB storage, and a stand-in for Inertia. |
| `database/migrations/` | The server's schema. |
| `tests/`, `crates/*/tests/` | Feature tests. |

### How the browser version works

The pages are written for Inertia: they ask a server for a page and get back a component name and its data. In the browser build, `@inertiajs/react` is swapped for a small layer that sends the same requests to the Rust backend running as WebAssembly in the tab. The backend answers from memory and reports which records changed; the page writes those to IndexedDB. On the next visit the stored records are loaded back into the backend.

## License

MIT. See [LICENSE.md](LICENSE.md).

Created by [Rasoul Rahimi](https://github.com/rasoulrahimii).
