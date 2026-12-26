# sgCalc

A GTK4 scientific calculator written in Rust.

## Features

- Addition, subtraction, multiplication, division, and exponentiation
- Percentages and factorials
- Parentheses and negative numbers
- Logarithms, square/cube roots, arbitrary nth roots, reciprocal values, absolute value, and π
- Editable expression field
- Calculation history stored under `$XDG_CONFIG_HOME/sgcalc/history.txt`
- Click a history row to restore and edit its expression

## Run

```bash
cargo run
```

GTK4 development libraries must be installed on the system.

## Examples

- Nth roots use `n√x` notation, such as `2√64` = `8` or `3√27` = `3`
- The `n√x` button presets `2√`; replace `2` with `3`, `4`, or another positive degree
- Direct roots: `2√64` = `8`, `3√27` = `3`, `4√16` = `2`, `3√-27` = `-3`

## Interface

- GTK-style header bar and dark palette
- Large editable expression display
- Rounded numeric, operator, function, and equals controls
- Persistent clickable history sidebar

## Interface shortcuts

- History is hidden by default; use the header **History** button, `Ctrl+H`, or `F9` to toggle it
- The **Functions** menu contains `1/x`, `n√x`, `ln`, `π`, `log`, `log2`, `abs`, `x²`, `!`, and `^`
