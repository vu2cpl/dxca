//! ureq errors as text **without the URL**.
//!
//! `ureq::Error`'s own `Display` starts with the full request URL, and three
//! of our requests carry a secret there: Telegram's bot token is in the path,
//! ClubLog's `cty.php` key and LoTW's login and password are in the query.
//! Formatting such an error with `{e}` therefore wrote the secret wherever
//! the message went — the alert history, the Alerts page, the service log.
//!
//! Use [`describe`] for any request whose URL holds a secret.

use std::error::Error as _;

/// What went wrong, never where: `status code 503`, or
/// `Network Error: timed out reading response`.
///
/// The detail after the kind is kept only for the kinds whose text ureq
/// builds from the host name, the socket or TLS. The others quote what the
/// server sent back or the proxy setting (`Bad redirection: <location>`),
/// which can hold the same secrets, so they are named and nothing more.
pub(crate) fn describe(e: &ureq::Error) -> String {
    let t = match e {
        ureq::Error::Status(code, _) => return format!("status code {code}"),
        ureq::Error::Transport(t) => t,
    };
    let mut out = t.kind().to_string();
    use ureq::ErrorKind::{ConnectionFailed, Dns, Io, TooManyRedirects};
    if matches!(t.kind(), Dns | ConnectionFailed | Io | TooManyRedirects) {
        if let Some(message) = t.message() {
            out.push_str(&format!(": {message}"));
        }
        if let Some(source) = t.source() {
            out.push_str(&format!(": {source}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// Answers every GET with `reply`; `None` hangs up, which ureq reports as
    /// a transport error.
    fn stub(reply: Option<&'static str>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { break };
                let mut req = Vec::new();
                let mut buf = [0u8; 4096];
                while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                    match stream.read(&mut buf) {
                        Ok(n) if n > 0 => req.extend_from_slice(&buf[..n]),
                        _ => break,
                    }
                }
                if let Some(reply) = reply {
                    let _ = stream.write_all(reply.as_bytes());
                }
            }
        });
        base
    }

    const UNAVAILABLE: &str =
        "HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    /// A redirect ureq cannot follow, quoting the request back.
    const BAD_REDIRECT: &str = "HTTP/1.1 302 Found\r\nLocation: http://[SECRET/\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

    #[test]
    fn a_lotw_failure_never_names_the_login_or_password() {
        for reply in [Some(UNAVAILABLE), Some(BAD_REDIRECT), None] {
            let e =
                crate::lotwreport::download(&stub(reply), "LOGINSECRET", "PASSSECRET").unwrap_err();
            assert!(!e.contains("SECRET"), "leaked: {e}");
            assert!(!e.contains("password"), "leaked: {e}");
            assert!(e.starts_with("LoTW report download: "), "got: {e}");
        }
    }

    #[test]
    fn a_clublog_failure_never_names_the_api_key() {
        for reply in [Some(UNAVAILABLE), Some(BAD_REDIRECT), None] {
            let ep = crate::clublog::Endpoints::single_base(&stub(reply));
            let e = crate::clublog::download_cty(&ep, "KEYSECRET")
                .unwrap_err()
                .to_string();
            assert!(!e.contains("SECRET"), "leaked: {e}");
            assert!(e.starts_with("CTY download: "), "got: {e}");
        }
    }

    #[test]
    fn the_cause_survives() {
        let e = ureq::get(&format!("{}/?k=SECRET", stub(Some(UNAVAILABLE))))
            .call()
            .unwrap_err();
        assert_eq!(describe(&e), "status code 503");

        // Port 1 on loopback: nothing listens there.
        let e = ureq::get("http://127.0.0.1:1/?k=SECRET")
            .call()
            .unwrap_err();
        let text = describe(&e);
        assert!(text.starts_with("Connection Failed: "), "got: {text}");
        assert!(!text.contains("SECRET"), "leaked: {text}");
    }
}
