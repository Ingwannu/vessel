//! Resolve passive desktop requests through the same authenticated clients as
//! navigation. Superseded work cannot replace a person's newer selection.

use gpui::{AsyncWindowContext, Context, Task, WeakEntity, Window};
use tokio::{runtime::Handle, sync::watch};
use vessel_app_link::paseo::transport::{PaseoClient, PaseoConnection, PaseoError};

use super::{Desktop, Route};
use crate::paseo::{
    Selection,
    desktop_entry::{
        self, LaunchError, LaunchEvent, LaunchInbox, LaunchRequest, LaunchRoute, ResolvedLaunch,
    },
};

struct Dispatch {
    navigation: watch::Receiver<()>,
    selection: Selection,
    origin: PaseoClient,
    active: PaseoClient,
    runtime: Handle,
}

pub(super) fn follow(
    mut inbox: LaunchInbox,
    window: &Window,
    cx: &mut Context<'_, Desktop>,
) -> Task<()> {
    cx.spawn_in(window, async move |this, cx| {
        let mut ready = inbox.next().await;
        while let Some(event) = ready {
            match event {
                #[cfg(any(target_os = "linux", windows))]
                LaunchEvent::Reopen => {
                    activate(&this, cx);
                    ready = inbox.next().await;
                }
                LaunchEvent::Navigate(request) => {
                    ready = dispatch(request, &mut inbox, &this, cx).await;
                }
            }
        }
    })
}

async fn dispatch(
    request: LaunchRequest,
    inbox: &mut LaunchInbox,
    this: &WeakEntity<Desktop>,
    cx: &mut AsyncWindowContext,
) -> Option<LaunchEvent> {
    let dispatch = this
        .update(cx, |this, cx| this.launch_dispatch(&request, cx))
        .ok()?;
    let Some(dispatch) = dispatch else {
        return inbox.next().await;
    };
    let work = async {
        await_origin(&dispatch.origin).await?;
        desktop_entry::resolve(
            request,
            &dispatch.origin,
            Some(&dispatch.active),
            &dispatch.runtime,
        )
        .await
    };
    let mut manual_navigation = dispatch.navigation.clone();
    let mut work = std::pin::pin!(work);
    loop {
        tokio::select! {
            biased;
            newer = inbox.next() => match newer {
                #[cfg(any(target_os = "linux", windows))]
                Some(LaunchEvent::Reopen) => activate(this, cx),
                navigation @ Some(LaunchEvent::Navigate(_)) => return navigation,
                None => return None,
            },
            _ = manual_navigation.changed() => return inbox.next().await,
            result = &mut work => {
                if !inbox.has_newer() {
                    match result {
                        Ok(resolved) => {
                            let _updated = this.update_in(cx, |this, window, cx| {
                                if this.finish_launch(&dispatch, resolved, cx)
                                    && !window.is_window_active()
                                {
                                    window.activate_window();
                                }
                            });
                        }
                        Err(error) => tracing::info!(%error, "desktop navigation could not be resolved"),
                    }
                }
                return inbox.next().await;
            }
        }
    }
}

async fn await_origin(origin: &PaseoClient) -> Result<(), LaunchError> {
    let mut states = origin.connection();
    loop {
        match &*states.borrow_and_update() {
            PaseoConnection::Connected { .. } => return Ok(()),
            PaseoConnection::Connecting
            | PaseoConnection::Disconnected {
                error:
                    PaseoError::IdentityUnavailable
                    | PaseoError::ConnectFailed
                    | PaseoError::Disconnected,
                ..
            } => {}
            PaseoConnection::Disconnected { error, .. } => return Err((*error).into()),
        }
        // Retry is solely for admission. Once resolution starts, never
        // replay a project add whose reply might have been lost.
        states
            .changed()
            .await
            .map_err(|_closed| PaseoError::Disconnected)?;
    }
}

#[cfg(any(target_os = "linux", windows))]
fn activate(this: &WeakEntity<Desktop>, cx: &mut AsyncWindowContext) {
    let _updated = this.update_in(cx, |_, window, _| {
        if !window.is_window_active() {
            window.activate_window();
        }
    });
}

impl Desktop {
    fn launch_dispatch(
        &self,
        request: &LaunchRequest,
        cx: &mut Context<'_, Self>,
    ) -> Option<Dispatch> {
        self.prevent_workspace_restore(cx);
        // The folder was picked on this computer. A direct endpoint may be
        // another computer with a different filesystem at the same path.
        if matches!(request, LaunchRequest::Project(_)) && self.local.is_none() {
            tracing::info!("desktop project open requires the configured local daemon");
            return None;
        }
        let manager = self.manager.as_ref()?;
        let active = &self.scope.as_ref()?.page;
        Some(Dispatch {
            navigation: self.navigation.subscribe(),
            selection: active.selection.read(cx).clone(),
            origin: manager.client.clone(),
            active: active.client.clone(),
            runtime: manager.runtime.clone(),
        })
    }

    fn finish_launch(
        &mut self,
        dispatch: &Dispatch,
        resolved: ResolvedLaunch,
        cx: &mut Context<'_, Self>,
    ) -> bool {
        let Some(scope) = &self.scope else {
            return false;
        };
        if dispatch.navigation.has_changed().unwrap_or(true)
            || &dispatch.selection != scope.page.selection.read(cx)
            || !resolved.is_current()
        {
            return false;
        }
        let resolved_connection = resolved.client.connection();
        let manages_target = dispatch
            .origin
            .connection()
            .same_channel(&resolved_connection);
        let target = (!manages_target).then_some(resolved.host);
        if !scope
            .page
            .client
            .connection()
            .same_channel(&resolved_connection)
        {
            self.activate_scope(target, resolved.client, dispatch.runtime.clone(), cx);
        }
        if let Some(scope) = &self.scope {
            let route = match &resolved.route {
                LaunchRoute::Project(_) => Route::Projects,
                LaunchRoute::Agent(_) => Route::Agents,
            };
            resolved.route.select(&scope.page.selection, cx);
            self.show(route, cx);
        }
        true
    }
}
