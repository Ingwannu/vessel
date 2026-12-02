//! Typed effects for marketplace navigation and deliberate host writes.

use vessel_app_link::paseo::{
    plugins::{
        Enablement, PluginError, PluginId,
        display_settings::{self, Snapshot, Values},
        marketplace::{
            self, DirectorySource, InstallSource, Installation, Listing, ListingDetail, ListingId,
        },
    },
    transport::{PaseoClient, PaseoGeneration},
};
use vessel_proto::plugins::PluginStatus;

pub(super) enum Action {
    Browse,
    Listing(ListingId),
    Inspect(DirectorySource),
    Install(InstallSource),
    ReadHost,
    EnableHost,
    Reload(PluginId),
    ReadSettings(PluginId),
    SaveSettings(PluginId, Snapshot, Values),
}

pub(super) enum Reply {
    Browse(Vec<Listing>),
    Listing(ListingDetail),
    Inspected(InstallSource),
    Installed(Installation),
    Host(Enablement),
    Activated,
    Reloaded(PluginStatus),
    Settings(Snapshot),
    Saved(Snapshot),
}

impl Action {
    pub(super) const fn changes_host(&self) -> bool {
        match self {
            Self::Install(_) | Self::EnableHost | Self::Reload(_) | Self::SaveSettings(..) => true,
            Self::Browse
            | Self::Listing(_)
            | Self::Inspect(_)
            | Self::ReadHost
            | Self::ReadSettings(_) => false,
        }
    }

    pub(super) async fn run(
        self,
        client: &PaseoClient,
        generation: PaseoGeneration,
    ) -> Result<Reply, PluginError> {
        match self {
            Self::Browse => marketplace::listings(client, generation)
                .await
                .map(Reply::Browse),
            Self::Listing(id) => marketplace::listing(client, generation, &id)
                .await
                .map(Reply::Listing),
            Self::Inspect(path) => {
                let id = marketplace::inspect(client, generation, &path).await?;
                Ok(Reply::Inspected(InstallSource::Directory(path, id)))
            }
            Self::Install(source) => marketplace::install(client, generation, &source)
                .await
                .map(Reply::Installed),
            Self::ReadHost => marketplace::host_switch(client, generation)
                .await
                .map(Reply::Host),
            Self::EnableHost => marketplace::enable_host(client, generation)
                .await
                .map(|()| Reply::Activated),
            Self::Reload(id) => marketplace::reload(client, generation, &id)
                .await
                .map(Reply::Reloaded),
            Self::ReadSettings(id) => display_settings::read(client, generation, &id)
                .await
                .map(Reply::Settings),
            Self::SaveSettings(id, snapshot, values) => {
                display_settings::save(client, generation, &id, &snapshot, values)
                    .await
                    .map(Reply::Saved)
            }
        }
    }
}
