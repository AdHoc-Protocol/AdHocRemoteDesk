// What the tests of the host use of the AdHoc runtime and the generator does not ship with it: sockets for loopback tests, made by the
// functions of the runtime ( `sockets` ), as the functions of its network make theirs. The WebSocket, AdHoc Relay, names and DNS the host
// used to copy here come with the runtime now ( protocol/lib ).

#[cfg(test)]
pub mod network {
    pub mod net;
}
