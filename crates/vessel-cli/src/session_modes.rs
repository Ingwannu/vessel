//! Query or change the mode reported for one live session.

use vessel_proto::{
    ChoiceValue, OptionCategory, OptionChoice, OptionId, OptionKind, OptionValueId, SessionOption,
};

use crate::{
    args::Target, connect::connect, error::CliError, io, render, selector::SessionSelector,
};

pub(crate) async fn list(target: &Target, session: &SessionSelector) -> Result<(), CliError> {
    let client = connect(target).await?.client;
    let id = session.resolve_id(&client).await?;
    let options = client.session_options(id).await?;
    Ok(io::out(render::session_modes(id, &options).as_bytes()).await?)
}

pub(crate) async fn set(
    target: &Target,
    session: &SessionSelector,
    mode: String,
    option: Option<String>,
) -> Result<(), CliError> {
    let mode = OptionValueId::new(mode);
    let option = option.map(OptionId::new);
    let client = connect(target).await?.client;
    let id = session.resolve_id(&client).await?;
    let options = client.session_options(id).await?;
    let choice = select(&options, &mode, option.as_ref())?;

    let reported = client.set_option(id, choice.clone()).await?;
    let mut confirmed = reported.iter().filter(|option| option.id == choice.id);
    let exact = confirmed.next().is_some_and(|option| {
        option.category == OptionCategory::Mode && option.choice().as_ref() == Some(&choice)
    });
    if !exact || confirmed.next().is_some() {
        return Err(CliError::SessionModeReceipt(id));
    }
    Ok(io::out(format!("{id}: {} = {mode}\n", choice.id).as_bytes()).await?)
}

fn select(
    options: &[SessionOption],
    mode: &OptionValueId,
    wanted: Option<&OptionId>,
) -> Result<OptionChoice, CliError> {
    let mut offered = options.iter().filter(|option| {
        option.category == OptionCategory::Mode
            && wanted.is_none_or(|id| &option.id == id)
            && matches!(&option.kind, OptionKind::Select { values, .. } if values.iter().any(|value| &value.id == mode))
    });
    let selected = offered.next().ok_or(CliError::Usage(
        "the requested value is not an advertised mode for the selected option",
    ))?;
    if options
        .iter()
        .filter(|option| option.id == selected.id)
        .nth(1)
        .is_some()
    {
        return Err(CliError::Usage(
            "the provider reported a duplicate option ID",
        ));
    }
    if offered.next().is_some() {
        return Err(CliError::Usage(
            "the requested mode matches several options, so specify --option",
        ));
    }
    Ok(OptionChoice {
        id: selected.id.clone(),
        value: ChoiceValue::Select {
            value: mode.clone(),
        },
    })
}
