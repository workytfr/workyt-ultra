//! Les blocs, illustrations, réponses de révision et formules restent éditables.
use super::*;

pub(super) enum Layout {
    Steps,
    Compare,
    Formula,
    Slides,
}

pub(super) fn build(
    name: &str,
    level: &str,
    subject: &str,
    pic: &str,
    subtitle: &str,
    layout: Layout,
    sections: [(&str, &str); 3],
    question: &str,
    answer: &str,
    formula: &str,
) -> Document {
    let (accent, soft) = match pic {
        "fonctions" => (BLUE_INK, 0xE9F0FF),
        "physique" => (GREEN, 0xE4F6E9),
        "langues" | "litterature" => (PURPLE, 0xF2E6FF),
        "philosophie" => (Rgba::hex(0x096965), 0xDDF5EE),
        _ => (ORANGE_DARK, 0xFFE9D9),
    };
    if matches!(layout, Layout::Slides) {
        let mut d = Document::new(name, 1120., 630.);
        d.pages.clear();
        for (i, (label, detail)) in sections.iter().enumerate() {
            let mut p = Page::new(if i == 1 { Rgba::hex(soft) } else { WHITE }, Paper::Blank);
            let els = &mut p.elements;
            els.push(text(
                74.,
                62.,
                800.,
                1,
                &format!("{subject}   /   {name}"),
                "Montserrat",
                18.,
                accent,
            ));
            els.push(line(74., 110., 972., 0., accent, 2.));
            els.push(title(74., 164., 770., label, 48., INK));
            els.push(text(74., 255., 665., 5, detail, "Montserrat", 27., INK));
            els.push(art_el(
                ArtSource::Workyt,
                pic,
                813.,
                187.,
                172.,
                Some(accent),
            ));
            els.push(text(
                74.,
                544.,
                840.,
                2,
                if i == 2 { question } else { subtitle },
                "Montserrat",
                17.,
                INK2,
            ));
            els.push(title(
                954.,
                540.,
                98.,
                &format!("{} / 3", i + 1),
                21.,
                accent,
            ));
            d.pages.push(p);
        }
        return d;
    }
    let w = A4W - 2. * M;
    let mut els = Vec::new();
    let icon = header_pic(A4W, ArtSource::Workyt, pic, 84., Some(accent));
    header(
        &mut els,
        A4W,
        &format!("{subject} · {level}"),
        name,
        subtitle,
        icon,
        accent,
        soft,
    );
    let style = |label| (label, soft, accent);
    match layout {
        Layout::Steps => {
            for (i, (label, body)) in sections.into_iter().enumerate() {
                let y = 229. + i as f32 * 184.;
                els.push(shape(
                    ShapeKind::Rect,
                    M,
                    y,
                    64.,
                    64.,
                    Some(Rgba::hex(soft)),
                    None,
                    20.,
                ));
                els.push(centered(title(
                    M,
                    y + 14.,
                    64.,
                    &format!("{:02}", i + 1),
                    27.,
                    accent,
                )));
                els.push(title(M + 88., y + 2., w - 88., label, 24., INK));
                els.push(text(
                    M + 88.,
                    y + 51.,
                    w - 88.,
                    4,
                    body,
                    "Montserrat",
                    17.,
                    INK2,
                ));
                els.push(line(M, y + 158., w, 0., LINE, 1.));
            }
        }
        Layout::Compare => {
            let half = (w - 16.) / 2.;
            for (i, (label, body)) in sections[..2].iter().copied().enumerate() {
                let x = M + i as f32 * (half + 16.);
                els.push(boxed_s(
                    x,
                    232.,
                    half,
                    9,
                    if i == 0 {
                        style(label)
                    } else {
                        (label, 0xF3E8FF, PURPLE)
                    },
                    body,
                    17.,
                ));
            }
            els.push(title(M, 555., w, sections[2].0, 25., accent));
            els.push(text(M, 614., w, 5, sections[2].1, "Montserrat", 18., INK));
            els.push(line(M, 775., w, 0., LINE, 2.));
        }
        Layout::Formula => {
            els.push(boxed(M, 222., w, 3, style(sections[0].0), sections[0].1));
            els.push(math(M, 368., w, 82., formula, accent));
            els.push(boxed(
                M,
                470.,
                w,
                3,
                ("Exemple", 0xFFF6D9, ORANGE_DARK),
                sections[1].1,
            ));
            els.push(boxed(
                M,
                630.,
                w,
                3,
                ("Point de vigilance", 0xFFE9ED, RED),
                sections[2].1,
            ));
        }
        Layout::Slides => unreachable!(),
    }
    els.push(title(M, 808., w, "Je vérifie", 24., accent));
    card(&mut els, 866., w, 5, question, answer);
    footer(&mut els, A4W, A4H);
    doc(name, A4W, A4H, Paper::Blank, els)
}
