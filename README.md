# Coding Agent (Rust)

A coding agent using MiniMax LLM, written in Rust.

## Quick Start

```bash
# Set API key
export MINIMAX_API_KEY="sk-cp-..."

# Run a task
./target/x86_64-unknown-linux-gnu/release/coding-agent "创建 hello.py"

# Interactive mode
./target/x86_64-unknown-linux-gnu/release/coding-agent --interactive
```

## Build

```bash
cargo build --release
```

## Usage

```bash
# Single task
cargo run -- "创建 hello.py"

# Interactive REPL
cargo run -- --interactive

# With API key
cargo run -- --api-key "sk-cp-..." "your task"
```

## Architecture

```
[COMMAND]write:hello.py:print("Hello")[/COMMAND]
          ↓
      LLM outputs command
          ↓
      Agent parses and executes
          ↓
[DONE]Success[/DONE]
```

## License

MIT
