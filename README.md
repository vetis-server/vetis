# VeTiS Networking Platform

[![Crates.io downloads](https://img.shields.io/crates/d/vetis)](https://crates.io/crates/vetis) [![crates.io](https://img.shields.io/crates/v/vetis?style=flat-square)](https://crates.io/crates/vetis) [![Build Status](https://github.com/vetis-server/vetis/actions/workflows/rust.yml/badge.svg?event=push)](https://github.com/ararog/vetis-server/actions/workflows/rust.yml) ![Crates.io MSRV](https://img.shields.io/crates/msrv/vetis) [![Documentation](https://docs.rs/vetis/badge.svg)](https://docs.rs/vetis/latest/vetis) [![MIT licensed](https://img.shields.io/badge/license-MIT-blue.svg)](https://github.com/vetis-server/vetis/blob/main/LICENSE.md)  [![codecov](https://codecov.io/gh/vetis-server/vetis/graph/badge.svg?token=T0HSBAPVSI)](https://codecov.io/gh/vetis-server/vetis)

## A blazingly fast, minimalist networking built for modern Rust solutions

VeTiS is a lightweight yet powerful web server that brings simplicity and performance together. Designed with Rust's safety guarantees in mind, it delivers HTTP/1, HTTP/2, and HTTP/3 support with a clean, intuitive API that makes building web services a breeze.

## History

VeTiS started as a component of deboa-tests, a private crate used by deboa http client for integration testing purposes, as it got more features, like HTTP1/2 and 3 support, alongside TLS, I realized project could be reused somehow.

So with reusability in mind, I started EasyHttpMock, a project which aims to be a quick and easy way to start a mock server for integration purposes, it didn't took too much to realized this internal http server used by EasyHttpMock could be reused for other purposes than simply be a mock server.

That's why VeTiS came to reality, by taking advantage of what I started on deboa-tests for testing purposes, it turned into a complete http server project, the goal is make it very flexible, while keeping it small and fast.

Nowadays, this repository only contains vetis and vetis-macros, vetis is the core API for async runtimes implementations like vetis-tokio, vetis-smol, vetis-compio and vetis-glommio.

## Why VeTiS?

- **Minimalist Design**: Focus on what matters - serving HTTP requests efficiently
- **Flexible Runtime**: Choose between Tokio, Compio, Glommio or Smol async runtimes
- **Protocol Support**: Full HTTP/1, HTTP/2, and HTTP/3 implementation
- **Secure by Default**: Built-in TLS support with modern cryptography
- **Zero-Cost Abstractions**: Leverage Rust's performance without overhead

## Quick Start

Add VeTiS to your `Cargo.toml`:

```toml
vetis-tokio = { version = "0.1.0" }
```

## Usage Example

Here's how simple it is to create a web server with VeTiS:

```rust
use http::Version;
use hyper::StatusCode;
use vetis::{
    security::TlsConfig,
    server::{ServerConfig},
    host::HostConfig,
};
use vetis_macros::status_pages;
use vetis_matchers::request::{PathMatcher, PathMatcherConfig};
use vetis_tokio::{
    host::Host,
    hook::{handler_fn, HandlerHook}
    Vetis, VetisServer as _
};

pub(crate) const CA_CERT: &str = "certs/ca.der";
pub(crate) const SERVER_CERT: &str = "certs/server.der";
pub(crate) const SERVER_KEY: &str = "certs/server.key.der";

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    env_logger::Builder::from_env(env_logger::Env::default().filter_or("RUST_LOG", "error")).init();

    let security_config = TlsConfig::builder()
        .ca_file(CA_CERT)
        .cert_file(SERVER_CERT)
        .key_file(SERVER_KEY)
        .build()?;

    let localhost_config = HostConfig::builder()
        .hostname("localhost")
        .tls(security_config)
        .root_directory("/home/rogerio/Downloads")
        .header("alt-svc", "h3=:8443")
        .add_status_pages(404, "404.html")
        .add_status_pages(500, "500.html")
        .add_bind_addresses(
            Ipv4Addr::UNSPECIFIED,
            8443,
        );

    let root_path = HandlerHookConfig::builder()
        .matcher(PathMatcher::new(
            PathMatcherConfig::builder()
                .add_path("/hello*")
                .build()?,
        ))
        .handler(handler_fn(|_request| async move {
            let response = vetis::Response::builder()
                .status(StatusCode::OK)
                .text("Hello from localhost");
            Ok(response)
        }))
        .build()?;

    localhost_host.add_hook(root_path);

    let health_path = HandlerHookConfig::builder()
        .matcher(PathMatcher::new(
            PathMatcherConfig::builder()
                .add_path("/health*")
                .build()?,
        ))
        .handler(handler_fn(|_request| async move {
            let response = vetis::Response::builder()
                .status(StatusCode::OK)
                .text("Health check");
            Ok(response)
        }))
        .build()?;

    localhost_host.add_hook(health_path);

    let mut server = Vetis::builder()
        .add_host(localhost_host.build()?).await?
        .build();

    server.run().await?;

    server
        .stop()
        .await?;

    Ok(())
}
```

## Overview

Nowadays, vetis is a netwoking platform which has a very modular approach, below you can find more information about vetis architecture and its layers.

### Architecture

The entire vetis architecture consists of the following key components behind each runtime crate:

1. Server
2. Hosts
3. Hooks
4. Matchers

See below how thei interact with each other:

![Vetis Architecture](./vetis_architecture.jpg)

### Layers

We can see the vetis layers in the way as it is described below:

![Vetis Layers](./vetis_layers.png)

### Crates

Vetis project contains several crates which are organized into the following groups:

#### Core and runtime ecosystem

[vetis](https://github.com/vetis-server/vetis), [vetis-tokio](https://github.com/vetis-server/vetis-tokio), [vetis-smol](https://github.com/vetis-server/vetis-smol), vetis-compio, vetis-glommio

#### Security and traffic management

[vetis-auth](https://github.com/vetis-server/vetis-auth), [vetis-matchers](https://github.com/vetis-server/vetis-matchers), [vetis-rev-proxy](https://github.com/vetis-server/vetis-rev-proxy), [vetis-proxy](https://github.com/vetis-server/vetis-proxy), [vetis-rewrite](https://github.com/vetis-server/vetis-rewrite), [vetis-redir](https://github.com/vetis-server/vetis-redir)

#### Observability and performance

[vetis-log](https://github.com/vetis-server/vetis-log), [vetis-otel](https://github.com/vetis-server/vetis-otel), [vetis-cache](https://github.com/vetis-server/vetis-cache), [vetis-encode](https://github.com/vetis-server/vetis-encode)

#### Additional networking capabilities

[vetis-ws](https://github.com/vetis-server/vetis-ws), [vetis-wt](https://github.com/vetis-server/vetis-wt), [vetis-dns](https://github.com/vetis-server/vetis-dns), [vetis-static](https://github.com/vetis-server/vetis-static), [vetis-asgi](https://github.com/vetis-server/vetis-asgi), [vetis-wsgi](https://github.com/vetis-server/vetis-wsgi)

## Benchmarks

See [BENCHMARKS.md](BENCHMARKS.md) for detailed benchmark results.

## Roadmap

Phase 1 — Production Ready Server (in progress)

Phase 2 — Enterprise gateway

Phase 3 — Developer ecosystem

Phase 4 — Differentiation

Phase 5 — Kubernetes Gateway and Cloud-Native Networking

## License

Licensed under either of

- Apache License, Version 2.0
  (LICENSE-APACHE or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license
  (LICENSE-MIT or <https://opensource.org/licenses/MIT>)

at your option.

## Author

Rogerio Pereira Araujo <rogerio.araujo@gmail.com>
