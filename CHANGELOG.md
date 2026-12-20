# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog],
and this project adheres to [Semantic Versioning].

## [0.9.0] - 2026-12-20

### Added

- Add reusable managed bundle from a per-user cache directory (#21)

### Fixed

- Closes #15

## [0.8.7] - 2026-12-03

### Fixed

- Respect isolation width trailers when present

## [0.8.6] - 2026-12-03

### Fixed

- Fix #9, upgrade to `netcorehost` v0.23.0

## [0.8.5] - 2026-12-03

### Fixed

- Restore supplemental activation flag

## [0.8.4] - 2026-12-03

### Fixed

- Properly extract isolation windows and precursor masses from multiple activations or MS3+

## [0.8.3] - 2026-12-02

### Added

- Support precursor chains

## [0.8.2] - 2026-11-28

### Fixed

- Two crashes on real PRIDE files; treat non-positive resolution as missing (#6)

## [0.8.1] - 2026-11-25

### Fixed

- Four one-line trailer/isolation fixes in librawfilereader (#5)

## [0.8.0] - 2026-08-30

### Fixed

- Fix inverted validity check

## [0.7.3] - 2026-08-30

### Added

- Fix support for multiple/supplemental activation

## [0.7.2] - 2026-07-11

### Fixed

- Fix the fix of the fix of the parent index. No more caches to make the off-by-one errors worse.

## [0.7.1] - 2026-07-10

### Added

- Add single allocation copies for the primary data arrays of spectra to little endian byte buffers.

### Fixed

- Fix off-by-one in Precursor::parent_index

## [0.7.0] - 2026-05-11

### Changed

- Upgrade to ThermoFisher RawFileReader v8.0.35

### Fixed

- Fix macos testing (#3)

## [0.6.0] - 2026-05-11

### Changed

- Upgrade to ThermoFisher RawFileReader v8.0.35

### Fixed

- Fix macos testing (#3)

## [0.6.0] - 2026-03-31

### Added

- Add instruments

## [0.5.5] - 2025-08-28

### Added

- Add `ScanMode` enum, restore singular `compensation_voltage` method

## [0.5.4] - 2025-07-31

### Added

- Add `get_spectrum_data` for reading only peak/profile data for a spectrum

## [0.5.3] - 2025-07-17

### Added

- Add accessors for boolean status logs

### Fixed

- Fix index out of range exception in compensation voltage and make it an array instead of a scalar (#2)

## [0.5.1] - 2025-01-15

### Added

- Add `ExtendedSpectrumData`, `StatusLogCollection`, `TrailerValues`, and related types to public API

## [0.5.0] - 2025-01-15

### Added

- Add charge state to baseline+noise extra packet data, align it with peaks instead of noise

### Changed

- Change `BaselineNoiseData` to `ExtendedSpectrumData` and populate it with all available `AdvancedPacketData` features

## [0.4.0] - 2024-12-15

### Added

- Add `ThermoFisher.CommonCore.RandomAccessReaderPlugin`
- Add more sample descriptors to `FileDescriptionT`
- Add status log reading API

### Changed

- Trim trailing ':' from `TrailerValue` labels

## [0.3.0] - 2024-09-25

### Added

- Add file error message passing method

### Changed

- Upgrade to RawFileReader Net8 library

## [0.2.9] - 2024-09-06

### Changed

- Upgrade `bytemuck` to 1.18.0

## [0.2.8] - 2024-09-05

### Changed

- Change runtime creation to be fallible with `DotNetRuntimeCreationError`, and propagate through `RawFileReader::new`, making a missing .NET runtime recoverable.

## [0.2.7] - 2024-08-30

### Added

- Add `RawFileReader::get_raw_trailers_for` to retrieve raw trailer values for a scan

### Fixed

- Fix support unicode characters in paths

## [0.2.6] - 2024-07-01

### Fixed

- Replace outdated `tempdir` dependency  with `tempfile`

## [0.2.5] - 2024-05-27

### Added

- Add resolution to `Acquisition` model

### Fixed

- Handle type coercion errors when extracting trailer values

## [0.2.4] - 2024-05-04

### Added

- Add instrument_method_count and fix instrument_method invariant

### Fixed

- Testing on ARM Mac fails. Possibly because the published Thermo libraries are not compatible with ARM-based CPUs? (#1)

## [0.2.3] - 2024-04-18

### Fixed
- The `MassAnalyzer` and `IonizationMode` Rust enums replacing the FlatBuffer enums did not completely cover the public API.
  This has been fixed.

## [0.2.2] - 2024-04-18

### Added
- Added `RawFileReader::instrument_method` to access the instrument method text segments stored in a RAW file.
  - `InstrumentMethodT` type in the FlatBuffer schema
  - `rawfilereader_instrument_method`/`Exports.InstrumentMethod` method in the .NET FFI library.
- Added `RawFileReader::tic` and `RawFileReader::bpc` to access summary chromatograms.
  - `ChromatogramDescription` in the FlatBuffer schema
  - `rawfilereader_get_tic`/`Exports.GetTIC` and `rawfilereader_get_bpc`/`Exports.GetBPC` in the .NET FFI library.
  - Added `TraceType` enum for all available trace types, but most are not yet available on the Rust side.
  - Added `IonizationMode` and `MassAnalyzer` enums to simplify decoding by downstream Rust code    since FlatBuffers enums don't support exhaustive matching.

### Changed
- The unpacking of `GetTrailerExtraInformation` now uses more efficient type coercion logic where possible.
- More wrapper types are now part of the public API.
- Increased the default buffer size for profile spectra.

## [0.2.0] - 2024-04-06

- initial release

<!-- Links -->
[keep a changelog]: https://keepachangelog.com/en/1.0.0/
[semantic versioning]: https://semver.org/spec/v2.0.0.html

<!-- Versions -->
[unreleased]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.9.0...HEAD
[0.9.0]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.9.0...v0.9.0
[0.8.7]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.8.7...v0.8.7
[0.8.6]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.8.6...v0.8.6
[0.8.5]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.8.5...v0.8.5
[0.8.4]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.8.4...v0.8.4
[0.8.3]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.8.3...v0.8.3
[0.8.2]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.8.2...v0.8.2
[0.8.1]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.8.1...v0.8.1
[0.8.0]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.8.0...v0.8.0
[0.7.3]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.7.3...v0.7.3
[0.7.2]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.7.2...v0.7.2
[0.7.1]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.7.1...v0.7.1
[0.7.0]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.7.0...v0.7.0
[0.6.0]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.6.0...v0.6.0
[0.6.0]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.5.5...v0.6.0
[0.5.5]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.5.4...v0.5.5
[0.5.4]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.5.3...v0.5.4
[0.5.3]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.5.1...v0.5.3
[0.5.1]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.9...v0.3.0
[0.2.9]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.8...v0.2.9
[0.2.8]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.7...v0.2.8
[0.2.7]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.6...v0.2.7
[0.2.6]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.5...v0.2.6
[0.2.5]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.4...v0.2.5
[0.2.4]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.4
[0.2.3]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.3
[0.2.2]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.2
[0.2.1]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.1
[0.2.0]: https://github.com/mobiusklein/thermorawfilereader.rs/compare/v0.2.0