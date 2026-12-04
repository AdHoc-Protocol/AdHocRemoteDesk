// The parts of the AdHoc runtime this host uses that the generator does not ship with it: protocol/lib holds only what the generated
// code of the host names, and the transport is chosen here, in the code of the host - WebSocket ( the viewer is a page ) and AdHoc
// Relay ( src/relay.rs ). Copies of the files of the runtime ( D:\AdHoc\Generator\Code\InRS\lib ), at the places they have in it, so
// that their `super::` paths reach protocol/lib through the re-exports below. Changed in the copies: their tests are left out, and
// the paths to dns and boyer_moore lead here. A new version of the runtime: copy the files again.

pub mod adhoc {
    pub mod boyer_moore;
    pub mod dns;
}

pub mod network {
    pub use crate::lib::network::*;

    pub mod names;
    #[cfg(test)]
    pub mod net; // `socket_options_net.rs` of the runtime: `std::net` for the tests, their sockets made by `sockets`

    #[allow(non_snake_case)]
    pub mod TCP {
        pub use crate::lib::network::TCP::*;
        // what the module of the runtime brings in for the modules below it
        use crate::lib::adhoc::{BytesDst, BytesSrc};
        use crate::lib::network::engine::{self, Accept, Engine, Frames, Listening, Loop};
        use crate::lib::network::socket_options::SocketOptions;
        use crate::lib::network::TCP::external_connection::{Bans, ConnId, Event, Layers, Owner, Through};
        use std::net::SocketAddr;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        use std::time::Duration;

        pub mod relay;
        pub mod web_socket;
    }
}
