//! About the program.

use super::*;

pub fn page(cx: &Cx) -> Node<Msg> {
    let th = cx.t;
    let open = |url: &str| link(th, t(T::OpenLink), Some(Icon::ExternalLink), Msg::Do(Cmd::Link(url.into())));
    let mut author = picture(crate::assets::author());
    author.kind = Kind::Picture { image: crate::assets::author(), cover: true, radius: 24.0 };
    let head = card(th).fill_w().pad(26.0).child(
        row().fill_w().gap(22.0).child(crate::brand::mark(76.0)).child(
            col()
                .fill_w()
                .gap(4.0)
                .child(text("Atlas ScreenShot", 24.0, th.text).weight(650).face(Face::Display).role(Role::Heading))
                .child(body(th, t(T::AboutTagline)))
                .child(
                    text(tf(T::AboutVersion, &[("v", crate::model::VERSION)]), 12.5, th.text3)
                        .pad_ltrb(0.0, 4.0, 0.0, 0.0),
                ),
        ),
    );
    let creator = row()
        .fill_w()
        .pad(18.0)
        .gap(16.0)
        .child(author.size(48.0, 48.0))
        .child(
            col()
                .fill_w()
                .gap(2.0)
                .child(text(t(T::AboutCreator), 12.0, th.text3))
                .child(text("Sergio Sant'Ana Júnior", 14.5, th.text).weight(620))
                .child(small(th, t(T::AboutBio))),
        )
        .child(link(
            th,
            "LinkedIn",
            Some(Icon::ExternalLink),
            Msg::Do(Cmd::Link("https://www.linkedin.com/in/sergiosantanacloud/".into())),
        ));
    col().gap(18.0).child(head).child(group(
        th,
        "",
        vec![
            creator,
            setting(th, Icon::Globe, "Jornada 365", t(T::AboutCommunity), open("https://jornada365.cloud")),
            setting(
                th,
                Icon::FileText,
                t(T::AboutSource),
                t(T::AboutSourceText),
                open("https://github.com/sesantanajr/Atlas-ScreenShot"),
            ),
            setting(th, Icon::ShieldCheck, t(T::AboutPrivacy), t(T::AboutPrivacyText), col()),
        ],
    ))
}
