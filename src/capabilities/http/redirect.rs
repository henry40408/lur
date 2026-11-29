//! Redirect following. reqwest's own follower is off: it builds every hop from
//! the caller's headers and compares it only with the previous URL, so a header
//! dropped on a cross-origin hop returns on the next same-origin one. Here each
//! hop is built from the one before it, so a dropped header stays dropped.

use std::time::Instant;

use reqwest::header::{self, HeaderName, HeaderValue};
use reqwest::{Client, Method, Request, Response, StatusCode, Url};

use super::url_allowed;
use crate::policy::Policy;

/// Requests one call may send, the first included.
const MAX_REQUESTS: usize = 10;

/// Headers meant only for the origin the script addressed.
const ORIGIN_BOUND: [HeaderName; 6] = [
    header::AUTHORIZATION,
    header::COOKIE,
    HeaderName::from_static("cookie2"),
    header::PROXY_AUTHORIZATION,
    header::WWW_AUTHENTICATE,
    header::HOST,
];

/// Headers that describe a body, so they go when the body does.
const PAYLOAD: [HeaderName; 4] = [
    header::CONTENT_TYPE,
    header::CONTENT_LENGTH,
    header::CONTENT_ENCODING,
    header::TRANSFER_ENCODING,
];

#[derive(Debug, thiserror::Error)]
pub(super) enum RedirectError {
    #[error(transparent)]
    Send(#[from] reqwest::Error),

    #[error("error following redirect for url ({from}): {why}")]
    Refused { from: Url, why: &'static str },
}

/// Sends `next` and follows its redirects, checking every hop against `policy`.
pub(super) async fn execute(
    client: &Client,
    policy: &Policy,
    mut next: Request,
) -> Result<Response, RedirectError> {
    // `opts.timeout` covers the whole chain, not each hop.
    let deadline = next
        .timeout()
        .and_then(|timeout| Instant::now().checked_add(*timeout));
    // Kept out of `next`: each hop names only the one before it.
    let mut referer = None;
    let mut sent = 0;
    loop {
        let mut hop = next.try_clone().expect("lur.http bodies are buffered");
        if let Some(value) = referer.take() {
            hop.headers_mut().insert(header::REFERER, value);
        }
        if let Some(deadline) = deadline {
            *hop.timeout_mut() = Some(deadline.saturating_duration_since(Instant::now()));
        }
        let response = client.execute(hop).await?;
        sent += 1;
        let Some(target) = redirect_target(&response, next.url()) else {
            return Ok(response);
        };
        if let Err(why) = check_hop(policy, &target, sent) {
            let from = next.url().clone();
            return Err(RedirectError::Refused { from, why });
        }
        referer = referer_for(next.url(), &target);
        retarget(&mut next, response.status(), target);
    }
}

/// Where `response` redirects to; `None` hands it to the script as it is.
fn redirect_target(response: &Response, from: &Url) -> Option<Url> {
    if !matches!(response.status().as_u16(), 301 | 302 | 303 | 307 | 308) {
        return None;
    }
    let location = response.headers().get(header::LOCATION)?;
    from.join(std::str::from_utf8(location.as_bytes()).ok()?)
        .ok()
}

fn check_hop(policy: &Policy, target: &Url, sent: usize) -> Result<(), &'static str> {
    if sent >= MAX_REQUESTS {
        return Err("too many redirects");
    }
    if !url_allowed(policy, target) {
        return Err("redirect target not allowed by the policy");
    }
    if !matches!(target.scheme(), "http" | "https") {
        return Err("redirect target is not http or https");
    }
    Ok(())
}

/// Turns the request that was redirected into the one for `target`.
fn retarget(request: &mut Request, status: StatusCode, target: Url) {
    rewrite_method(request, status);
    if request.url().origin() != target.origin() {
        for name in ORIGIN_BOUND {
            request.headers_mut().remove(name);
        }
    }
    *request.url_mut() = target;
}

/// 303 asks for a GET (a HEAD stays one); 301 and 302 do so only for a POST, as
/// browsers do. 307 and 308 resend the method and body.
fn rewrite_method(request: &mut Request, status: StatusCode) {
    let moved_post = matches!(status, StatusCode::MOVED_PERMANENTLY | StatusCode::FOUND)
        && request.method() == Method::POST;
    if !moved_post && status != StatusCode::SEE_OTHER {
        return;
    }
    if request.method() != Method::HEAD {
        *request.method_mut() = Method::GET;
    }
    *request.body_mut() = None;
    for name in PAYLOAD {
        request.headers_mut().remove(name);
    }
}

/// `from` without credentials or fragment; nothing on https → http.
fn referer_for(from: &Url, to: &Url) -> Option<HeaderValue> {
    if from.scheme() == "https" && to.scheme() == "http" {
        return None;
    }
    let mut referer = from.clone();
    // Both fail only for a URL that cannot carry credentials.
    let _ = referer.set_username("");
    let _ = referer.set_password(None);
    referer.set_fragment(None);
    referer.as_str().parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url(s: &str) -> Url {
        s.parse().unwrap()
    }

    /// The integration tests only have plaintext servers.
    #[test]
    fn an_https_to_http_hop_gets_no_referer() {
        let secure = url("https://a.test/private?q=1");
        assert_eq!(referer_for(&secure, &url("http://a.test/")), None);
    }

    #[test]
    fn a_referer_has_no_credentials_or_fragment() {
        let from = url("https://u:p@a.test/x?q=1#f");
        let referer = referer_for(&from, &url("https://b.test/")).unwrap();
        assert_eq!(referer, "https://a.test/x?q=1");
    }

    #[test]
    fn a_scheme_change_alone_is_a_new_origin() {
        let mut request = Request::new(Method::GET, url("https://a.test:8443/"));
        request
            .headers_mut()
            .insert(header::AUTHORIZATION, HeaderValue::from_static("secret"));
        retarget(&mut request, StatusCode::FOUND, url("http://a.test:8443/"));
        assert!(request.headers().get(header::AUTHORIZATION).is_none());
    }
}
