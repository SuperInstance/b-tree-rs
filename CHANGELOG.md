# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1]

### Fixed
- `delete` of an absent key could leave an empty root, after which a later
  `delete` panicked and `height` counted the empty level.
- `range_query` now stops after `high` instead of walking the rest of the tree.
- A very large minimum degree no longer overflows on `insert`.
- `examples/basic.rs` did not compile.

## [0.1.0] - 2026-06-08

### Added
- Initial release
