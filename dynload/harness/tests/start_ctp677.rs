mod common;

#[test]
fn peer_close_gives_disconnected() {
    common::peer_close_disconnect("ctp", "ctp-6.7.7-linux", "ctp677_peer_close_gives_disconnected");
}
