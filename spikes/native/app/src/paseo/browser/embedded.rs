//! GPUI owns one GTK/WebKitGTK window on the authenticated selection.

use std::os::unix::fs::MetadataExt as _;
use std::process::Stdio;
use std::time::Duration;

use gpui::{
    Context, Div, ParentElement as _, StatefulInteractiveElement as _, Styled as _, div, px,
};
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    process::{Child, ChildStdin, Command},
    sync::{mpsc, oneshot},
    time::timeout,
};
use url::Url;
use vessel_app_kit::{Tokens, Type, TypeExt as _, outline_button, theme::spacing};

use super::{Browser, Scope, policy};

const HELPER: &str = "/usr/libexec/vessel-gpui/vessel-gpui-webview";
const START_LIMIT: Duration = Duration::from_secs(20);
const CLOSE_LIMIT: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(super) struct Embedded {
    opening: u64,
    session: Option<Session>,
    status: Option<&'static str>,
}

struct Session {
    scope: Scope,
    stop: Option<oneshot::Sender<()>>,
}

impl Embedded {
    pub(super) fn retire_if_stale(&mut self, scope: Option<&Scope>) {
        if self
            .session
            .as_ref()
            .is_some_and(|session| scope != Some(&session.scope))
        {
            self.retire();
        }
    }

    fn retire(&mut self) {
        if let Some(session) = &mut self.session
            && let Some(stop) = session.stop.take()
        {
            drop(stop);
            self.status = Some("Closing the isolated window…");
        }
    }

    fn accept(&mut self, opening: u64, update: Update) {
        if self.opening != opening {
            return;
        }
        match update {
            Update::Ready => {
                if self
                    .session
                    .as_ref()
                    .is_some_and(|session| session.stop.is_some())
                {
                    self.status = Some("Isolated window is open.");
                }
            }
            Update::Closed => {
                self.session = None;
                self.status = None;
            }
            Update::Failed(error) => {
                self.session = None;
                self.status = Some(error.message());
            }
        }
    }
}

impl Browser {
    fn open_embedded(&mut self, scope: &Scope, cx: &mut Context<'_, Self>) {
        if self.embedded.session.is_some() || self.scope(cx).as_ref() != Some(scope) {
            return;
        }
        let address = self.address.text(cx);
        let Some(url) = policy::web_address(&address) else {
            self.embedded.status =
                Some("Enter a complete HTTP or HTTPS address without credentials.");
            cx.notify();
            return;
        };

        self.embedded.opening = self.embedded.opening.wrapping_add(1);
        let opening = self.embedded.opening;
        let (stop, stopped) = oneshot::channel();
        self.embedded.session = Some(Session {
            scope: scope.clone(),
            stop: Some(stop),
        });
        self.embedded.status = Some("Opening the isolated window…");
        let (updates, mut receiver) = mpsc::channel(2);
        drop(self.page.runtime.spawn(async move {
            let update = match supervise(url, stopped, &updates).await {
                Ok(()) => Update::Closed,
                Err(error) => Update::Failed(error),
            };
            let _closed = updates.send(update).await;
        }));
        cx.spawn(async move |this, cx| {
            while let Some(update) = receiver.recv().await {
                if this
                    .update(cx, |this, cx| {
                        let scope = this.scope(cx);
                        this.embedded.retire_if_stale(scope.as_ref());
                        this.embedded.accept(opening, update);
                        cx.notify();
                    })
                    .is_err()
                {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    pub(super) fn embedded_controls(&self, tokens: &Tokens, cx: &mut Context<'_, Self>) -> Div {
        let status = self.embedded.status;
        let mut row = div().flex().items_center().gap(px(spacing::S2));
        if let Some(session) = &self.embedded.session {
            let opening = self.embedded.opening;
            row = row.child(
                outline_button(
                    "paseo-webview-close",
                    "Close Isolated WebView",
                    session.stop.is_some(),
                    tokens,
                )
                .on_click(cx.listener(move |this, _event, _window, cx| {
                    if this.embedded.opening == opening {
                        this.embedded.retire();
                        cx.notify();
                    }
                })),
            );
        } else if let Some(scope) = self.shown_scope.clone() {
            row = row.child(
                outline_button("paseo-webview-open", "Open Isolated WebView", true, tokens)
                    .on_click(cx.listener(move |this, _event, _window, cx| {
                        this.open_embedded(&scope, cx);
                    })),
            );
        }
        row.children(status.map(|text| {
            div()
                .type_(Type::Meta)
                .text_color(tokens.neutral.foreground_muted)
                .child(text)
        }))
    }
}

enum Update {
    Ready,
    Closed,
    Failed(Failure),
}

enum Failure {
    Install,
    Startup,
    Exited,
}

impl Failure {
    const fn message(&self) -> &'static str {
        match self {
            Self::Install => "Install the Linux package with the isolated WebView helper.",
            Self::Startup => {
                "The WebView could not initialize its display, sandbox or origin policy."
            }
            Self::Exited => "The isolated WebView stopped unexpectedly.",
        }
    }
}

async fn supervise(
    url: Url,
    mut stopped: oneshot::Receiver<()>,
    updates: &mpsc::Sender<Update>,
) -> Result<(), Failure> {
    let trusted = tokio::select! {
        () = async { let _closed = (&mut stopped).await; } => return Ok(()),
        checked = tokio::task::spawn_blocking(installed) => checked.unwrap_or(false),
    };
    if !trusted {
        return Err(Failure::Install);
    }

    let mut child = command().spawn().map_err(|_source| Failure::Startup)?;
    let mut stdin = child.stdin.take().ok_or(Failure::Startup)?;
    let mut stdout = child.stdout.take().ok_or(Failure::Startup)?;
    let mut ready = [0; 6];
    let initialize = async {
        stdin.write_all(url.as_str().as_bytes()).await?;
        stdin.write_all(b"\n").await?;
        let _read = stdout.read_exact(&mut ready).await?;
        Ok::<_, std::io::Error>(())
    };
    let initialized = tokio::select! {
        _stop = &mut stopped => {
            close(&mut child, stdin).await;
            return Ok(());
        }
        result = timeout(START_LIMIT, initialize) => matches!(result, Ok(Ok(()))),
    };
    if !initialized || &ready != b"READY\n" {
        close(&mut child, stdin).await;
        return Err(Failure::Startup);
    }
    // The status channel is one-way and carries no URL or browser data.
    if updates.send(Update::Ready).await.is_err() {
        close(&mut child, stdin).await;
        return Ok(());
    }

    tokio::select! {
        _stop = stopped => {
            close(&mut child, stdin).await;
            Ok(())
        }
        exit = child.wait() => {
            if exit.is_ok_and(|status| status.success()) { Ok(()) } else { Err(Failure::Exited) }
        }
    }
}

async fn close(child: &mut Child, input: ChildStdin) {
    drop(input);
    if !matches!(timeout(CLOSE_LIMIT, child.wait()).await, Ok(Ok(_))) {
        let _gone = child.kill().await;
    }
}

fn command() -> Command {
    let mut command = Command::new(HELPER);
    let _configured = command
        .env_clear()
        .current_dir("/")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    // Pass only display/session discovery and locale. The helper starts no
    // commands derived from the URL and receives no daemon or workspace secrets.
    for key in [
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
        "XAUTHORITY",
        "HOME",
        "LANG",
        "LC_ALL",
        "GDK_BACKEND",
    ] {
        if let Some(value) = std::env::var_os(key) {
            let _configured = command.env(key, value);
        }
    }
    command
}

fn installed() -> bool {
    for directory in ["/usr", "/usr/libexec", "/usr/libexec/vessel-gpui"] {
        if !std::fs::symlink_metadata(directory).is_ok_and(|metadata| {
            metadata.is_dir() && metadata.uid() == 0 && metadata.mode() & 0o022 == 0
        }) {
            return false;
        }
    }
    std::fs::symlink_metadata(HELPER).is_ok_and(|metadata| {
        metadata.is_file()
            && metadata.uid() == 0
            && metadata.mode() & 0o7022 == 0
            && metadata.mode() & 0o111 != 0
    })
}
