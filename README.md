# Rust & OpenSearch

This repository contains examples and demonstrations from the [OpenSearch Milan User Group Meetup](https://www.linkedin.com/posts/opensearchproject-milanusergroup_meetup-performance-affidabilit%C3%A0-activity-7412823181457182720-zKbl/).

## 📚 Presentation Materials

- **Meetup Introduction**: [Intro_Meetup1225_OPENSEARCH.pdf](Intro_Meetup1225_OPENSEARCH.pdf)
- **Technical Presentation**: [Rust and Opensearch.pptx](Rust%20and%20Opensearch.pptx)

## 📖 Overview

This repository demonstrates how to integrate Rust with OpenSearch, showcasing two different approaches to working with OpenSearch in Rust applications:

### Repository Structure

The project is organized as a Cargo workspace with two main modules:

#### 1. **opensearch** - Official OpenSearch Client
Located in the `opensearch/` directory, this module demonstrates the use of the official [opensearch-rs](https://github.com/opensearch-project/opensearch-rs) client (version 2.3.0). It provides examples of:
- Creating indices with custom mappings
- Indexing single documents
- Bulk indexing operations
- Searching documents
- Deleting documents

#### 2. **paro** - High-Level OpenSearch Client
Located in the `paro/` directory, this module showcases a more ergonomic approach using the `opensearch-client` ecosystem with:
- **opensearch-client** (v0.3.1) - High-level client with search and indices features
- **opensearch-dsl** (v0.3.1) - Type-safe query DSL builder
- **opensearch-macro** (v0.3.1) - Derive macros for automatic OpenSearch mapping

This approach provides:
- Automatic document mapping using derive macros
- Type-safe query construction
- Simplified CRUD operations
- Fluent API for search queries

### Docker Environment

The repository includes a `docker-compose.yml` file that sets up:
- **OpenSearch 3.4.0** - Running on port 9200
- **OpenSearch Dashboards 3.4.0** - Running on port 5601

Both services are configured with security disabled for local development and testing.

## 🦀 Getting Started with Rust

### Installing Rust

To get started with Rust, you need to install the Rust toolchain, which includes:
- `rustc` - The Rust compiler
- `cargo` - Rust's package manager and build tool
- `rustup` - The Rust toolchain installer and version manager

#### Installation

The recommended way to install Rust is using `rustup`. Visit the official Rust installation page:

**[https://www.rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)**

For Unix-like systems (Linux, macOS):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

For Windows, download and run the installer from the link above.

#### Verify Installation

After installation, verify that Rust is correctly installed:
```bash
rustc --version
cargo --version
```

### Additional Resources

- **The Rust Book**: [https://doc.rust-lang.org/book/](https://doc.rust-lang.org/book/) - The official Rust programming language book
- **Rust by Example**: [https://doc.rust-lang.org/rust-by-example/](https://doc.rust-lang.org/rust-by-example/) - Learn Rust through practical examples
- **Cargo Book**: [https://doc.rust-lang.org/cargo/](https://doc.rust-lang.org/cargo/) - The official Cargo documentation

## 🚀 Running the Examples

### Prerequisites

1. Install Rust (see above)
2. Install Docker and Docker Compose
3. Clone this repository

### Start OpenSearch

Start the OpenSearch cluster using Docker Compose:

```bash
docker-compose up -d
```

Wait a few seconds for OpenSearch to be ready. You can verify it's running:
```bash
curl http://localhost:9200
```

### Running the Official Client Example

```bash
cd opensearch
cargo run
```

This will demonstrate:
- Index creation with mappings
- Single document indexing
- Bulk operations
- Search queries
- Document deletion

### Running the Paro Client Example

The `paro` example requires environment variables for OpenSearch connection. Create a `.env` file or export the following:

```bash
export OPENSEARCH_URL=http://localhost:9200
```

Then run:
```bash
cd paro
cargo run
```

This will demonstrate:
- Type-safe document definitions using derive macros
- Automatic CRUD operations
- DSL-based query construction
- Search operations with type safety

## 🛠️ Building the Project

Build the entire workspace:
```bash
cargo build
```

Build in release mode:
```bash
cargo build --release
```

## 📝 Key Differences Between the Two Approaches

| Feature | opensearch-rs (Official) | opensearch-client (Paro) |
|---------|--------------------------|---------------------------|
| API Style | Low-level, explicit | High-level, ergonomic |
| Type Safety | Manual JSON serialization | Derive macros, automatic mapping |
| Query Building | JSON construction | Type-safe DSL |
| CRUD Operations | Manual HTTP operations | Automatic trait implementations |
| Learning Curve | Steeper, more verbose | Gentler, more Rust-idiomatic |

## 📄 License

Apache-2.0

## 👤 Author

Alberto Paro

## 🤝 Contributing

Feel free to open issues or submit pull requests to improve the examples!

---

*This repository was created for the OpenSearch Milan User Group Meetup - January 2026*
