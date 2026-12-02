//! Follow authenticated generations so project and host requests are refreshed
//! after reconnect and retired when their connection is replaced.

use gpui::{Context, Task};
use vessel_app_link::paseo::transport::{PaseoClient, PaseoConnection, PaseoGeneration};

pub(super) fn follow<V: 'static>(
    client: &PaseoClient,
    changed: fn(&mut V, &PaseoConnection, &mut Context<'_, V>),
    cx: &mut Context<'_, V>,
) -> Task<()> {
    let mut connection = client.connection();
    cx.spawn(async move |this, cx| {
        loop {
            let state = connection.borrow_and_update().clone();
            if this
                .update(cx, |this, cx| changed(this, &state, cx))
                .is_err()
                || connection.changed().await.is_err()
            {
                break;
            }
        }
    })
}

// The network watch may advance before GPUI observes its notification.
pub(super) fn is_current(client: &PaseoClient, expected: PaseoGeneration) -> bool {
    generation(&client.connection().borrow()) == Some(expected)
}

pub(super) const fn generation(state: &PaseoConnection) -> Option<PaseoGeneration> {
    match state {
        PaseoConnection::Connected { generation, .. } => Some(*generation),
        PaseoConnection::Connecting | PaseoConnection::Disconnected { .. } => None,
    }
}
