---
name: log-application
description: Record a job application the user just filled in or sent into their Job Tracker, reading the final answers from the open form in the browser. Works with the tracker's MCP server and with the browser version of the tracker. Use after apply-job, or when the user says they applied somewhere and wants it tracked.
---

# Log an application to Job Tracker

The user runs this after reviewing a form filled by `/apply-job`, ideally **before they submit** (so the form is still readable), or on the confirmation page if it shows the answers. It also works for an application they filled in by hand.

## 1. Find the application

- Look through the open browser tabs for the application form. If several look like forms, or none does, ask which one it is, or ask for the link.
- Read the **current** value of every field from the page (inputs, text areas, selects and rich-text editors, each with its label). What the user edited wins over what was drafted.
- If the form is gone (submitted, tab closed), fall back to the answers `/apply-job` reported earlier in this conversation, and say that you did. If there are none, ask the user to paste their answers.
- Get the job posting's text and details (company, position, location, work mode, salary range, posting URL, company website) from the posting page. Open it if needed.

If you have no browser tool, work from what is in the conversation and what the user pastes.

## 2. Build the application

Target: the user's **Job Tracker**. Its tools are `search_applications`, `get_application`, `add_application`, `update_application`, `add_timeline_event` and `list_categories`, and they are the same wherever the tracker runs. Use the first of these that is available:

1. **The MCP server** (`job-tracker`), when the user runs the tracker as a server. Load the tools with ToolSearch if they are deferred.
2. **The tracker's page**, when the user keeps the tracker in their browser. Open the tracker's address (the one the user or their profile gives under "Job Tracker address", otherwise `https://rasoulrahimii.github.io/job-tracker/`) in a tab of the *same browser the user uses it in*: their data lives in that browser and nowhere else. Call the tools from the page with your browser tool's JavaScript: `await window.jobTracker.call('add_application', { company_name: 'Acme', position: 'Engineer' })`. It answers `{ ok: true, result }` or `{ ok: false, error }`, and `window.jobTracker.tools` lists every tool with its arguments. The tool names and arguments below apply unchanged.
3. **The tracker's form**, if you can open the tracker's page but cannot run JavaScript in it. Open `<tracker address>/applications/create` (for the browser version, `<tracker address>#/applications/create`), fill in the form with the values below, and leave the **Add application** button for the user to click.

If none of these is possible, stop and tell the user how to make the tracker reachable: register its MCP server (the tracker's README explains how, under "Using it from an AI assistant"), or open the browser version in the browser this assistant controls. Do not record the application anywhere else instead.

| Field | What to put |
|---|---|
| `company_name` | The company's name. If the posting is under a brand or a parent company, give both, such as `Acme (Globex)` |
| `position` | The exact title from the posting |
| `category` | See below |
| `status` | `applied`, unless `apply-job` asked for `saved` because it has not submitted yet |
| `applied_on` | Today, as `YYYY-MM-DD`. Leave it out when the status is `saved` |
| `location` | The city or country. Leave it out if the role is simply remote |
| `work_mode` | `remote`, `hybrid` or `onsite`, as the posting says |
| `job_url` | The posting's URL |
| `company_website` | The company's homepage |
| `salary` | The range from the posting, as written, then what the user asked for, such as `€60,000–€80,000 · asked for 70k`. If the posting gives no range, only what they asked for |
| `source` | Where the job was found, if known: a job board, the careers page, a referral |
| `notes` | The start date given, if the form asked. Then every question on the form and its answer, except the cover letter: the question on one line, the answer below it, a blank line between pairs. Then anything notable: the recruiter's name, the contract type, requirements the user does not meet. If no cover letter was needed, or it went in as a file, say so in one line |
| `cover_letter` | The full cover letter or motivation text, if there was one. Otherwise leave it out |
| `job_description` | The plain text of the posting, without navigation and footer clutter. Postings disappear, so keep all of it |

**Category.** Use the one the user names. Otherwise use the category from their profile, if `/apply-job` read one in this conversation. Otherwise call `list_categories`: with one category, use it; with several, ask which, suggesting the one their most recent application is in; with none, leave it out.

Show the user the application before saving, briefly: company, position, location, work mode, salary and date on a line, plus how many questions and answers went into the notes.

## 3. Save it in the tracker

1. Look for it first: `search_applications` with the company name as `query`.
   - If the company is there as a placeholder (status `saved`, or most fields empty), **fill that one**: `update_application` with its `id`, setting `status` to `applied` and `applied_on` to today.
   - If an application for the same company *and* position is already filled in, ask before adding a second one.
   - Otherwise add a new one with `add_application`.
2. Send long texts whole. Notes, cover letter and posting text go in as they are, line breaks included.
3. Verify: call `get_application` with the returned `id`. Check the company, date, position and category, and that the notes, cover letter and posting text are complete, by comparing their first and last lines with what you sent. Fix anything that is off with `update_application`.

Later news about an application (an interview, an assignment, an offer, a rejection) is recorded with `add_timeline_event`, which also moves the status along. It does not belong in the notes.

## 4. Report

One or two lines: the application's link in the tracker (the `url` the tool returns), and anything left blank, such as a salary range the posting did not give.

Do not change other applications and never delete anything. This skill never submits the application form: when `apply-job` runs it before submitting (`--force --log`), the submitting is `apply-job`'s step, under its own rules.
