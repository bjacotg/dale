# Dale

Simple PRM to self-host.

## Features
- Add, view, search, edit, and delete friends with birthday, location, and notes.
- Track bidirectional relationships between friends (including inverse labels like Parent/Child).
- Log one-off and annual recurring events per friend and browse all events at `/events`.
- Home dashboard with upcoming birthday/event reminders and a missing information checklist.
- Single TOML configuration file passed via `--config <PATH>` (defaults to a seeded in-memory SQLite database when omitted).

## Quick Start / Installation

By default, Dale starts with an in-memory SQLite database (`sqlite::memory:`) seeded with sample entries, so it is not yet recommended for production deployment without migrations and backups.

To persist data to a local SQLite file and customize server/reminder settings, copy `dale.toml.example` to `dale.toml` and pass it via `--config`:

```sh
cp dale.toml.example dale.toml
cargo run -- --config dale.toml
```

### With Nix

```sh
nix develop
topcoat dev
```

### Without Nix

Make sure Tailwind CSS v4 CLI is installed and `TAILWIND_PATH` points to its binary:

```sh
cargo install topcoat-cli
export TAILWIND_PATH="$(which tailwindcss)"
topcoat dev
```

## Contributing
This repository currently does not accept PRs.

## License
This repository is licensed under GPL v3.

## Roadmap

- [x] Add more details to friend
- [x] Add relationship tracking
- [x] Add events
- [x] Add missing information dashboard
- [x] Add event reminder dashboard (birthday, etc...)
- [ ] Use a persistent database with migrations
- [ ] Support notification through email or ntfy
- [ ] Package it for deployment
- [x] Add some CI/CD
- [ ] Add a FAQ
- [ ] Style it a bit better
