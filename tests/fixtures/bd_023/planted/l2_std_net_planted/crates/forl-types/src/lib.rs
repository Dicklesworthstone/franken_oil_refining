//! BD-023 fixture crate.
#![forbid(unsafe_code)]
pub fn dial() -> bool {
    std::net::TcpStream::connect("127.0.0.1:1").is_ok()
}
