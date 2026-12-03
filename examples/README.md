# Examples

Every file in this directory is synthetic and written for this repository. Each JSON file is an exploration, atlas, or temporal lineage input, and each `.txt` file is the exact deterministic output printed by `myriad`.

## Verify every committed golden output

Build the release binary from the root of a clone and run `examples/verify.sh` to check all fifty-seven committed golden outputs byte for byte.

```sh
cargo build --release --bin myriad
bash examples/verify.sh
```

```text
57 checked, 0 failed
```

The script exits with status `0` when all fifty-seven outputs match, status `1` when any output differs, and status `2` when an explicit `MYRIAD=/path/to/myriad` override is not executable or building `myriad` fails.

## Shipped inputs

| File | Shape | What it holds |
| --- | --- | --- |
| [winter-ferry.json](winter-ferry.json) | exploration | Winter harbour ferry investigation across `26` branches (`16` open, `6` taken, `4` abandoned) |
| [winter-ferry-claims.json](winter-ferry-claims.json) | exploration | The same harbour investigation carrying active `dibs` worker `claim` tags |
| [winter-atlas.json](winter-atlas.json), [spring-atlas.json](spring-atlas.json), [summer-atlas.json](summer-atlas.json) | atlas | Seasonal multi-question harbour atlases (`3` entries each) |
| [winter-spring-summer-lineage.json](winter-spring-summer-lineage.json) | lineage | Three seasonal atlases linked as one longitudinal chain |
| [radio-investigation-lineage.json](radio-investigation-lineage.json) | lineage | Three-step harbour radio investigation chain |
| [constructed-departures-lineage.json](constructed-departures-lineage.json) | lineage | Constructed three-logging chain exercising departure and presence classes |
| [generated-chain-lineage.json](generated-chain-lineage.json) | lineage | Eight-logging harbour chain exercising all fourteen lineage readings |

## Golden output mapping

| Golden file | Command |
| --- | --- |
| [winter-ferry-map.txt](winter-ferry-map.txt) | `myriad map examples/winter-ferry.json` |
| [winter-ferry-claims-map.txt](winter-ferry-claims-map.txt) | `myriad map examples/winter-ferry-claims.json` |
| [winter-ferry-claims-listing.txt](winter-ferry-claims-listing.txt) | `myriad claims examples/winter-ferry-claims.json` |
| [winter-ferry-claims-census.txt](winter-ferry-claims-census.txt) | `myriad census examples/winter-ferry-claims.json` |
| [winter-atlas.txt](winter-atlas.txt) | `myriad atlas examples/winter-atlas.json` |
| [winter-atlas-index.txt](winter-atlas-index.txt) | `myriad index examples/winter-atlas.json` |
| [winter-spring-changelog.txt](winter-spring-changelog.txt) | `myriad changelog examples/winter-atlas.json examples/spring-atlas.json` |

Each temporal lineage golden follows `<chain>-<command>.txt` for `myriad <command> examples/<chain>-lineage.json` across the fourteen lineage commands (`absence`, `arrivals`, `company`, `departures`, `fellows`, `lineage`, `matched`, `presence`, `returns`, `rosters`, `runs`, `sets`, `standing`, and `standings`). See [FORMATS.md](../FORMATS.md) for the normative version 1 schemas.
