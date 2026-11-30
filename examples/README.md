# Examples

Every file here is synthetic and written for this repo. Each JSON file is an input, and each text file is the exact output one myriad command prints for one of those inputs, committed so the readings can be checked byte for byte.

## Run it

From the root of a clone, build the binary and print the branch counts of the winter ferry investigation.

```sh
cargo build --release
./target/release/myriad check examples/winter-ferry.json
```

```text
branches 26
open 16
taken 6
abandoned 4
```

Then rerun every committed reading and compare it with its golden file.

```sh
bash examples/verify.sh
```

```text
ok   examples/winter-ferry-map.txt
ok   examples/winter-ferry-claims-map.txt
...
ok   examples/winter-spring-summer-standings.txt
57 checked, 0 failed
```

The script exits 0 when every reading matches, 1 when any reading differs, and 2 when it finds no binary. Set `MYRIAD` to check a binary built somewhere else.

## Inputs

| File | Kind | What it holds |
| --- | --- | --- |
| [winter-ferry.json](winter-ferry.json) | exploration | How a small harbour town keeps its ferry link alive through the winter, 26 branches |
| [winter-ferry-claims.json](winter-ferry-claims.json) | exploration | The same investigation with three worker claims marked on its branches |
| [winter-atlas.json](winter-atlas.json) | atlas | Winter questions for a small harbour, 3 entries |
| [spring-atlas.json](spring-atlas.json) | atlas | Spring questions for a small harbour, 3 entries |
| [summer-atlas.json](summer-atlas.json) | atlas | Summer questions for a small harbour, 3 entries |
| [winter-spring-summer-lineage.json](winter-spring-summer-lineage.json) | lineage | The three seasonal atlases as one chain of 3 loggings |
| [radio-investigation-lineage.json](radio-investigation-lineage.json) | lineage | A harbour radio investigation logged 3 times |
| [constructed-departures-lineage.json](constructed-departures-lineage.json) | lineage | A constructed chain of 3 loggings |
| [generated-chain-lineage.json](generated-chain-lineage.json) | lineage | A generated harbour chain of 8 loggings |

[FORMATS.md](../FORMATS.md) states the rules each kind of input follows.

## Golden outputs

The exploration and atlas readings each have their own golden file.

| Golden file | Command |
| --- | --- |
| [winter-ferry-map.txt](winter-ferry-map.txt) | `myriad map examples/winter-ferry.json` |
| [winter-ferry-claims-map.txt](winter-ferry-claims-map.txt) | `myriad map examples/winter-ferry-claims.json` |
| [winter-ferry-claims-listing.txt](winter-ferry-claims-listing.txt) | `myriad claims examples/winter-ferry-claims.json` |
| [winter-ferry-claims-census.txt](winter-ferry-claims-census.txt) | `myriad census examples/winter-ferry-claims.json` |
| [winter-atlas.txt](winter-atlas.txt) | `myriad atlas examples/winter-atlas.json` |
| [winter-atlas-index.txt](winter-atlas-index.txt) | `myriad index examples/winter-atlas.json` |
| [winter-spring-changelog.txt](winter-spring-changelog.txt) | `myriad changelog examples/winter-atlas.json examples/spring-atlas.json` |

The chain readings follow one naming rule. The file `<chain>-<command>.txt` is what `myriad <command> examples/<chain>-lineage.json` prints, so `winter-spring-summer-standing.txt` is the output of `myriad standing examples/winter-spring-summer-lineage.json`.

| Chain | Commands with a golden file |
| --- | --- |
| `winter-spring-summer` | absence, arrivals, company, departures, fellows, lineage, matched, presence, returns, rosters, runs, sets, standing, standings |
| `radio-investigation` | absence, arrivals, company, departures, fellows, matched, presence, returns, rosters, runs, sets, standing, standings |
| `generated-chain` | absence, arrivals, company, departures, fellows, lineage, matched, presence, returns, rosters, runs, sets, standing, standings |
| `constructed-departures` | company, departures, fellows, matched, presence, rosters, runs, sets, standings |

The [guide](../docs/GUIDE.md) walks through what each command reads, and `myriad --help` lists them all.
