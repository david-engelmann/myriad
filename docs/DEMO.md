# Recording the terminal demo

<p align="center">
  <img alt="myriad recorded terminal session" src="media/money-shot.gif" width="840">
</p>

The animation at [media/money-shot.gif](media/money-shot.gif) is rendered directly from [media/demo.cast](media/demo.cast), a headless recording of [media/demo-session.sh](media/demo-session.sh) running the compiled `myriad` binary over the synthetic fixtures under `examples/`. Every report line in the frame was printed by `myriad` during the recording. Nothing in the output is composed by hand.

The session runs three commands.

| Command | What it shows |
| --- | --- |
| `myriad check examples/winter-ferry.json` | Branch state counts across an open-ended winter harbour investigation |
| `myriad claims examples/winter-ferry-claims.json` | Worker dibs claim partitions alongside the unclaimed search frontier |
| `myriad standing examples/winter-spring-summer-lineage.json` | Longitudinal question persistence across winter, spring, and summer atlases |

## Tools

The capture uses `asciinema` (`3.2` or newer) and `agg` (`1.8` or newer), both available via Homebrew (`brew install asciinema agg`) or Cargo.

## Record and render

Run these commands from the root of a clone. The recording executes under `env -i` with a minimal `PATH` so no prompt, user name, or host path from the recording machine ever enters `demo.cast`.

```sh
cargo build --release --locked --target-dir target --bin myriad &&
TERM=xterm-256color asciinema rec --headless --return --overwrite --window-size 120x24 --capture-env TERM --idle-time-limit 4 --title "myriad demo" -c 'env -i TERM=xterm-256color PATH="$PWD/target/release:/usr/bin:/bin" bash docs/media/demo-session.sh' docs/media/demo.cast &&
agg --quiet --theme github-dark --font-size 14 --last-frame-duration 4 docs/media/demo.cast docs/media/money-shot.gif &&
cp docs/media/money-shot.gif book/src/media/money-shot.gif
```

To replay the session directly inside a terminal instead of viewing the GIF, run `asciinema play docs/media/demo.cast`.
