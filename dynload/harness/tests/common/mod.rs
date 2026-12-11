//! Shared helpers of the start / stop tests (not a test target of its own).
#![allow(dead_code)]

use rtpx_dynload_harness::dynload::{TraderEvent, TraderHandle, TraderLibrary};
use std::io::ErrorKind;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub const RELEASE_LIMIT: Duration = Duration::from_secs(60);
/// How long a peer-close test waits for `FrontDisconnected`.
pub const PEER_CLOSE_WAIT: Duration = Duration::from_secs(10);
/// How long `release` may take in a peer-close test.
pub const PEER_CLOSE_RELEASE_LIMIT: Duration = Duration::from_secs(1);

pub fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("environment variable {name} is not set"))
}

pub fn flow_dir(test: &str) -> String {
    let d = PathBuf::from(env("RTPX_TEST_FLOW_DIR")).join(test);
    std::fs::create_dir_all(&d).unwrap();
    format!("{}/", d.display())
}

/// The environment variable naming the test library of a built-in adapter.
pub fn lib_var(adapter_id: &str) -> &'static str {
    match adapter_id {
        "ctp-6.7.7-linux" => "RTPX_TEST_BUNDLED_677_SO",
        "atp-6.3.15-linux" => "RTPX_TEST_ATP_6315_SO",
        other => panic!("no test library for adapter {other}"),
    }
}

/// Open the test library of `adapter_id` as `vendor` with the built-in adapters.
pub fn open(vendor: &str, adapter_id: &str) -> TraderLibrary {
    TraderLibrary::open(vendor, Path::new(&env(lib_var(adapter_id)))).unwrap()
}

/// What the fake front does with a connection after accepting it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Answer {
    /// Keep the socket open; never read or write it.
    Silent,
    /// Close the socket as soon as it is accepted (nothing read or written).
    CloseAtOnce,
}

/// A stand-in for a front: a listener on 127.0.0.1 (port chosen by the system) whose accept
/// thread keeps every accepted socket open ([`Answer::Silent`]) or closes it at once
/// ([`Answer::CloseAtOnce`]).
pub struct FakeFront {
    label: String,
    port: u16,
    stop: Arc<AtomicBool>,
    conns: Arc<Mutex<Vec<TcpStream>>>,
    thread: Option<JoinHandle<()>>,
}

impl FakeFront {
    pub fn start(label: &str) -> FakeFront {
        FakeFront::start_with(label, Answer::Silent)
    }

    pub fn start_with(label: &str, answer: Answer) -> FakeFront {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let stop = Arc::new(AtomicBool::new(false));
        let conns = Arc::new(Mutex::new(Vec::new()));
        let (s, c, l) = (stop.clone(), conns.clone(), label.to_string());
        let thread = std::thread::spawn(move || {
            while !s.load(Ordering::SeqCst) {
                match listener.accept() {
                    Ok((sock, peer)) => {
                        println!("ACCEPT {l} port {port} from {peer}");
                        sock.set_nonblocking(false).unwrap();
                        if answer == Answer::CloseAtOnce {
                            let _ = sock.shutdown(Shutdown::Both);
                            println!("FRONT {l} closed the accepted connection at once");
                        }
                        c.lock().unwrap().push(sock);
                    }
                    Err(e) if e.kind() == ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    Err(e) => panic!("accept on port {port}: {e}"),
                }
            }
            drop(listener);
        });
        println!("FRONT {label} listening on 127.0.0.1:{port} answer={answer:?}");
        FakeFront { label: label.to_string(), port, stop, conns, thread: Some(thread) }
    }

    pub fn address(&self) -> String {
        format!("tcp://127.0.0.1:{}", self.port)
    }

    pub fn accepted(&self) -> usize {
        self.conns.lock().unwrap().len()
    }

    /// Stop listening, then close every accepted connection.
    pub fn close(&mut self) {
        if let Some(t) = self.thread.take() {
            self.stop.store(true, Ordering::SeqCst);
            t.join().unwrap();
            let mut conns = self.conns.lock().unwrap();
            let n = conns.len();
            for c in conns.drain(..) {
                let _ = c.shutdown(Shutdown::Both);
            }
            println!("FRONT {} closed: listener stopped, {} accepted connection(s) closed", self.label, n);
        }
    }
}

impl Drop for FakeFront {
    fn drop(&mut self) {
        self.close();
    }
}

/// Receive events until `done` matches one or `limit` passes; every event is printed with its
/// time since `t0`. Returns whether `done` matched and every event received.
pub fn wait_for(
    rx: &Receiver<TraderEvent>,
    label: &str,
    t0: Instant,
    limit: Duration,
    done: impl Fn(&TraderEvent) -> bool,
) -> (bool, Vec<TraderEvent>) {
    let deadline = Instant::now() + limit;
    let mut seen = Vec::new();
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(ev) => {
                println!("EVENT {label} +{}ms {ev:?}", t0.elapsed().as_millis());
                let hit = done(&ev);
                seen.push(ev);
                if hit {
                    return (true, seen);
                }
            }
            Err(RecvTimeoutError::Timeout) => return (false, seen),
            Err(RecvTimeoutError::Disconnected) => panic!("{label}: event channel disconnected"),
        }
    }
}

/// Release `h` on this thread and return how long it took. A watchdog ends the process (exit
/// code 3) if release has not returned within `RELEASE_LIMIT`.
pub fn release_watched(h: TraderHandle<'_>, label: &str) -> Duration {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let l = label.to_string();
    let dog = std::thread::spawn(move || {
        if let Err(RecvTimeoutError::Timeout) = rx.recv_timeout(RELEASE_LIMIT) {
            println!("RELEASE_HUNG {l}: release() did not return within {} s", RELEASE_LIMIT.as_secs());
            std::process::exit(3);
        }
    });
    let t = Instant::now();
    h.release();
    let took = t.elapsed();
    tx.send(()).unwrap();
    dog.join().unwrap();
    println!("RELEASE {label} returned in {}ms", took.as_millis());
    took
}

/// Events still arriving within `window` after release (printed, returned).
/// Release closes the event channel: `Disconnected` ends the wait (the events taken before it are
/// returned), and the channel must be closed within `window`.
pub fn after_release(rx: &Receiver<TraderEvent>, label: &str, window: Duration) -> Vec<TraderEvent> {
    let t0 = Instant::now();
    let deadline = t0 + window;
    let mut seen = Vec::new();
    let closed = loop {
        match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(ev) => {
                println!("EVENT {label}/after-release +{}ms {ev:?}", t0.elapsed().as_millis());
                seen.push(ev);
            }
            Err(RecvTimeoutError::Timeout) => break false,
            Err(RecvTimeoutError::Disconnected) => break true,
        }
    };
    println!("AFTER_RELEASE {label} {} event(s) within {} ms; channel closed: {closed}", seen.len(), window.as_millis());
    assert!(closed, "{label}: event channel still open {} ms after release", window.as_millis());
    seen
}

/// Open the library, create one object, start it against a fake front that closes every
/// connection as soon as it accepts it, wait up to `PEER_CLOSE_WAIT` for FrontDisconnected
/// (its reason code is recorded, no expectation), release within `PEER_CLOSE_RELEASE_LIMIT`.
pub fn peer_close_disconnect(vendor: &str, adapter_id: &str, test: &str) {
    let lib = open(vendor, adapter_id);
    assert_eq!(lib.adapter_id(), adapter_id);
    println!("api_version = {:?}", lib.api_version());
    let mut h = lib.create_trader(&flow_dir(test)).unwrap();
    let front = FakeFront::start_with(adapter_id, Answer::CloseAtOnce);
    let t0 = Instant::now();
    let rx = h.start(&front.address()).unwrap();
    let (disconnected, seen) =
        wait_for(&rx, adapter_id, t0, PEER_CLOSE_WAIT, |e| matches!(e, TraderEvent::FrontDisconnected(_)));
    println!("SEQUENCE {adapter_id} peer-close {seen:?} disconnected={disconnected} accepted={} (+{} ms)", front.accepted(), t0.elapsed().as_millis());
    if let Some(TraderEvent::FrontDisconnected(reason)) = seen.last() {
        println!("DISCONNECT_REASON {adapter_id} {reason} (0x{reason:x})");
    }
    let took = release_watched(h, adapter_id);
    after_release(&rx, adapter_id, Duration::from_millis(500));
    drop(front);
    assert!(disconnected, "{adapter_id}: no FrontDisconnected within {PEER_CLOSE_WAIT:?}; events {seen:?}");
    assert!(took <= PEER_CLOSE_RELEASE_LIMIT, "{adapter_id}: release took {took:?}");
}
