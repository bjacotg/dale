# Dale — Project Specification

> **Living Specification** — Single source of truth for **Dale**, guiding a spec-driven development workflow. Features are specified here before implementation and their status is updated once implemented and verified.

Status legend:
- `[Implemented]` — Built, tested, and verified.
- `[Planned]` — Specified and ready for review / next implementation slice.
- `[Backlog]` — High-level direction; needs specification before implementation.

---

## 1. Vision & Principles

**Dale** is a simple, self-hosted Personal Relationship Manager (PRM) for keeping track of the people you care about—details about their lives, how they connect to one another, shared moments, and timely reminders to stay in touch.

### Core Principles
- **Private & self-hosted**: Data stays on your machine/server in a single SQLite database. Never a social network, never ad-supported, no telemetry.
- **Simple over enterprise**: Single-user by design. Prefer a small set of opinionated fields and workflows over dynamic schema engines, multi-vaults, or complex permissions.
- **Server-rendered first**: Fast HTML responses with progressive enhancement via Topcoat signals/shards, standard POST-Redirect-GET (`303 See Other`), and bookmarkable URL query parameters.
- **Small, reliable binary**: Written in Rust using well-maintained ecosystem crates, strict compiler/Clippy checks, and automated SQLite tests.

### Explicit Non-Goals
- Multi-tenant / multi-vault architecture.
- User-defined custom profile template engines.
- Possessions/asset inventory or debt/expense accounting.
- Contact directory replacement (email/phone live in your OS contacts app; Dale focuses on life context, relationships, and events).
- Full CardDAV server.

---

## 2. Architecture & Conventions

### Tech Stack
- **Language**: Rust (edition 2024).
- **Web Framework & UI**: [Topcoat](https://github.com/topcoat-rs/topcoat) (SSR views, routing, reactive signals/shards, Lucide icons, and vendored UI components) + Tailwind CSS v4.
- **Database & ORM**: SQLite via Toasty (with `jiff` feature for typed dates).
- **Dates**: `jiff` (`jiff::civil::Date`, local timezone via `Zoned::now()`).
- **Dev Environment & CI**: Nix flake + GitHub Actions.

### Configuration & Persistence
- **Single `.toml` config file via `--config <PATH>` (`-c`)** (`[Implemented]`):
  - Runtime settings live in one TOML file (see `dale.toml.example`) parsed with strict unknown-field rejection so typos fail fast at startup.
  - Future secrets (e.g. SMTP password, `ntfy` token) are referenced via `*_file` paths rather than inline secrets or scattered env vars.
  - When `--config` is omitted (e.g. under `topcoat dev`), Dale runs with seeded in-memory SQLite dev defaults and lets Topcoat manage dev server binding.
  - Sections: `[server]` (`host`, `port`), `[database]` (`url`, `seed`), `[reminders]` (`window_days`).
- **Build-time only**: `TAILWIND_PATH` points the build script to the Tailwind CSS v4 CLI binary. `[Implemented]`
- **Migrations**: Currently pushes schema automatically for rapid iteration; switch to versioned SQLite migrations before v1.0. `[Backlog]`

### UI & Component Conventions
- **Dedicated pages for creation flows**: Primary creation forms live on dedicated pages (`/friends/new`, `/events/new`) rather than global layout modals. `[Implemented]`
- **Dialogs for ephemeral overlays**: Reserve `dialog` modals for short, zero-validation interactions (quick search, delete confirmations). `[Implemented]`
- **Contextual inline forms**: Keep inline add forms only on detail pages (e.g. relationships and events on `/friend/{friend_id}`) where the parent entity is already in scope. `[Implemented]`
- **Vendored Topcoat UI components**: Manage `src/components/` via `topcoat ui add` / `topcoat ui remove`. Keep vendored components and `styles.css` unmodified from the registry unless customization is explicitly specified, and remove unused components promptly. `[Implemented]`

### HTTP Conventions
- Missing records or invalid IDs return `404 Not Found`; invalid form input returns `400 Bad Request`; successful mutations redirect via `303 See Other`. `[Implemented]`
- Any user-supplied `redirect` target must be restricted to local relative paths starting with `/` (and not `//`) to prevent open redirects. `[Planned]`

---

## 3. Domain Model

### 3.1 Friend
- **Fields**:
  - `first_name`, `nickname`, `last_name` — trimmed; at least one required. `[Implemented]`
  - `birthday` — optional ISO `YYYY-MM-DD` date. `[Implemented]`
  - `location` — optional. `[Implemented]`
  - `notes` — optional free-form text. `[Implemented]`
  - `contact_interval_days` — optional stay-in-touch cadence in days (`0` = disabled). `[Planned]`
- **Missing information**: Tracks empty `Birthday`, `Location`, and `Notes` (cadence is opt-in and never flagged as missing). `[Implemented]`

### 3.2 Relationship `[Implemented]`
- Connects two distinct friends (`friend_a`, `friend_b`) with a non-empty `kind` (`Friend`, `Partner`, `Spouse`, `Sibling`, `Parent`, `Child`, `Colleague`, `Roommate`, `Met through`) and optional `notes`.
- Displayed from both sides, inverting asymmetric labels (`Parent` <-> `Child`) automatically.
- Deleting a friend deletes its relationships.

### 3.3 Event `[Implemented]`
- Dated record attached to a friend: non-empty `title`, valid ISO `YYYY-MM-DD` `date`, `kind` (`Meeting`, `Call`, `Anniversary`, `Milestone`, `Gift`, `Trip`, `Other` `[Implemented]`, plus `Check-in` `[Planned]`), `recurring` (annual reminder flag), and optional `notes`.
- Ordered newest-first; deleting a friend deletes its events.

### 3.4 Tag `[Planned]`
- Flat, case-insensitive labels attached to friends (many-to-many).
- Normalized into a unique lowercase URL-safe slug so `"Close Friends"` and `"close friends"` map to the same tag; attaching an already-present tag is a no-op.
- Deleting a friend removes its tag links.

---

## 4. Functional Specifications

### 4.1 Friends `[Implemented]`
- **Create**: Dedicated `/friends/new` page -> `POST /friends` -> redirects to `/friend/{id}`.
- **View & Edit**: `/friend/{friend_id}` shows profile header (name, birthday countdown, missing-field indicator) and edit form (`POST /friend/{friend_id}/edit`).
- **Delete**: Confirmation dialog (`POST /friend/{friend_id}/delete`), cascading related records and redirecting to `/`.

### 4.2 Quick Search `[Implemented]` / Tag-Aware Search `[Planned]`
- Navbar **Search** button opens a modal dialog (dismissible via Close or `Escape`) with live filtering across names and location, safely escaping SQL wildcards and capping result count. `[Implemented]`
- Extend search to match attached tags (supporting both `family` and `#family`). `[Planned]`

### 4.3 Relationships `[Implemented]`
- Displayed on `/friend/{friend_id}` with links to each connected friend, directional label, optional note, remove action, and inline add form (rejecting self-relationships).

### 4.4 Events `[Implemented]`
- Displayed on `/friend/{friend_id}` with contextual inline add/delete forms.
- Global `/events` page lists all events across all friends newest-first, with a button to `/events/new` for logging a new event for any friend.
- Annual recurring events feed into Upcoming Reminders.

### 4.5 Tags `[Planned]`
- On `/friend/{friend_id}`, a **Tags** section displays attached tags (each linking to `/?tag=<slug>` with a remove action) plus an inline add-tag input with autocomplete over existing tags.
- On `/`, a filter bar above the Friends list renders `All` plus one filter pill per tag (with counts), driven by `/?tag=<slug>`.
- Friend rows on `/` display their attached tags.

### 4.6 Stay-in-Touch Cadence & 1-Click Check-in `[Planned]`
- **Interaction kinds**: Past/today `Check-in`, `Meeting`, `Call`, and `Trip` events count as contact (future events and non-interaction kinds like `Anniversary` or `Gift` do not).
- **Cadence presets**: `Off (0)`, `7d`, `14d`, `30d`, `60d`, `90d`, `180d`, `365d`.
- **Status**: When enabled, classifies a friend as `NeverContacted`, `Overdue`, `DueToday`, `DueSoon` (within 7 days), or `OnTrack`.
- **1-Click Check-in (`POST /friend/{friend_id}/check-in`)**: Logs a `"Check-in"` event dated today, available from `/friend/{friend_id}` and inline on the home dashboard's **Reach out** card.

### 4.7 Home Dashboard (`/`)
- **Upcoming Reminders** `[Implemented]`: Merges birthdays and recurring/future events within `reminders.window_days`, sorted soonest-first, highlighting items due within 7 days.
- **Missing Information** `[Implemented]`: Lists friends with empty profile details, sorted most-incomplete first.
- **Reach Out** `[Planned]`: Lists overdue, never-contacted, due-today, and due-soon friends by urgency, with an inline 1-click **Check in** action.
- **Friends List** (`[Implemented]`, tag filtering `[Planned]`): Lists friends (or tag-filtered subset) with location, tags, and a **New friend** CTA.

---

## 5. HTTP Route Contract

| Method | Path | Purpose | Status |
| --- | --- | --- | --- |
| `GET` | `/` | Home dashboard (`?tag=<slug>` filtering planned) | `[Implemented]` |
| `GET` | `/friends/new` | New friend form page | `[Implemented]` |
| `POST` | `/friends` | Create a new friend | `[Implemented]` |
| `GET` | `/friend/{friend_id}` | Friend profile, edit form, relationships, events, tags | `[Implemented]` |
| `POST` | `/friend/{friend_id}/edit` | Update friend details & cadence | `[Implemented]` |
| `POST` | `/friend/{friend_id}/delete` | Delete friend and cascade related records | `[Implemented]` |
| `POST` | `/friend/{friend_id}/relationships` | Add a relationship | `[Implemented]` |
| `POST` | `/friend/{friend_id}/relationships/{relationship_id}/delete` | Remove a relationship | `[Implemented]` |
| `POST` | `/friend/{friend_id}/events` | Add an event for a friend | `[Implemented]` |
| `POST` | `/friend/{friend_id}/events/{event_id}/delete` | Delete an event | `[Implemented]` |
| `GET` | `/events` | Global events list | `[Implemented]` |
| `GET` | `/events/new` | New event form page | `[Implemented]` |
| `POST` | `/events` | Create an event from `/events/new` | `[Implemented]` |
| `POST` | `/friend/{friend_id}/tags` | Attach (or create & attach) a tag | `[Planned]` |
| `POST` | `/friend/{friend_id}/tags/{tag_id}/delete` | Detach a tag from a friend | `[Planned]` |
| `POST` | `/friend/{friend_id}/check-in` | Log a `"Check-in"` event for today | `[Planned]` |

---

## 6. Backlog

1. **Gift Ideas & Wishes**: Per-friend gift ideas (`Idea` / `Bought` / `Given`), surfaced alongside upcoming birthday reminders.
2. **Multi-Friend Events**: Allow a single event to link to multiple friends and appear on each participant's timeline.
3. **Actionable Reminders**: Dismiss for the current cycle or snooze by N days; custom non-annual recurrence.
4. **Notification Delivery**: Background daily scheduler pushing due reminders via `ntfy` and/or SMTP email with deduplicated delivery tracking.
5. **Keeping Records Tidy**: Archive flag (`archived`), duplicate detection & merge, avatar initials / optional photo.
6. **Production Readiness**: Versioned SQLite migrations, single-user or reverse-proxy auth, Nix package / NixOS module / container image.

---

## 7. Spec-Driven Development Workflow

1. **Specify**: Update `SPEC.md` and resolve open design decisions before writing code.
2. **Implement**: Build in focused, atomic commits matching the spec.
3. **Verify**: Unit tests, SQLite in-memory integration tests, `topcoat fmt --rustfmt src/`, `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo build`.
4. **Sync**: Flip completed items from `[Planned]` to `[Implemented]` in `SPEC.md`.

---

## 8. Open Decisions (For Next Implementation Slice)

Before implementing **Tags** and **Stay-in-Touch Cadence**, confirm:

1. **Orphan tags**: Auto-prune a tag when detached from its last friend *(proposed)*, or keep empty tags and add a `/tags` management page?
2. **Check-ins on `/events`**: Show all events including `"Check-in"` with a filter pill to hide check-ins *(proposed)*, or hide check-ins from `/events` by default?
3. **Custom cadence intervals**: Use the 8 preset intervals (`Off`, `7d`..`365d`) *(proposed)*, or allow a custom number of days?
