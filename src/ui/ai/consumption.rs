use super::*;
use ai::usage::{self, Period, Stats, Tokens};

fn number(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i != 0 && (digits.len() - i) % 3 == 0 {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

fn count(period: Period) -> String {
    if period.requests > 0 && period.measured == 0 {
        return "Non communiqué".into();
    }
    let total = period.tokens.total;
    format!(
        "{} token{}{}",
        number(total),
        if total == 1 { "" } else { "s" },
        if period.requests > period.measured {
            "*"
        } else {
            ""
        }
    )
}

fn split_text((input, output): (u64, u64)) -> String {
    format!("Entrée {}   ·   Sortie {}", number(input), number(output))
}

pub(super) fn response(ui: &mut Ui, tokens: Option<Tokens>) {
    let mut p = Period::default();
    p.add(tokens);
    let label = format!("{}  Cette demande · {}", ph::CHART_BAR, count(p));
    let r = ui.label(
        RichText::new(label)
            .font(theme::semibold(11.))
            .color(theme::ORANGE_DARK),
    );
    if let Some(split) = tokens.and_then(|t| t.split) {
        r.on_hover_text(split_text(split));
    }
}

pub(super) fn show(ui: &mut Ui, id: &str) {
    let Some(stats) = usage::stats(id) else {
        ui.label(
            RichText::new("Consommation indisponible")
                .size(11.)
                .color(theme::MUTED),
        );
        return;
    };
    ui.push_id(("ai-usage", id), |ui| display(ui, stats));
}

fn display(ui: &mut Ui, stats: Stats) {
    ui.add_space(2.);
    let id = ui.make_persistent_id("expanded");
    let mut expanded = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let caret = if expanded {
        ph::CARET_UP
    } else {
        ph::CARET_DOWN
    };
    let label = format!(
        "{}  Aujourd’hui  ·  {}   {}",
        ph::CHART_BAR,
        count(stats.today),
        caret
    );
    let button = egui::Button::new(
        RichText::new(label)
            .font(theme::semibold(11.))
            .color(theme::ORANGE_DARK),
    )
    .fill(theme::ORANGE_WASH)
    .stroke(egui::Stroke::NONE)
    .corner_radius(7.)
    .wrap();
    if ui
        .add_sized([ui.available_width(), 24.], button)
        .on_hover_text("Consommation IA dans Workyt Ultra")
        .clicked()
    {
        expanded = !expanded;
        ui.data_mut(|d| d.insert_temp(id, expanded));
    }
    if !expanded {
        return;
    }
    ui.add_space(3.);
    ui.label(
        RichText::new("Consommation IA")
            .font(theme::semibold(12.))
            .color(theme::INK),
    );
    if stats.last.requests > 0 {
        row(ui, "Dernière demande", stats.last);
    }
    row(ui, "Aujourd’hui", stats.today);
    row(ui, "Ce mois", stats.month);
    if stats.month.measured < stats.month.requests {
        ui.label(RichText::new("Le fournisseur n’a pas transmis tous les chiffres. Les totaux partiels portent un astérisque.").size(10.5).color(theme::INK2));
    }
    ui.label(RichText::new("Générations Workyt sur ce PC, même si tu refuses l’aperçu. Le quota restant de ton compte n’est pas inclus.").size(10.5).color(theme::INK2));
}

fn row(ui: &mut Ui, title: &str, period: Period) {
    ui.add_space(2.);
    ui.horizontal_wrapped(|ui| {
        ui.label(
            RichText::new(title)
                .font(theme::semibold(11.))
                .color(theme::INK),
        );
        ui.label(
            RichText::new(count(period))
                .font(theme::semibold(11.))
                .color(theme::ORANGE_DARK),
        );
    });
    let mut detail = format!(
        "{} demande{}",
        number(period.requests),
        if period.requests == 1 { "" } else { "s" }
    );
    if let Some(split) = period.tokens.split {
        if period.tokens.total > 0 {
            let (r, _) =
                ui.allocate_exact_size(vec2(ui.available_width(), 4.), egui::Sense::hover());
            let mid = r.left() + r.width() * (split.0 as f32 / period.tokens.total as f32).min(1.);
            ui.painter().rect_filled(r, 2., theme::ULTRA_C);
            ui.painter()
                .with_clip_rect(egui::Rect::from_min_max(r.min, pos2(mid, r.bottom())))
                .rect_filled(r, 2., theme::ORANGE);
        }
        detail = format!("{}   ·   {}", detail, split_text(split));
    }
    ui.label(RichText::new(detail).size(10.5).color(theme::INK2));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detail_par_clic_et_largeur_a_150_pour_cent() {
        let ctx = egui::Context::default();
        let _fonts = crate::fonts::FontBook::install(&ctx);
        theme::apply(&ctx);
        let mut stats = Stats::default();
        let t = Tokens {
            total: 1_210_300,
            split: Some((1_205_000, 5300)),
        };
        stats.today.add(Some(t));
        stats.last.add(Some(t));
        stats.month.add(Some(t));
        stats.month.add(None);
        assert_eq!(count(stats.month), "1 210 300 tokens*");
        let mut frame = |events| {
            let mut input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    vec2(236., 560.),
                )),
                events,
                ..Default::default()
            };
            input
                .viewports
                .get_mut(&egui::ViewportId::ROOT)
                .unwrap()
                .native_pixels_per_point = Some(1.5);
            let mut output = ctx.run_ui(input, |ui| {
                display(ui, stats);
                assert!(ui.min_rect().width() <= 237.);
            });
            output.textures_delta.clear();
            let mut labels = Vec::new();
            for item in output.shapes {
                if let egui::Shape::Text(t) = item.shape {
                    let bounds = egui::Rect::from_min_size(t.pos, t.galley.size());
                    assert!(
                        !t.galley.elided
                            && bounds.right() <= 237.
                            && item.clip_rect.expand(1.).contains_rect(bounds),
                        "{} {bounds:?}",
                        t.galley.text()
                    );
                    labels.push((t.galley.text().to_owned(), bounds.center()));
                }
            }
            labels
        };
        let folded = frame(vec![]);
        assert!(!folded.iter().any(|(s, _)| s == "Ce mois"));
        let pos = folded
            .iter()
            .find(|(s, _)| s.contains("Aujourd’hui"))
            .unwrap()
            .1;
        let click = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        frame(vec![egui::Event::PointerMoved(pos), click(true)]);
        let expanded = frame(vec![click(false)]);
        for label in [
            "Ce mois",
            "Dernière demande",
            "Entrée 1 205 000",
            "Sortie 5 300",
            "1 210 300 tokens*",
        ] {
            assert!(expanded.iter().any(|(s, _)| s.contains(label)), "{label}");
        }
        frame(vec![click(true)]);
        assert!(!frame(vec![click(false)])
            .iter()
            .any(|(s, _)| s == "Ce mois"));
    }
}
