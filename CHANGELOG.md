# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Fixed
- Details no longer go blank after scrolling: the scroll resets for each new package and stops at the last line
- Details follow the selected package again after leaving the status panel on its Services tab, instead of staying on the Service Inspector
- The status panel keeps showing its tabs during a refresh instead of blanking to "Checking status...", so the result of a finished install, upgrade or pin is no longer hidden by the refresh that follows it
- Pressing a command while another is running says so on the status line, instead of dropping it while claiming it had started
- `d` is no longer ignored while basic details for the same package are still loading, and a late answer for a package you moved past no longer clears the loading state of the current one
- Details start loading about 300ms after the selection settles, instead of up to a second later
- `h` re-runs `brew doctor` too, so the Issues tab no longer goes stale
- The installed list says "Loading formulae..." during startup instead of "Nothing installed found", and "No matches" when a filter hides everything
- While browsing search results, `?`, `q`, `Tab`, `Enter`, `d` and `g` work again
- Status and cask refreshes no longer scroll the Outdated or Issues tab back to the top
- Installed-list filtering no longer matches every non-ASCII package name

## [0.7.1] - 2026-10-05

### Fixed
- Quitting no longer leaves background `brew` commands (and the `curl` downloads they start) running as orphans. On a slow network they piled up with every launch, all fetching the same Homebrew API data, until `brew leaves` and the status check never finished and the formula list and status panel stayed empty
- The Activity tab can no longer scroll past its last line into blank space
- With `BREWERY_ASCII=1`, the first `Alt+i` now switches to Nerd Font icons instead of doing nothing

### Changed
- Only one confirmation can be armed at a time; arming a new one replaces the last
- Internal simplification: background results share one message channel, and confirmations and fetch tracking each live in a single field

## [0.7.0] - 2026-10-03

### Added
- Autoremove preview: `a` now arms a confirmation that reports how many formulae `brew autoremove` would delete and the disk it frees, with the full list shown in Details; it declines to run at all when there is nothing to remove
- Outdated tab shows the version jump each upgrade makes (`1.4.6 → 1.4.7`), covers casks as well as formulae, and tags pinned entries
- Outdated markers on casks in the installed list, and an "upgrade available" note on the Latest line in Details
- Pin and unpin the selected formula via `p`; pinned formulae are marked in the list, explained in Details, and counted in the Activity tab
- `brew update` in-app via `e`, with the Activity tab pointing at it whenever an update is recommended
- Install date in Details, read from the keg's install receipt, so provenance reads "installed on request · 3 months ago"
- Sort the formula list by name, disk size, or install date via `Shift+O`, re-sorting automatically when sizes or receipts finish loading
- Open the selected package's homepage in the browser via `g`
- Orphan count and reclaimable size in the Activity tab, once the dependency graph has loaded

### Changed
- Outdated data comes from `brew outdated --json=v2` rather than the plain formula listing, at the same cost
- Status check also runs `brew list --pinned`

## [0.6.0] - 2026-08-09

### Added
- Dependency provenance in the Details panel, tracing any installed formula back to the explicitly installed formula that pulled it in, with its direct dependent count
- Uninstall impact preview: the confirmation prompt reports how many formulae would be orphaned and the disk space reclaimed, and Details lists them by name while the confirmation is armed
- Installed-list scope toggle via `L`, switching between `brew leaves` and all installed formulae
- GitHub Actions CI running rustfmt, clippy, and tests, plus a macOS build check

### Changed
- Dependency data is now built from Homebrew's install receipts (`INSTALL_RECEIPT.json`) rather than `brew deps`, so it reflects what is actually on disk and agrees with `brew autoremove`
- Formulae you installed on purpose are never reported as uninstall collateral, even when something else also depends on them
- Installed formulae are fetched in both scopes (`brew leaves` and `brew list --formula`) in one pass, so the two can never disagree

### Refactored
- Keyboard handling and the help panel now share a single keymap table (`ui/keymap.rs`)
- Size formatting extracted into a shared `format` module

## [0.5.0] - 2026-03-13

### Added
- Services tab in Status panel with `brew services` state rendering and selected-row controls
- Service actions via `Shift+S` (start), `Shift+X` (stop), and `Shift+R` (restart), each with confirmation
- Service info action via `Shift+I` to run `brew services info <service>`
- Services filters via `Shift+F` (failed), `Shift+A` (auto-start), and `Shift+K` (all/formula/cask)
- Service inspector details pane with "Why is this red?" troubleshooting commands
- History tab with lightweight command history (latest runs, elapsed duration, and exit status)
- Mouse navigation for panel focus, list selection, status tab switching, and wheel scrolling
- Mouse support toggle via `m`, with startup default controlled by `BREWERY_MOUSE=0`

### Changed
- Activity tab now shows progress lines for long-running data refresh tasks (leaves/casks/sizes/status)
- Command activity now surfaces the exact command line while a command is running
- Status checks now run in the background every 5 minutes to keep health/outdated/service data fresh
- Services tab now shows running/stopped/error state, backend type, and last exit code

## [0.4.0] - 2026-02-22

### Added
- Cask support across installed list and package details, including cask artifact rendering
- Installed-list mode toggle between formulae and casks via `Shift+C`
- Help panel command selection and execution flow
- Automatic status refresh after `autoremove` and `cleanup`

### Changed
- Cask data loading now uses Homebrew's cask list/info paths where formula-only data is not applicable

### Refactored
- Input handling split into per-mode command pathways for lower complexity and less duplication
- Command execution flow migrated from string labels to a typed `CommandKind` model
- Internal app structure split into smaller reusable modules for maintainability
- General logic simplification and clippy cleanup

## [0.3.2] - 2026-02-09

### Changed
- **PERFORMANCE**: Reduced idle redraw work with adaptive polling while keeping header uptime live at 1-second granularity
- **PERFORMANCE**: Smoothed in-flight command spinner updates by using a faster active tick rate only during pending commands
- **PERFORMANCE**: Accelerated leaves filtering with cached outdated-leaf lookups and lower-allocation query matching
- **PERFORMANCE**: Reduced leaves panel render overhead by reusing cached filtered indices instead of rebuilding per-frame tuples
- **PERFORMANCE**: Cached latest Brewery version checks during status refreshes to avoid repeated `cargo search` calls within a short TTL

## [0.3.1] - 2026-02-08

### Added
- In-app Brewery self-update action via `Shift+P` with two-step confirmation
- Activity panel support for self-update progress and command output

### Changed
- Header version now shows update availability next to current version
- README updated with self-update feature and shortcut documentation

## [0.3.0] - 2026-02-07

### Added
- Upgrade selected leaf with a two-step confirm flow (`Shift+U`)
- Outdated tab in the status panel with installed outdated leaves
- Upgrade-all flow for outdated packages from Status -> Outdated (`Shift+U`, confirm required)
- Outdated-only filter for the leaves list (`o`)
- Brew update recency indicators in Activity (`Brew update` + `Last brew update`)

### Changed
- Status panel now serves as the central Activity/Issues/Outdated workspace
- Action outcomes are surfaced more clearly in Activity with success/error toast lines
- Install/uninstall/upgrade and upgrade-all now refresh status data after completion
- Command feedback in Activity includes clearer failure snippets for package actions

### Refactored
- Renamed health-oriented internals to status-oriented naming (`health` -> `status`)
- Split app module into focused files (`state`, `filters`, `requests`, `reducers`)
- Split status UI rendering into tab-specific builders for maintainability

## [0.2.0] - 2025-02-02

### Added
- Smart scroll debouncing to prevent CPU spikes during rapid navigation
- LRU cache for package details with bounded memory usage (64 entries max)
- Rapid scrolling detection to skip unnecessary detail fetches
- Enhanced release profile optimizations for smaller, faster binaries

### Changed
- **PERFORMANCE**: 3-4x faster health checks through parallel command execution
- **PERFORMANCE**: 50% reduction in CPU usage when idle (tick rate optimized from 250ms to 500ms)
- **PERFORMANCE**: Async startup - UI remains responsive during initial loading
- **PERFORMANCE**: Event-driven redraws instead of constant polling
- Converted `fetch_leaves()` from blocking to async operation
- Details debounce increased from 150ms to 300ms for better scroll performance
- Memory usage is now bounded with LRU eviction policy

### Technical Details
- Parallelized health check commands (`--version`, `info`, `leaves`, `doctor`)
- Implemented conditional rendering with `needs_redraw` flag
- Added `recent_selection_count` tracking for scroll behavior analysis
- Enhanced debounce logic with multiple validation checks
- Upgraded from `HashMap` to `LruCache` for details storage
- Added comprehensive release profile with LTO, symbol stripping, and panic=abort

## [0.1.1] - Previous Release

### Initial Features
- TUI for Homebrew package management
- Package browsing and search functionality
- Health status monitoring
- Size information display
- Theme support (auto, light, dark)
- Package installation/uninstallation
- Bundle dump functionality
