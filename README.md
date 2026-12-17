# Building Your First MCP Server with Rust

Sample code for my [Rust MCP Server](https://davemccollough.com/2026/12/17/building-your-first-mcp-server-with-rust/) blog post. This Rust MCP server exposes a single tool, `count_words`.

## Quick start

- With Rust and Node.js installed, run these commands from the project root:

```
cargo build
npx @modelcontextprotocol/inspector ./target/debug/rust-mcp-server
```

- On Windows, add .exe to the server path.

- In MCP Inspector, connect to the server and select Tools `count_words`.
- Enter This is my first MCP server built with Rust. and select Execute Tool.
- Expected result: Word count: 9
