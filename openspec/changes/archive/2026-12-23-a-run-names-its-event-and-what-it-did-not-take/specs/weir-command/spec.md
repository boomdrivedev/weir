# Spec Delta

## ADDED Requirements

### Requirement: The built-in adapters run the same whatever news they are handed

`weir capture folder` and `weir capture meeting` SHALL read no `CAPTURE_NEWS`: a run that is handed one SHALL print the lines, and exit with the code, of a run that is not.

#### Scenario: The folder drop handed a number of news
- **WHEN** `weir capture folder <dir> --raw-dir <raw>` runs over one folder with `CAPTURE_NEWS` as `4190`, and again without it
- **THEN** both print the same lines and exit 0
