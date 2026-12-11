mod common;

#[test]
fn peer_close_gives_disconnected() {
    common::peer_close_disconnect("atp", "atp-6.3.15-linux", "atp_peer_close_gives_disconnected");
}
