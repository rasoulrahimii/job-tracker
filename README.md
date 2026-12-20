# Job Tracker

A self-hosted tracker for job applications. It replaces the spreadsheet most job searches start in: every application, its status, the interviews and assignments along the way, and what was said, in one searchable place that runs on your own computer.

Built with [Laravel for Rust](https://laravel.com/rust), Inertia, React, TypeScript and Tailwind. Data lives in a single SQLite file.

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
- **Optional sign-in** with a password, and fingerprint or passkey sign-in on top (Touch ID, Face ID, Windows Hello, security keys).
- Light and dark themes.

## Requirements

- [Rust](https://rustup.rs) 1.99 or later
- [Node.js](https://nodejs.org) 22.18 or later
- Optional: the [Laravel CLI](https://laravel.com/rust/docs/installation), which gives you `laravel dev` and `laravel migrate`. Every command below also works as `cargo run -- <command>`.

## Getting started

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

The same importer runs from the command line:

```bash
cargo run -- applications:import applications.csv --category "Remote roles" --dry-run
cargo run -- applications:import applications.csv --category "Remote roles" --stale-after-days 60
```

`--dry-run` shows how the columns would be read. `--map "Column name=target"` overrides a guess, and `--stale-after-days` marks applications that are still waiting after that many days as No response. Run with `--help` for every option.

## Sign-in

The tracker starts without a login, which suits a tool that only listens on your own machine. To lock it, open **Settings → Sign-in** and set a username and password. After that you can add fingerprint or passkey sign-in from the same page.

Passkeys are tied to the address in `APP_URL`, and browsers only allow them on HTTPS or on `http://localhost`. Open the tracker at exactly that address (not `127.0.0.1`).

There is no password reset by email. If you are locked out, turn sign-in off from the command line and set a new password:

```bash
cargo run -- sign-in:disable
```

The tracker has a single owner account. It is not a multi-user application.

## Your data

Everything is in `storage/app/database.sqlite`. To back up, copy that file while the app is stopped, or use **Export CSV**. The file, uploads and `.env` are ignored by git.

If you expose the tracker beyond your own machine, turn sign-in on, serve it over HTTPS, and set `APP_ENV=production`, `APP_DEBUG=false` and `APP_URL` to the public address.

## Development

```bash
laravel dev          # or: npm run dev
```

This runs the server, rebuilds on changes to Rust files, and serves the frontend through Vite with hot reload.

```bash
cargo test                      # unit and feature tests, on an in-memory SQLite database
cargo clippy --all-targets      # lint Rust
cargo fmt                       # format Rust
npm run types:check             # TypeScript
npm run check                   # lint and format the frontend
```

Where things are:

| Path | What |
| --- | --- |
| `src/models/` | Applications, timeline events, categories, the owner account, passkeys |
| `src/http/handlers/` | One module per resource; `src/routes/web.rs` lists the routes |
| `src/actions/` | Status changes with timeline logging, and the importer |
| `src/support/` | Spreadsheet parsing and WebAuthn (passkey) verification |
| `src/console/` | The `applications:import` and `sign-in:disable` commands |
| `resources/js/pages/` | Inertia pages (React) |
| `database/migrations/` | Schema |
| `tests/` | Feature tests |

## License

MIT. See [LICENSE.md](LICENSE.md).

Created by [Rasoul Rahimi](https://github.com/rasoulrahimii).
