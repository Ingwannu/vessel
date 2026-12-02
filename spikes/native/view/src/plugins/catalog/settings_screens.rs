//! Admin-only settings screen discovery keeps its separate contribution
//! namespace, even when a plugin also declares a regular screen of the same id.

use vessel_proto::plugins::{
    ButtonBehavior, Caption, ChoiceOption, ContributionContent, ContributionId, ControlContent,
    MenuEntry, PluginAddress, PluginId, SettingsId, SettingsKey, Surface,
};

use crate::devices::MachineKey;

use super::{Catalogs, FoundScreen, ScreenAddress};

/// One settings screen's menu item with its captured installation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredSettingsScreen {
    /// Node alias, plugin id and local screen id.
    pub at: ScreenAddress,
    /// Node identity and exact helper generation.
    pub installation: PluginAddress,
    /// Text written by the plugin rather than the management menu.
    pub title: Caption,
    /// The single editable document binding, when this surface declares one.
    pub binding: Option<SelectBinding>,
}

/// The settings screen's supported top-level string property.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectBinding {
    /// Control identity within the surface.
    pub control: ContributionId,
    /// Document declared by the plugin.
    pub settings: SettingsId,
    /// Top-level property in that document.
    pub key: SettingsKey,
    /// Values the active declaration admits.
    pub options: Vec<ChoiceOption>,
}

impl Catalogs {
    /// The settings screens offered by a running installation on `machine`.
    #[must_use]
    pub fn settings_screens(
        &self,
        machine: &MachineKey,
        plugin: &PluginId,
    ) -> Vec<DeclaredSettingsScreen> {
        let Some(catalog) = self.current(machine).filter(|catalog| catalog.may_invoke) else {
            return Vec::new();
        };
        let Some(installation) = catalog
            .catalog
            .installations()
            .iter()
            .find(|installation| &installation.address().plugin == plugin)
        else {
            return Vec::new();
        };
        installation
            .document()
            .contributions()
            .iter()
            .filter_map(|item| {
                let ContributionContent::SettingsScreen { surface } = &item.content else {
                    return None;
                };
                Some(DeclaredSettingsScreen {
                    at: ScreenAddress {
                        machine: machine.clone(),
                        plugin: plugin.clone(),
                        screen: item.id.clone(),
                    },
                    installation: installation.address().clone(),
                    title: item.title.clone(),
                    binding: document_binding(surface).ok()?,
                })
            })
            .collect()
    }

    /// Resolve a settings screen while the captured installation is still current.
    #[must_use]
    pub fn settings_screen(&self, at: &DeclaredSettingsScreen) -> Option<FoundScreen<'_>> {
        let catalog = self
            .current(&at.at.machine)
            .filter(|catalog| catalog.may_invoke)?;
        let installation = catalog
            .catalog
            .installations()
            .iter()
            .find(|installation| installation.address() == &at.installation)?;
        if installation.address().plugin != at.at.plugin {
            return None;
        }
        installation
            .document()
            .contributions()
            .iter()
            .find_map(|item| {
                let ContributionContent::SettingsScreen { surface } = &item.content else {
                    return None;
                };
                (item.id == at.at.screen && document_binding(surface).ok()? == at.binding)
                    .then_some(FoundScreen {
                        installation,
                        title: item.title.as_str(),
                        surface,
                        may_invoke: true,
                    })
            })
    }
}

// Offer complete surfaces. This adapter supports one select in the main layout.
fn document_binding(surface: &Surface) -> Result<Option<SelectBinding>, ()> {
    let mut binding = None;
    for control in &surface.controls {
        let next = match &control.content {
            ControlContent::SettingsSelect {
                settings,
                key,
                options,
                ..
            } => Some(SelectBinding {
                control: control.id.clone(),
                settings: settings.clone(),
                key: key.clone(),
                options: options.clone(),
            }),
            ControlContent::SettingsSwitch { .. } | ControlContent::SettingsInput { .. } => {
                return Err(());
            }
            ControlContent::Stack { surface }
            | ControlContent::Row { surface }
            | ControlContent::Section { surface, .. }
            | ControlContent::Card { surface } => document_binding(surface)?,
            ControlContent::Button { button } if button_uses_settings(&button.behavior) => {
                return Err(());
            }
            ControlContent::Button { .. }
            | ControlContent::Text { .. }
            | ControlContent::Markdown { .. }
            | ControlContent::TextField { .. }
            | ControlContent::Choice { .. }
            | ControlContent::Toggle { .. }
            | ControlContent::Status { .. } => None,
        };
        if let Some(next) = next
            && binding.replace(next).is_some()
        {
            return Err(());
        }
    }
    Ok(binding)
}

fn button_uses_settings(behavior: &ButtonBehavior) -> bool {
    match behavior {
        ButtonBehavior::Action { .. } => false,
        ButtonBehavior::Popover { surface } => !matches!(document_binding(surface), Ok(None)),
        ButtonBehavior::Menu { items } => items.iter().any(|item| match item {
            MenuEntry::Separator { .. } => false,
            MenuEntry::Item { behavior, .. } => button_uses_settings(behavior),
        }),
    }
}
