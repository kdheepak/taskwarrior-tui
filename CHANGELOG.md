# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.27.1](https://github.com/kdheepak/taskwarrior-tui/compare/v0.27.0...v0.27.1) - 2026-12-29

### Added

- suppress selection follow if configured with `jump-to-task-on-modify` ([#800](https://github.com/kdheepak/taskwarrior-tui/pull/800))

### Fixed

- *(calendar)* use weekstart for the months of the next year ([#841](https://github.com/kdheepak/taskwarrior-tui/pull/841))
- ignore key release event on Windows ([#835](https://github.com/kdheepak/taskwarrior-tui/pull/835))
- *(timesheet)* disable underline escapes in timesheet header ([#821](https://github.com/kdheepak/taskwarrior-tui/pull/821))
- *(commands)* check task command failures consistently
- *(app)* check task command exit status
- *(completion)* correct Bash completion function name
- remove redundant references flagged by clippy 1.99
- repaint the whole screen on every terminal resize ([#812](https://github.com/kdheepak/taskwarrior-tui/pull/812))
- export all tasks regardless of terminal height (#638, #603)
- avoid cursor position query when repainting after resume ([#784](https://github.com/kdheepak/taskwarrior-tui/pull/784))
- avoid u16 underflow in calculate_widths trim target ([#799](https://github.com/kdheepak/taskwarrior-tui/pull/799))
- don't drop the first context on taskwarrior 3 ([#804](https://github.com/kdheepak/taskwarrior-tui/pull/804))

### Other

- run workflows when pull requests are marked ready
- *(deps)* bump softprops/action-gh-release from 3.0.6 to 3.1.0 in the github-actions-dependencies group ([#839](https://github.com/kdheepak/taskwarrior-tui/pull/839))
- *(deps)* bump the cargo-dependencies group across 1 directory with 10 updates ([#838](https://github.com/kdheepak/taskwarrior-tui/pull/838))
- *(deps)* bump the github-actions-dependencies group across 1 directory with 5 updates ([#833](https://github.com/kdheepak/taskwarrior-tui/pull/833))
- lock GitHub Actions dependencies ([#832](https://github.com/kdheepak/taskwarrior-tui/pull/832))
- *(deps)* bump uuid from 1.29.1 to 1.29.2 in the cargo-dependencies group ([#824](https://github.com/kdheepak/taskwarrior-tui/pull/824))
- *(deps)* bump jdx/mise-action from 5.2.7 to 5.2.9 in the github-actions-dependencies group ([#825](https://github.com/kdheepak/taskwarrior-tui/pull/825))
- *(deps)* bump the github-actions-dependencies group with 3 updates ([#822](https://github.com/kdheepak/taskwarrior-tui/pull/822))
- *(deps)* bump the github-actions-dependencies group with 2 updates ([#820](https://github.com/kdheepak/taskwarrior-tui/pull/820))
- remove unused code and resolve compiler warnings
- *(man)* update generated man page metadata
- *(deps)* update dependencies and bump rustyline to 19
- *(deps)* update mise tool versions
- *(deps)* bump the github-actions-dependencies group with 2 updates ([#819](https://github.com/kdheepak/taskwarrior-tui/pull/819))
- *(deps)* bump the github-actions-dependencies group across 1 directory with 2 updates ([#818](https://github.com/kdheepak/taskwarrior-tui/pull/818))
- *(deps)* bump the github-actions-dependencies group across 1 directory with 2 updates ([#814](https://github.com/kdheepak/taskwarrior-tui/pull/814))
- *(deps)* bump the cargo-dependencies group across 1 directory with 5 updates ([#813](https://github.com/kdheepak/taskwarrior-tui/pull/813))
- *(deps)* bump uuid from 1.26.0 to 1.26.1 in the cargo-dependencies group ([#808](https://github.com/kdheepak/taskwarrior-tui/pull/808))
- *(deps)* bump the github-actions-dependencies group with 2 updates ([#809](https://github.com/kdheepak/taskwarrior-tui/pull/809))
- *(deps)* bump the cargo-dependencies group across 1 directory with 8 updates ([#805](https://github.com/kdheepak/taskwarrior-tui/pull/805))
- *(deps)* bump the github-actions-dependencies group across 1 directory with 3 updates ([#806](https://github.com/kdheepak/taskwarrior-tui/pull/806))
- *(deps)* bump the github-actions-dependencies group across 1 directory with 3 updates ([#793](https://github.com/kdheepak/taskwarrior-tui/pull/793))
- *(deps)* bump the cargo-dependencies group across 1 directory with 8 updates ([#794](https://github.com/kdheepak/taskwarrior-tui/pull/794))
- *(deps)* bump the github-actions-dependencies group with 3 updates ([#788](https://github.com/kdheepak/taskwarrior-tui/pull/788))
- *(deps)* bump regex from 1.12.4 to 1.13.0 in the cargo-dependencies group ([#787](https://github.com/kdheepak/taskwarrior-tui/pull/787))
- *(deps)* bump the github-actions-dependencies group across 1 directory with 3 updates ([#785](https://github.com/kdheepak/taskwarrior-tui/pull/785))
- *(deps)* bump the cargo-dependencies group across 1 directory with 11 updates ([#786](https://github.com/kdheepak/taskwarrior-tui/pull/786))
- *(deps)* bump the cargo-dependencies group with 2 updates ([#760](https://github.com/kdheepak/taskwarrior-tui/pull/760))
- *(deps)* bump the cargo-dependencies group across 1 directory with 2 updates ([#759](https://github.com/kdheepak/taskwarrior-tui/pull/759))
- Update dependabot.yml ([#755](https://github.com/kdheepak/taskwarrior-tui/pull/755))
- *(deps)* bump the cargo-dependencies group with 3 updates ([#753](https://github.com/kdheepak/taskwarrior-tui/pull/753))
- *(deps)* bump the cargo-dependencies group with 2 updates ([#751](https://github.com/kdheepak/taskwarrior-tui/pull/751))
- *(deps)* bump softprops/action-gh-release from 2 to 3 ([#750](https://github.com/kdheepak/taskwarrior-tui/pull/750))
- *(deps)* bump actions/github-script from 8 to 9 ([#749](https://github.com/kdheepak/taskwarrior-tui/pull/749))
- fix jump-to-task-on-add config key ([#747](https://github.com/kdheepak/taskwarrior-tui/pull/747))

## [0.27.0](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.12...v0.27.0) - 2026-04-09

### Added

- [**breaking**] auto functionality for task info show ([#743](https://github.com/kdheepak/taskwarrior-tui/pull/743))

### Other

- Add information about quick-tag to documentation ([#746](https://github.com/kdheepak/taskwarrior-tui/pull/746))
- Update README.md ([#745](https://github.com/kdheepak/taskwarrior-tui/pull/745))
- Add demo vhs tape ([#742](https://github.com/kdheepak/taskwarrior-tui/pull/742))

## [0.26.12](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.11...v0.26.12) - 2026-04-08

### Added

- scroll task list with mouse wheel ([#738](https://github.com/kdheepak/taskwarrior-tui/pull/738))

## [0.26.11](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.10...v0.26.11) - 2026-04-08

### Added

- add "timesheet" tab ([#728](https://github.com/kdheepak/taskwarrior-tui/pull/728))

### Other

- *(deps)* narrow `tokio`'s featureset; remove unused `tokio-stream` ([#731](https://github.com/kdheepak/taskwarrior-tui/pull/731))
- *(deps)* `cassowary` -> `kasuari` ([#734](https://github.com/kdheepak/taskwarrior-tui/pull/734))
- *(deps)* remove unused features; remove unused deps ([#732](https://github.com/kdheepak/taskwarrior-tui/pull/732))

## [0.26.10](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.9...v0.26.10) - 2026-04-02

### Fixed

- Fix calendar crash on small windows ([#727](https://github.com/kdheepak/taskwarrior-tui/pull/727))
- *(config)* parse color keys with spaces in attribute names ([#726](https://github.com/kdheepak/taskwarrior-tui/pull/726))
- add auto-select for context and report menus ([#725](https://github.com/kdheepak/taskwarrior-tui/pull/725))
- make enter select filtered report items when select-on-move ([#722](https://github.com/kdheepak/taskwarrior-tui/pull/722))

## [0.26.9](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.8...v0.26.9) - 2026-04-01

### Added

- add support for `color.keyword` attribute ([#719](https://github.com/kdheepak/taskwarrior-tui/pull/719))
- add support for bracketed paste and handle paste events ([#716](https://github.com/kdheepak/taskwarrior-tui/pull/716))
- add caching for task details based on modified date and width ([#707](https://github.com/kdheepak/taskwarrior-tui/pull/707))

### Fixed

- use `due` from config rather than hardcoded 7 days ([#718](https://github.com/kdheepak/taskwarrior-tui/pull/718))
- color rendering bugs with modifiers ([#709](https://github.com/kdheepak/taskwarrior-tui/pull/709))

### Other

- include taskwarrior-tui specific colors in the docs ([#667](https://github.com/kdheepak/taskwarrior-tui/pull/667))
- *(deps)* remove `lazy_static` ([#710](https://github.com/kdheepak/taskwarrior-tui/pull/710))
- *(deps)* bump the cargo-dependencies group with 2 updates ([#714](https://github.com/kdheepak/taskwarrior-tui/pull/714))
- *(deps)* bump actions/cache from 4 to 5 ([#712](https://github.com/kdheepak/taskwarrior-tui/pull/712))
- *(deps)* bump actions/download-artifact from 4 to 8 ([#713](https://github.com/kdheepak/taskwarrior-tui/pull/713))
- *(deps)* bump jdx/mise-action from 3 to 4 ([#711](https://github.com/kdheepak/taskwarrior-tui/pull/711))

## [0.26.8](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.7...v0.26.8) - 2026-03-30

### Added

- add close-on-select options for context and report menus ([#706](https://github.com/kdheepak/taskwarrior-tui/pull/706))
- implement alternating line colors a la taskwarrior ([#702](https://github.com/kdheepak/taskwarrior-tui/pull/702))
- set custom `task` executable location using an environment variable ([#696](https://github.com/kdheepak/taskwarrior-tui/pull/696))
- *(ui)* add ghost text for unique completion result. ([#685](https://github.com/kdheepak/taskwarrior-tui/pull/685))
- show `tag:` as a completion option for the filter ([#690](https://github.com/kdheepak/taskwarrior-tui/pull/690))

### Fixed

- *(date)* correct local datetime conversion and formatting logic ([#704](https://github.com/kdheepak/taskwarrior-tui/pull/704))

### Other

- *(datetime)* extract and centralize datetime formatting functions ([#705](https://github.com/kdheepak/taskwarrior-tui/pull/705))
- add troubleshooting guide  ([#701](https://github.com/kdheepak/taskwarrior-tui/pull/701))
- *(ci)* update concurrency group in docs workflow
- *(docs)* migrate docs to Astro Starlight ([#699](https://github.com/kdheepak/taskwarrior-tui/pull/699))
- migrate taskwarrior-tui tasks to toml config ([#698](https://github.com/kdheepak/taskwarrior-tui/pull/698))
- update to rust 2024 edition ([#695](https://github.com/kdheepak/taskwarrior-tui/pull/695))
- *(ci)* add i686-pc-windows-msvc target to build matrix ([#694](https://github.com/kdheepak/taskwarrior-tui/pull/694))
- better locally reproducible mise tasks for testing and development ([#693](https://github.com/kdheepak/taskwarrior-tui/pull/693))
- add tasks for managing and running test fixture data ([#691](https://github.com/kdheepak/taskwarrior-tui/pull/691))
- *(ci)* update release-plz workflow to use rust-toolchain action instead of mise ([#689](https://github.com/kdheepak/taskwarrior-tui/pull/689))
- common tooling for ci and local development using mise ([#687](https://github.com/kdheepak/taskwarrior-tui/pull/687))
- Add continue-on-error to Homebrew bump step ([#686](https://github.com/kdheepak/taskwarrior-tui/pull/686))

## [0.26.7](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.6...v0.26.7) - 2026-03-24

### Fixed

- perform full redraw after opening external applications ([#683](https://github.com/kdheepak/taskwarrior-tui/pull/683))

## [0.26.6](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.5...v0.26.6) - 2026-01-26

### Fixed

- Apply color.uda.* configuration for all UDAs ([#652](https://github.com/kdheepak/taskwarrior-tui/pull/652))

### Other

- *(deps)* bump clechasseur/rs-cargo from 2 to 4 ([#665](https://github.com/kdheepak/taskwarrior-tui/pull/665))
- *(deps)* bump unicode-truncate from 2.0.0 to 2.0.1 in the cargo-dependencies group ([#663](https://github.com/kdheepak/taskwarrior-tui/pull/663))
- *(deps)* bump dawidd6/action-homebrew-bump-formula from 3 to 7 ([#662](https://github.com/kdheepak/taskwarrior-tui/pull/662))
- *(deps)* bump actions/github-script from 7 to 8 ([#661](https://github.com/kdheepak/taskwarrior-tui/pull/661))
- *(deps)* bump amannn/action-semantic-pull-request from 5 to 6 ([#660](https://github.com/kdheepak/taskwarrior-tui/pull/660))
- *(deps)* bump actions/setup-python from 5 to 6 ([#658](https://github.com/kdheepak/taskwarrior-tui/pull/658))
- *(deps)* bump actions/checkout from 4 to 6 ([#659](https://github.com/kdheepak/taskwarrior-tui/pull/659))
- *(deps)* bump the cargo-dependencies group across 1 directory with 21 updates ([#657](https://github.com/kdheepak/taskwarrior-tui/pull/657))
- *(deps)* bump actions/upload-artifact from 4 to 6 ([#576](https://github.com/kdheepak/taskwarrior-tui/pull/576))
- update ratatui to `0.30.0` ([#655](https://github.com/kdheepak/taskwarrior-tui/pull/655))

## [0.26.5](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.4...v0.26.5) - 2025-12-18

### Added

- add desktop entry under docs ([#650](https://github.com/kdheepak/taskwarrior-tui/pull/650))
- help screen shows user keybindings ([#645](https://github.com/kdheepak/taskwarrior-tui/pull/645))

### Fixed

- Fixes duplicate key bug when assigning key to `edit` ([#644](https://github.com/kdheepak/taskwarrior-tui/pull/644))
- README.md typo ([#640](https://github.com/kdheepak/taskwarrior-tui/pull/640))

### Other

- *(setup)* add just recipes for local test data ([#646](https://github.com/kdheepak/taskwarrior-tui/pull/646))

## [0.26.4](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.3...v0.26.4) - 2024-11-14

### Added

- Add code coverage to CI
- Cache taskwarrior compilation
- Build taskwarrior CI against stable

### Fixed

- Disable broken MacOS compression
- Append target for unique artifact names
- Update the upload-artifacts due to deprecation of v2
- Deprecation warning

### Other

- Add us as Co-Maintainers ([#606](https://github.com/kdheepak/taskwarrior-tui/pull/606))
- Apply clippy lint
- Merge build workflows
- Modernize CI/CD components
- Use config for selection mark/unmark symbols ([#594](https://github.com/kdheepak/taskwarrior-tui/pull/594))
- *(deps)* bump the cargo-dependencies group with 4 updates ([#584](https://github.com/kdheepak/taskwarrior-tui/pull/584))
- *(deps)* bump tokio from 1.37.0 to 1.38.0 in the cargo-dependencies group ([#582](https://github.com/kdheepak/taskwarrior-tui/pull/582))
- *(deps)* bump the cargo-dependencies group with 3 updates ([#580](https://github.com/kdheepak/taskwarrior-tui/pull/580))
- Update taskwarrior-tui.bash
- *(deps)* bump the cargo-dependencies group across 1 directory with 20 updates ([#573](https://github.com/kdheepak/taskwarrior-tui/pull/573))
- *(deps)* Bump to ratatui v0.26
- *(deps)* bump actions/checkout from 2 to 4 ([#569](https://github.com/kdheepak/taskwarrior-tui/pull/569))
- *(deps)* bump peaceiris/actions-gh-pages from 3 to 4 ([#568](https://github.com/kdheepak/taskwarrior-tui/pull/568))
- *(deps)* bump actions/setup-python from 1 to 5 ([#566](https://github.com/kdheepak/taskwarrior-tui/pull/566))
- *(deps)* bump actions/setup-python from 1 to 5
- Add dependabot.yml

## [0.26.3](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.2...v0.26.3) - 2024-05-12

### Other
- Update cd.yml

## [0.26.2](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.1...v0.26.2) - 2024-05-12

### Added
- Add task duplicate
- Add scheduled
- Add scheduled countdown
- Add recur to autocomplete options

### Other
- fix clippy issues
- Update release-plz.yml with token

## [0.26.1](https://github.com/kdheepak/taskwarrior-tui/compare/v0.26.0...v0.26.1) - 2024-05-12

### Other
- Remove snap, appimage and crates.io
