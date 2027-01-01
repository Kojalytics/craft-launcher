//! One launcher at a time: a second start asks the first to show its window, then exits.
//!
//! The first instance listens on a fixed loopback port. A second start says hello with its
//! version, and the first answers with its own:
//!
//! - the newcomer is the same version or older: the running one shows its window and the newcomer
//!   exits;
//! - the newcomer is newer: the running one quits (unless it's in the middle of installing
//!   something; then it shows itself) and the newcomer takes over. Otherwise starting a new
//!   version while an old one sat in the tray would bring back the old window;
//! - whatever holds the port doesn't answer in our words: it is another program, and the newcomer
//!   starts anyway.
//!
//! The port and the words are this launcher's own. Up to 0.5.1 they were those of the launcher it
//! is built from, so with both installed, starting one brought up the window of the other (or made
//! it quit). Nothing is said on that old port any more, with one exception: when one of *our* old
//! launchers still runs there, it is asked to make way ([`retire_old_launcher`]).
//!
//! The worst another local program can do with any of this is bring the window forward or make the
//! launcher quit.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use artcraft_launcher_core::version::{self, Version};

const PORT: u16 = 47_689;
/// Asks for the window, without a version.
const SHOW: &[u8] = b"kojalytics-launcher:show";
/// `hello <version>`: a second start introduces itself.
const HELLO: &str = "kojalytics-launcher:hello ";
/// `running <version>`: the first instance's answer.
const RUNNING: &str = "kojalytics-launcher:running ";
/// How long a newer start waits for the old one to quit and free the port.
const TAKE_OVER_WITHIN: Duration = Duration::from_secs(10);

/// The port up to 0.5.1, shared with the launcher this one is built from.
const OLD_PORT: u16 = 47_413;
/// The hello up to 0.5.1. Only ever said to a program known to be one of ours.
const OLD_HELLO: &str = "artcraft-launcher:hello ";

/// What another start asks of the running launcher.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// Bring the window forward.
    Show,
    /// A newer launcher is starting: quit so it can take over (or show the window when quitting
    /// now would cut short an install).
    Replace,
}

pub enum Instance {
    /// We're the only one. A request arrives on the receiver whenever another start asks
    /// something; `wake` is called to repaint the (perhaps hidden) window.
    Primary(Receiver<Request>),
    /// Another launcher is running and has been asked to show itself.
    Secondary,
}

/// How whatever holds the port answered our hello.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Answer {
    /// A launcher as new as we are, or newer, which shows its window: we exit.
    Defer,
    /// An older launcher, which quits: we take over the port.
    TakeOver,
    /// Not our launcher.
    Stranger,
}

type Wake = std::sync::Arc<std::sync::OnceLock<Box<dyn Fn() + Send + Sync>>>;

/// This launcher's own version.
fn ours() -> Option<Version> {
    version::parse(env!("CARGO_PKG_VERSION"))
}

/// Claims the instance; `wake` is set later (the UI context doesn't exist yet).
pub fn claim(wake: Wake) -> Instance {
    let instance = claim_on(SocketAddr::from((Ipv4Addr::LOCALHOST, PORT)), ours(), wake);
    if matches!(instance, Instance::Primary(_)) {
        // In the background: finding out who is there must not hold up the window.
        std::thread::spawn(|| retire_old_launcher(SocketAddr::from((Ipv4Addr::LOCALHOST, OLD_PORT)), ours().as_ref(), old_launcher_listens));
    }
    instance
}

fn claim_on(addr: SocketAddr, ours: Option<Version>, wake: Wake) -> Instance {
    if let Ok(listener) = TcpListener::bind(addr) {
        return Instance::Primary(listen(listener, ours, wake));
    }
    match ask(addr, ours.as_ref()) {
        Ok(Answer::Defer) => Instance::Secondary,
        Ok(Answer::TakeOver) => {
            let deadline = Instant::now() + TAKE_OVER_WITHIN;
            while Instant::now() < deadline {
                if let Ok(listener) = TcpListener::bind(addr) {
                    return Instance::Primary(listen(listener, ours, wake));
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            // It stayed (busy installing) and showed its window instead.
            Instance::Secondary
        }
        // The port is taken by something else: run anyway rather than refuse to start.
        Ok(Answer::Stranger) | Err(_) => Instance::Primary(channel().1),
    }
}

/// Asks one of our launchers from before 0.6.0 to quit, if one still runs in the tray: it listens on
/// the old port and would otherwise stay there beside this one. `is_ours` says whether the program on
/// that port is one of them. Anything else there is never spoken to.
fn retire_old_launcher(addr: SocketAddr, ours: Option<&Version>, is_ours: impl Fn(u16) -> bool) {
    let Some(ours) = ours else { return };
    // Nobody there, as on nearly every start: done at once.
    if TcpListener::bind(addr).is_ok() || !is_ours(addr.port()) {
        return;
    }
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_secs(1)) else { return };
    match stream.write_all(format!("{OLD_HELLO}{ours}").as_bytes()) {
        Ok(()) => log::info!("asked the older Kojalytics Launcher to quit"),
        Err(e) => log::warn!("couldn't ask the older Kojalytics Launcher to quit: {e}"),
    }
}

/// Whether the program listening on `port` is a Kojalytics Launcher, by the name it is installed
/// under.
#[cfg(target_os = "macos")]
fn old_launcher_listens(port: u16) -> bool {
    let wait = Duration::from_secs(5);
    let Some(pids) = crate::process::capture("/usr/sbin/lsof", &["-nP", &format!("-iTCP:{port}"), "-sTCP:LISTEN", "-t"], wait) else {
        return false;
    };
    let Some(pid) = pids.lines().next().map(str::trim).filter(|p| p.parse::<u32>().is_ok()) else { return false };
    crate::process::capture("/bin/ps", &["-p", pid, "-o", "comm="], wait).is_some_and(|path| path.contains("/Kojalytics Launcher.app/"))
}

/// Whether the program listening on `port` is a Kojalytics Launcher, by the product name in it.
#[cfg(windows)]
fn old_launcher_listens(port: u16) -> bool {
    let script = format!("(Get-Process -Id (Get-NetTCPConnection -State Listen -LocalPort {port} -ErrorAction Stop)[0].OwningProcess).Product");
    crate::process::capture("powershell", &["-NoProfile", "-NonInteractive", "-Command", &script], Duration::from_secs(20))
        .is_some_and(|product| product.trim() == "Kojalytics Launcher")
}

/// Nowhere else has an old launcher been released.
#[cfg(not(any(target_os = "macos", windows)))]
fn old_launcher_listens(_port: u16) -> bool {
    false
}

/// Answers other starts on `listener` until the receiver is dropped.
fn listen(listener: TcpListener, ours: Option<Version>, wake: Wake) -> Receiver<Request> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 64];
            let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
            let n = stream.read(&mut buf).unwrap_or(0);
            let Some((request, reply)) = buf.get(..n).and_then(|m| answer(m, ours.as_ref())) else { continue };
            if let Some(reply) = reply {
                let _ = stream.write_all(reply.as_bytes());
            }
            drop(stream);
            if tx.send(request).is_err() {
                break;
            }
            if let Some(wake) = wake.get() {
                wake();
            }
        }
    });
    rx
}

/// The running launcher's side: what `message` asks for, and what to answer.
fn answer(message: &[u8], ours: Option<&Version>) -> Option<(Request, Option<String>)> {
    if message == SHOW {
        return Some((Request::Show, None));
    }
    let theirs = std::str::from_utf8(message).ok()?.strip_prefix(HELLO)?;
    let newer = match (version::parse(theirs), ours) {
        (Some(theirs), Some(ours)) => version::is_newer(&theirs, ours),
        _ => false,
    };
    let reply = format!("{RUNNING}{}", ours.map_or_else(|| "unknown".to_string(), ToString::to_string));
    Some((if newer { Request::Replace } else { Request::Show }, Some(reply)))
}

/// The new start's side: says hello to whatever holds the port and reads the answer.
fn ask(addr: SocketAddr, ours: Option<&Version>) -> std::io::Result<Answer> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(1))?;
    let Some(ours) = ours else {
        // Can't compare without our own version: just ask it to show itself.
        stream.write_all(SHOW)?;
        return Ok(Answer::Defer);
    };
    stream.write_all(format!("{HELLO}{ours}").as_bytes())?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut reply = Vec::new();
    // Cut off or too slow: what has arrived says enough.
    let _ = (&mut stream).take(64).read_to_end(&mut reply);
    Ok(verdict(&reply, ours))
}

/// Reads the answer.
fn verdict(reply: &[u8], ours: &Version) -> Answer {
    let Some(running) = std::str::from_utf8(reply).ok().and_then(|r| r.strip_prefix(RUNNING)) else { return Answer::Stranger };
    match version::parse(running) {
        Some(running) if version::is_newer(ours, &running) => Answer::TakeOver,
        _ => Answer::Defer,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(s: &str) -> Version {
        version::parse(s).unwrap()
    }

    fn free_port() -> TcpListener {
        TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap()
    }

    /// A primary on a free loopback port, as version `running`.
    fn primary(running: &str) -> (SocketAddr, Receiver<Request>) {
        let listener = free_port();
        let addr = listener.local_addr().unwrap();
        (addr, listen(listener, Some(v(running)), Wake::default()))
    }

    fn next(rx: &Receiver<Request>) -> Request {
        rx.recv_timeout(Duration::from_secs(5)).unwrap()
    }

    /// Another maker's launcher on `listener`: answers every connection with `reply` and hands back
    /// what it was told.
    fn stranger(listener: TcpListener, reply: &'static [u8]) -> Receiver<Vec<u8>> {
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                let mut buf = [0u8; 64];
                let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
                let n = stream.read(&mut buf).unwrap_or(0);
                let _ = stream.write_all(reply);
                if tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        rx
    }

    // Issue #29: 0.1.2 started while 0.1.0 sat in the tray, and the 0.1.0 window came up
    // offering 0.1.1. A newer start must replace the older one, not show it.
    #[test]
    fn a_newer_start_replaces_an_older_running_launcher() {
        let (addr, rx) = primary("0.6.0");
        assert_eq!(ask(addr, Some(&v("0.6.1"))).ok(), Some(Answer::TakeOver));
        assert_eq!(next(&rx), Request::Replace);
    }

    #[test]
    fn the_same_or_an_older_start_shows_the_running_launcher() {
        let (addr, rx) = primary("0.6.1");
        assert_eq!(ask(addr, Some(&v("0.6.1"))).ok(), Some(Answer::Defer));
        assert_eq!(next(&rx), Request::Show);
        assert_eq!(ask(addr, Some(&v("0.6.0"))).ok(), Some(Answer::Defer));
        assert_eq!(next(&rx), Request::Show);
        assert!(matches!(claim_on(addr, Some(v("0.6.1")), Wake::default()), Instance::Secondary));
    }

    /// The mix-up up to 0.5.1: both launchers shared a port and words, so the one with the higher
    /// version answered our hello, we made way for it, and its window came up instead of ours.
    #[test]
    fn another_makers_launcher_never_comes_up_instead_of_this_one() {
        assert_ne!(PORT, OLD_PORT);
        for reply in [&b"artcraft-launcher:running 0.21.3"[..], b"", b"garbage", &[0xff, 0xfe]] {
            let listener = free_port();
            let addr = listener.local_addr().unwrap();
            let _told = stranger(listener, reply);
            // Even on our own port, it doesn't keep this launcher from starting.
            assert!(matches!(claim_on(addr, Some(v("0.6.0")), Wake::default()), Instance::Primary(_)), "{reply:?}");
        }
        // And what it says to others means nothing here: this launcher neither shows itself nor quits.
        for message in [&b"artcraft-launcher:hello 0.21.3"[..], b"artcraft-launcher:show"] {
            assert_eq!(answer(message, Some(&v("0.6.0"))), None);
        }
    }

    #[test]
    fn on_the_old_port_only_our_own_old_launcher_is_spoken_to() {
        let listener = free_port();
        let addr = listener.local_addr().unwrap();
        let told = stranger(listener, b"artcraft-launcher:running 0.21.3");
        retire_old_launcher(addr, Some(&v("0.6.0")), |_| false);
        assert!(told.recv_timeout(Duration::from_millis(300)).is_err(), "another maker's launcher must hear nothing");
        retire_old_launcher(addr, Some(&v("0.6.0")), |port| port == addr.port());
        assert_eq!(told.recv_timeout(Duration::from_secs(5)).unwrap(), b"artcraft-launcher:hello 0.6.0");
    }

    #[test]
    fn with_nobody_on_the_old_port_nothing_is_looked_up() {
        let addr = free_port().local_addr().unwrap();
        retire_old_launcher(addr, Some(&v("0.6.0")), |_| panic!("nobody is there"));
    }

    #[test]
    fn this_test_program_is_not_taken_for_an_old_launcher() {
        let listener = free_port();
        assert!(!old_launcher_listens(listener.local_addr().unwrap().port()));
    }

    #[test]
    fn answers_are_read_defensively() {
        let old = v("0.6.0");
        assert_eq!(answer(b"kojalytics-launcher:hello 9.9.9", Some(&old)).map(|a| a.0), Some(Request::Replace));
        assert_eq!(answer(b"kojalytics-launcher:hello nonsense", Some(&old)).map(|a| a.0), Some(Request::Show));
        assert_eq!(answer(b"kojalytics-launcher:hello 9.9.9", None).map(|a| a.0), Some(Request::Show));
        assert_eq!(answer(SHOW, Some(&old)), Some((Request::Show, None)));
        assert_eq!(answer(b"hello", Some(&old)), None);
        assert_eq!(answer(&[0xff, 0xfe], Some(&old)), None);
        let new = v("0.6.1");
        assert_eq!(verdict(b"kojalytics-launcher:running 0.6.0", &new), Answer::TakeOver);
        assert_eq!(verdict(b"kojalytics-launcher:running 0.6.1", &new), Answer::Defer);
        assert_eq!(verdict(b"kojalytics-launcher:running unknown", &new), Answer::Defer);
        assert_eq!(verdict(b"garbage", &new), Answer::Stranger);
        assert_eq!(verdict(b"", &new), Answer::Stranger);
    }
}
