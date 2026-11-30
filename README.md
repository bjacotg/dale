# Dale

Simple PRM to self-host.

## Features
- Add, view, search, edit, and delete friends.
- Configurable SQLite database via `DATABASE_URL` (defaults to an in-memory database seeded with sample friends).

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

- [ ] Add more details to friend
- [ ] Add relationship tracking
- [ ] Add events
- [ ] Add missing information dashboard
- [ ] Add event reminder dashboard (birthday, etc...)
- [ ] Use a persistent database with migrations
- [ ] Support notification through email or ntfy
- [ ] Package it for deployment
- [x] Add some CI/CD
- [ ] Add a FAQ
- [ ] Style it a bit better
