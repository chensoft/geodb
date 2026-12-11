## [0.3.0] - 2026-12-11

### Breaking changes

- Remove the retired currency variants `ANG`, `BGN`, and `CUC`. Stored values using these codes no longer deserialize as `Currency`.
- Numeric currency code `532` now resolves to the Caribbean guilder (`XCG`).

### Changed

- Add `XCG` and `XAD` and update currency symbols and names.
- Update country names, capitals, language assignments, language labels, and the LACNIC registry name.
- Correct subdivision names, categories, and parent regions. Burkina Faso now has 17 regions and 47 provinces. The six new divisions use GeoDB lookup codes formed from `BF-` and the national abbreviations.

## [0.2.7] - 2025-06-21

### Added

- Add RIR for each country

## [0.2.6] - 2025-05-29

### Added

- Add subdivisions for each country

## [0.2.5] - 2025-05-08

### Added

- Add custom serialization and deserialization

## [0.2.4] - 2025-04-12

### Added

- Add Display trait

## [0.2.3] - 2025-03-15

### Added

- Language tag & region

## [0.2.2] - 2025-03-13

### Added

- Currency unit enums
- Subdivision category enums

## [0.2.1] - 2025-03-04

### Changed

- Update subdivisions
- Replace template engine

## [0.2.0] - 2025-02-17

### Changed

- Update datasets
- Ignore generated files
- Rename language to languages

## [0.1.0] - 2024-12-25

### Added

- ISO 3166-1 alpha2 & alpha3 country codes
- ISO 3166-2 subdivision codes
- ISO 4217 currency codes
- BCP 47 language tags