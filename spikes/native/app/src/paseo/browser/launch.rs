//! Delegate a validated address to the platform without constructing a command.

use gpui::Context;
use url::Url;

use super::Browser;

pub(super) enum Outcome {
    Requested,
    #[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "windows"))]
    Unavailable,
    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    Cancelled,
}

impl Outcome {
    pub(super) const fn message(&self) -> Option<&'static str> {
        match self {
            Self::Requested => Some("Opening in the default browser on this computer."),
            #[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "windows"))]
            Self::Unavailable => Some("The system could not open the default browser."),
            #[cfg(any(target_os = "linux", target_os = "freebsd"))]
            Self::Cancelled => None,
        }
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub(super) fn open(url: Url, ticket: u64, cx: &mut Context<'_, Browser>) {
    cx.spawn(async move |this, cx| {
        let result = portal(&url).await;
        let _closed = this.update(cx, |this, cx| this.address_opened(ticket, &result, cx));
    })
    .detach();
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
async fn portal(url: &Url) -> Outcome {
    use ashpd::desktop::open_uri::OpenFileRequest;

    let Ok(uri) = ashpd::Uri::parse(url.as_str()) else {
        return Outcome::Unavailable;
    };
    match OpenFileRequest::default()
        .send_uri(&uri)
        .await
        .and_then(|request| request.response())
    {
        Ok(()) => Outcome::Requested,
        Err(ashpd::Error::Response(ashpd::desktop::ResponseError::Cancelled)) => Outcome::Cancelled,
        Err(_) => Outcome::Unavailable,
    }
}

#[cfg(target_os = "windows")]
pub(super) fn open(url: Url, ticket: u64, cx: &mut Context<'_, Browser>) {
    let task = cx.background_executor().spawn(async move {
        if open::that_detached(url.as_str()).is_ok() {
            Outcome::Requested
        } else {
            Outcome::Unavailable
        }
    });
    cx.spawn(async move |this, cx| {
        let result = task.await;
        let _closed = this.update(cx, |this, cx| this.address_opened(ticket, &result, cx));
    })
    .detach();
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd", target_os = "windows")))]
pub(super) fn open(url: Url, ticket: u64, cx: &mut Context<'_, Browser>) {
    // The GPUI macOS platform delegates to NSWorkspace.
    cx.open_url(url.as_str());
    let entity = cx.entity();
    cx.defer(move |cx| {
        entity.update(cx, |this, cx| {
            this.address_opened(ticket, &Outcome::Requested, cx);
        });
    });
}
