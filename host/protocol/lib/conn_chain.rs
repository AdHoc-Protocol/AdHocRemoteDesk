// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! What the bytes of a connection go through: chosen here, run in the native library, in one call
//! a buffer each way.
//!
//! ```text
//! Chain::default().tls("host", Some("http/1.1"))
//! ```
//!
//! The Noise of a connection is not chosen here: `[Noise]` of the description of its protocol declares it, and the generated code
//! hands it to the connection as it seats the protocol layer ( [`ExternalConnection::secure`] ); the library puts it inside TLS.
//!
//! [`ExternalConnection::secure`]: crate::lib::network::TCP::external_connection::ExternalConnection::secure
//!
//! The frames of a WebSocket join in by themselves: a WebSocket connection has them. On the way out
//! each layer only writes down what is to be done to this buffer, the last one sends it all into
//! the library; on the way in that call opens TLS, cuts the frames and opens Noise, and the
//! connection gets the plaintext. Control frames, and whatever is not plain data, stay with the
//! decoder of the WebSocket.
//!
//! Needs the native library at run time ([`crate::lib::crypto`]); a connection with no chain never
//! touches it.
//!
//! The core of the network does not name the chain: it keeps it in a slot ( [`Layers`] ) that [`ExternalConnection::secure`],
//! defined here, sets, and a host and a client take a chain as what it goes [`Through`] - `server::Builder::chain` /
//! `choose_chain`, `client::Client::connect_chain`. A host whose code names no chain has none of this.

use std::ffi::CString;
use std::sync::Arc;

use crate::lib::adhoc::{BytesDst, BytesSrc};
use crate::lib::network::TCP::external_connection::{ExternalConnection, Layered, Layers, NoiseState, Through};

/// The record layer of a socket: TLS, the frames of a WebSocket and the records of Noise in one call of the native library
/// ( [`link::Link`] ). TLS ( [`Chain::tls`] ) and Noise set it on the chain; a connection with neither has none of it.
#[path = "chain_link.rs"]
pub mod link;

// the sizes the buffers of the engine are made for: the engine has them, the chain takes them from there
pub(crate) use crate::lib::network::engine::{HEADERS, RECORD_BUFFER, TLS_HEADER, TLS_MAX_RECORD, TLS_OVERHEAD, TLS_TAG};
pub use crate::lib::network::engine::{NOISE_HEADER, NOISE_RECORD};

pub(crate) const TLS_MAX_DATA: usize = 16384;
/// The longest record of the connection's own.
pub(crate) const CONTROL_RECORD: usize = TLS_OVERHEAD + 5;
/// What `adhoc_tls_handshake` wants free to write into.
pub(crate) const FLIGHT_ROOM: usize = 16645;

pub(crate) const WS_NEW_FRAME: i32 = 0;
pub(crate) const WS_DATA: i32 = 1;
pub(crate) const WS_OTHER: i32 = 2;

/// Handshake / key length (`NoiseNK.KEY`).
pub const KEY: usize = 32;

/// The patterns of the Noise Protocol Framework. NK: the client knows the server. IK: and proves
/// itself in its first message. XX: neither knows the other beforehand. KK: both know.
pub const PATTERN_NK: i32 = 0;
pub const PATTERN_IK: i32 = 1;
pub const PATTERN_XX: i32 = 2;
pub const PATTERN_KK: i32 = 3;

/// Decides who may come in, by the key the other side has proved.
pub type OnPeer = Arc<dyn Fn(&[u8; KEY]) -> bool + Send + Sync>;

/// How the Noise of a chain goes around the sink and the source of a connection ( `network::noise_adapter` ): `initiator` writes the
/// first message, `wake` wakes the transmit of the connection, the last is the connection: torn down, the records opened after go
/// nowhere.
pub(crate) struct NoiseOps {
    pub(crate) wrap: fn(
        &Chain,
        bool,
        Box<dyn BytesDst>,
        Box<dyn BytesSrc>,
        Box<dyn FnMut() + Send>,
        std::sync::Weak<crate::lib::network::TCP::external_connection::ExternalConnection>,
    ) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>, NoiseState),
}

/// The choice of what lies between the socket and the protocol layer of a connection.
#[derive(Clone)]
pub struct Chain {
    pub(crate) tls_host: Option<CString>,
    pub(crate) tls_alpn: Option<Vec<u8>>,
    pub(crate) tls_server: i64,
    pub(crate) pattern: i32,
    pub(crate) static_secret: Option<[u8; KEY]>,
    /// The public key of `static_secret`, computed once for all the handshakes of this chain.
    pub(crate) static_public: std::sync::OnceLock<[u8; KEY]>,
    pub(crate) peer: Option<[u8; KEY]>,
    pub(crate) on_peer: Option<OnPeer>,
    pub(crate) tx_limit: i64,
    /// The record layer TLS or Noise set ( [`link`] ).
    pub(crate) records: Option<&'static crate::lib::network::engine::RecordOps>,
    /// The Noise of the chain ( `noise` ).
    pub(crate) noising: Option<&'static NoiseOps>,
}

impl Default for Chain {
    fn default() -> Self {
        Self {
            tls_host: None,
            tls_alpn: None,
            tls_server: 0,
            pattern: -1,
            static_secret: None,
            static_public: std::sync::OnceLock::new(),
            peer: None,
            on_peer: None,
            tx_limit: 0,
            records: None,
            noising: None,
        }
    }
}

impl Chain {
    /// The client's end with no TLS: what is inside stays.
    pub(crate) fn without_tls(mut self) -> Self {
        self.tls_host = None;
        self.tls_alpn = None;
        self
    }

    /// A chain a host or a client chose in code: TLS alone. Noise is of the protocol layer.
    pub(crate) fn tls_only(&self) {
        assert!(self.pattern < 0, "Noise of a connection is set by [Noise] of its description, not in code");
    }

    /// After how many records this end renews its key of TLS and asks the peer to renew its own
    /// (KeyUpdate); 0, by default - when the library sees fit. For tests, mostly.
    pub fn tls_tx_limit(mut self, records: i64) -> Self {
        self.tx_limit = records;
        self
    }

    /// This end of this chain has TLS.
    pub(crate) fn has_tls_for(&self, server: bool) -> bool {
        if server {
            self.tls_server != 0
        } else {
            self.tls_host.is_some()
        }
    }

    /// The chain the core keeps in its slot ( [`Layers`] ): a chain is all that is ever put there.
    #[inline]
    pub(crate) fn of(layers: &dyn Layers) -> &Chain {
        layers.any().downcast_ref().expect("the slot of a chain holds a Chain")
    }
}

/// What the core asks of a chain: the core keeps it in a slot and does not name it.
impl Layers for Chain {
    #[inline]
    fn tls(&self, server: bool) -> Option<&'static crate::lib::network::engine::RecordOps> {
        if self.has_tls_for(server) {
            Some(self.records.expect("TLS of a chain is set by `chain::link`"))
        } else {
            None
        }
    }

    #[inline]
    fn noised(&self) -> bool {
        0 <= self.pattern
    }

    fn wrap(
        &self,
        initiator: bool,
        sink: Box<dyn BytesDst>,
        source: Box<dyn BytesSrc>,
        wake: Box<dyn FnMut() + Send>,
        of: std::sync::Weak<ExternalConnection>,
    ) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>, NoiseState) {
        (self.noising.expect("the Noise of a chain is set by `noise`").wrap)(self, initiator, sink, source, wake, of)
    }

    fn any(&self) -> &dyn std::any::Any {
        self
    }
}

impl ExternalConnection {
    /// The Noise of the socket this connection is seated on, as `[Noise]` of the description of its protocol layer declares it:
    /// for the generated code, which calls it from its `seat_on` every time the protocol layer is seated, before the handshake.
    /// The transport applies it right after the seat - this end starts the handshake when it made the connection. `None` - the
    /// connection is refused: there are no keys for it, and the generated code has told the failure already.
    pub fn secure(&self, chain: Option<Chain>) {
        if let Some(c) = &chain {
            assert!(!c.has_tls_for(true) && !c.has_tls_for(false), "TLS of a connection is chosen by its host or client, not by [Noise]");
            assert!(
                c.pattern != PATTERN_XX || self.udp.get().is_none(),
                "Noise XX takes three messages, a UDP handshake two: [Noise] of a UDP connection is NK, IK or KK"
            );
        }
        *self.secured.lock() = Some(chain.map(|c| Arc::new(c) as Arc<dyn Layers>));
    }
}

/// A chain a host or a client takes in code ( `server::Builder::chain`, `client::Client::connect_chain` ): TLS alone.
impl Through for Chain {
    fn layered(self) -> Layered {
        self.tls_only();
        Layered(Arc::new(self))
    }
}

/// A chain a host chooses for a connection by where it comes from ( `server::Builder::choose_chain` ): TLS alone.
impl Through for Arc<Chain> {
    fn layered(self) -> Layered {
        self.tls_only();
        Layered(self)
    }
}
