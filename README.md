# jkcli

An opinionated command-line interface library for Rust that prioritizes convention over configuration.

## Features

- **Opinionated Design** - Enforces consistent CLI patterns with minimal configuration
- **Interactive Prompts** - Automatically prompts for missing required arguments using `dialoguer`
- **Type Safety** - Built-in support for common Rust types with custom type conversion
- **Short-circuit Flags** - Flags that can execute immediately and exit
- **Choice Validation** - Restrict arguments to predefined options
- **Colored Output** - Beautiful terminal output with semantic coloring

## Why not clap? Why another library?

Missing arguments are polled for at runtime.
If you don't remember how to use your CLI, just run without arguments
and it'll guide you through. If not? Just pass all the arguments
you need.

I'm not a fan of clap's derive syntax.
I'm not a fan of the weird `--` that clap enforces.
This library is lean and simple. It doesn't take a genius to build a CLI.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
jkcli = "0.1"
```

## Quick Start

```rust
use jkcli::{JkCommand, JkFlag, JkArgument};

fn main() {
    let cmd = JkCommand::new()
        .help("My awesome CLI tool")
        .with_flag(
            JkFlag::new("verbose")
                .with_short("v")
                .with_help("Enable verbose output")
        )
        .with_argument(
            JkArgument::new_choices(&["create", "update", "delete"])
                .required(true)
                .with_help("Action to perform")
        );

    if let Some(args) = cmd.collect() {
        if args.has_flag("verbose") {
            println!("Verbose mode enabled");
        }
        
        if let Some(action) = args.next_argument::<String>() {
            println!("Action: {}", action);
        }
    }
}
```

## Core Concepts

### JkCommand

The root command structure that contains flags, arguments, and subcommands. Created with `JkCommand::new()`.

### JkFlag

Represents command-line flags (e.g., `--verbose`, `-v`). Can include:

- Short forms with `with_short()`
- Required values with `with_argument()`
- Short-circuit behavior with `with_short_curcuit()`

### JkArgument

Defines positional arguments and flag values. Supports:

- Literal values with `new()`
- Choice validation with `new_choices()`

## Argument Collection

Call `collect()` on your command to parse arguments from `std::env::args()`. This returns `CollectedArguments` which provides:

| Method | Purpose |
|--------|---------|
| `get_flag<T>()` | Retrieve a flag value with type conversion |
| `has_flag()` | Check if a flag was provided   |
| `next_argument<T>()` | Pop the next positional argument   |
| `get_subcommand()` | Access nested subcommand arguments  |

## Type System

The library uses the `JkArgumentType` trait for type conversion. Built-in support for:

- Unsigned integers: `u8`, `u16`, `u32`, `u64`
- Floating point: `f32`, `f64`
- `String` and `PathBuf`

Implement `JkArgumentType` for custom types.

## Advanced Features

### Short-circuit Flags

Flags that execute immediately when encountered:

```rust
.with_flag(
    JkFlag::new("version")
        .with_short("v")
        .with_short_curcuit(|| {
            println!("v1.0.0");
            std::process::exit(0);
        })
)
```

The short-circuit function executes during parsing.

### Interactive Prompts

When required arguments are missing, the library automatically prompts using `dialoguer`:

- Choice arguments use `Select` prompts
- Literal arguments use `Input` prompts

### Opinionated Behaviors

The library enforces specific conventions:

1. **Argument Ordering** - Required arguments must come before optional ones
2. **Color Scheme** - Fixed colors (red for errors, yellow for warnings, blue for types)
3. **Help Format** - Structured sections for Flags, Subcommands, and Arguments

## License

This library is licensed under the MIT License.
