# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.7](https://github.com/vetis-server/vetis/compare/v0.1.7-beta.6...v0.1.7) - 2026-12-16

### Added

- added ServerState and ListenerState enums, updated traits as needed, also improved traits definition
- added HookPhase::Log variant
- added network level error variant
- added cache api and config helpers
- added hooks and matchers support

### Fixed

- added ResponseRef to use in CEL context
- make access phase goes before content phase

### Other

- make api doc more succint
- improved code formatting
- added subcrates pages
- updated deps
- moved vetis-macros to its own repository
- make API simplier and easier to use
- added support to cache configuration
- simplified request, making more use of extensions
- removed host related methods from listener
- make host config builder more intuitive and ergonomic
- simplified hook api
- removed unused method from trait
- unit tests fixes
- added more helper methods for error initialization
- added more request and response unit tests
- added hook api tests
- removed dependency on enumflags2
- allow hooks to run on more than one phase
- added more unit tests
- replaced Arc<[T]> by Box<[T]>
- deleted unused modules
- replace ArcStr by compact_str
