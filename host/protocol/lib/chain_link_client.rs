// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! A client over TLS: the glue of the client and the record layer, there only with both of them.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use crate::lib::network::TCP::{Client, ExternalConnection};

impl Client {
    /// TLS: `name` - what the server's certificate has to carry, `alpn` - the protocol to ask for.
    pub fn connect_tls(
        &self,
        server: SocketAddr,
        name: &str,
        alpn: Option<&str>,
        timeout: Option<Duration>,
        on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
    ) -> std::io::Result<()> {
        self.connect_chain(crate::lib::chain::Chain::default().tls(name, alpn), server, timeout, on_connected)
    }
}
