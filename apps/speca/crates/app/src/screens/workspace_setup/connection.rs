use super::{Marketplace, Page, SetupEvent, SetupView, WorkspaceSetup, footer};
use components::{Button, Card, Field, Input, Label};
use gpui::{App, Context, Div, Window, prelude::*};

pub enum ConnectionError {
    InvalidUrl,
    MissingName,
    DuplicateName,
}

impl ConnectionError {
    fn field_message(self) -> (usize, &'static str) {
        match self {
            Self::InvalidUrl => (0, "Enter a Git repository URL."),
            Self::MissingName => (1, "Enter a marketplace name."),
            Self::DuplicateName => (1, "A marketplace already uses this name."),
        }
    }
}

pub struct MarketplaceConnection<'a> {
    pub url: &'a str,
    pub name: &'a str,
    pub error: Option<ConnectionError>,
}

impl WorkspaceSetup {
    pub(super) fn connection_error(&self) -> Option<ConnectionError> {
        let address = self.connection[0].trim();
        let name = self.connection[1].trim();
        let ssh = address
            .strip_prefix("git@")
            .and_then(|path| path.split_once(':'))
            .is_some_and(|(host, repo)| !host.is_empty() && !repo.is_empty());
        let url = url::Url::parse(address).is_ok_and(|url| {
            matches!(url.scheme(), "https" | "http" | "ssh" | "git")
                && url.has_host()
                && url.password().is_none()
                && !url.path().trim_matches('/').is_empty()
        });
        if address.contains(char::is_whitespace) || !(ssh || url) {
            return Some(ConnectionError::InvalidUrl);
        }
        if name.is_empty() {
            return Some(ConnectionError::MissingName);
        }
        self.marketplaces
            .iter()
            .any(|m| name.eq_ignore_ascii_case(&m.name))
            .then_some(ConnectionError::DuplicateName)
    }

    pub(super) fn connect_marketplace(&mut self, cx: &mut Context<Self>) {
        if self.connection_error().is_some() {
            return;
        }
        self.marketplaces.push(Marketplace {
            name: self.connection[1].trim().to_owned(),
            packages: (self.connect)(self.connection[0].trim()),
        });
        self.connection = Default::default();
        self.open_picker(cx);
        self.reveal_marketplace(self.marketplaces.len() - 1);
    }
}

impl SetupView {
    pub fn connection(
        &self,
        data: MarketplaceConnection<'_>,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let t = self.theme;
        let error = data.error.map(ConnectionError::field_message);
        let mut card = Card::new().title("Connect marketplace");
        for (i, (id, label, value)) in [
            ("market-url", "Git repository URL", data.url),
            ("market-name", "Marketplace name", data.name),
        ]
        .into_iter()
        .enumerate()
        {
            let focus = self.focus(id, window, cx);
            let error = error.filter(|(index, _)| *index == i);
            let input = Input::new(id, value.to_owned())
                .focus_handle(&focus)
                .invalid(error.is_some())
                .select_on_focus()
                .on_change(
                    self.on(move |value: &String| SetupEvent::ConnectionChanged(i, value.clone())),
                )
                .on_submit(self.on(|_| SetupEvent::Connect))
                .render(t, window, cx)
                .aria_label(label)
                .when_some(error, |field, (_, reason)| field.aria_description(reason))
                .debug_selector(move || id.into());
            card = card.content(
                Field::new(
                    ("connect-field", i),
                    Label::new(label).for_control(&focus),
                    input,
                )
                .error(error.map_or("", |(_, reason)| reason))
                .render(t),
            );
        }
        card.footer(
            footer()
                .child(self.navigate("cancel-connect", "Cancel", Page::Marketplace))
                .child(
                    Button::new("connect", "Connect")
                        .disabled(error.is_some())
                        .on_click(self.on(|_| SetupEvent::Connect))
                        .render(t)
                        .debug_selector(|| "connect".into()),
                ),
        )
        .render(t)
    }
}
