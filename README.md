# Plan the next historical regression probe

Find the midpoint between the last confirmed pass and the first confirmed failure in an ordered linear history, or report the first bad revision when the bounds touch.

## Input

Supply `REVISION pass|fail|unknown` rows, oldest to newest. The endpoints must be tested, and observed pass and fail results must agree with a single regression boundary.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
probe c
```

Run the tests with `cargo test --locked`.

## Current scope

This planner uses supplied probe results. It does not change Git checkouts or execute a predicate.

## Input limits

Standard input is limited to 1 MiB.
