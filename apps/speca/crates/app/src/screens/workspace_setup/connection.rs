use super::{Marketplace, Page, WorkspaceSetup, footer};
use components::{Button, Card, Field, Input, Label};
use gpui::{Context, Div, Window, prelude::*};

impl WorkspaceSetup {
    fn connection_error(&self) -> Option<(usize, &'static str)> {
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
            return Some((0, "Enter a Git repository URL."));
        }
        if name.is_empty() {
            return Some((1, "Enter a marketplace name."));
        }
        self.marketplaces
            .iter()
            .any(|m| name.eq_ignore_ascii_case(&m.name))
            .then_some((1, "A marketplace already uses this name."))
    }

    fn connect_marketplace(&mut self, cx: &mut Context<Self>) {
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

    pub(super) fn connection(&self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let error = self.connection_error();
        let mut card = Card::new().title("Connect marketplace");
        for (i, (id, label)) in [
            ("market-url", "Git repository URL"),
            ("market-name", "Marketplace name"),
        ]
        .into_iter()
        .enumerate()
        {
            let focus = self.focus(id, window, cx);
            let error = error.filter(|(index, _)| *index == i);
            let input = Input::new(id, self.connection[i].clone())
                .focus_handle(&focus)
                .invalid(error.is_some())
                .select_on_focus()
                .on_change(cx.listener(move |s, value: &String, _, cx| {
                    s.connection[i].clone_from(value);
                    cx.notify();
                }))
                .on_submit(cx.listener(|s, _, _, cx| s.connect_marketplace(cx)))
                .render(t, window, cx)
                .aria_label(label)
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
                .child(self.navigate("cancel-connect", "Cancel", Page::Marketplace, cx))
                .child(
                    Button::new("connect", "Connect")
                        .disabled(error.is_some())
                        .on_click(cx.listener(|s, _, _, cx| s.connect_marketplace(cx)))
                        .render(t)
                        .debug_selector(|| "connect".into()),
                ),
        )
        .render(t)
    }
}
