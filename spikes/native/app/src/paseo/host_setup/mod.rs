//! Mounted host enrollment and device invitation views.

mod pair;
mod registration;

use gpui::{AnyView, App, AppContext as _, Context, Task};
use vessel_app_link::paseo::transport::{PaseoClient, PaseoConnection};

use super::PageContext;

pub(super) use registration::{Registration, RegistrationChanged};

pub(super) fn mount_pair_device(page: &PageContext, cx: &mut App) -> AnyView {
    cx.new(|cx| pair::PairDevice::new(page.clone(), cx)).into()
}

fn follow<V: 'static>(
    client: &PaseoClient,
    update: fn(&mut V, &PaseoConnection, &mut Context<'_, V>),
    cx: &mut Context<'_, V>,
) -> Task<()> {
    let mut connection = client.connection();
    cx.spawn(async move |this, cx| {
        loop {
            let state = connection.borrow_and_update().clone();
            if this
                .update(cx, |this, cx| update(this, &state, cx))
                .is_err()
                || connection.changed().await.is_err()
            {
                break;
            }
        }
    })
}
