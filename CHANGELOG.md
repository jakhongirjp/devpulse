# Changelog

All notable changes follow [Keep a Changelog](https://keepachangelog.com/) and
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- `report`, `check` and `init` commands.
- Hotspots, ownership, bus factor, weekly activity and health score.
- Table, JSON and Markdown output.
- Release workflow for Linux, macOS and Windows binaries; Docker-based GitHub Action.

### Fixed
- Use committer dates for report ranges, activity and recency to match
  `git log --since`, while keeping author attribution unchanged.
