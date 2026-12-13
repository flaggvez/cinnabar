//! The owner's home layout keeps play, identity and utility actions together.
#![allow(dead_code, unused_imports)]

mod footer;
mod layout;
#[cfg(test)]
mod tests;

use super::{
    CharacterPreview, focus,
    motion::{Kind, mix, opacity},
    paint::{Bounds, Canvas},
    theme::{CAPTION, EDGE, HEADER5, NEUTRAL80, OUTLINE, TEXT, TEXT_DIMMER, TEXT_DIMMEST},
    widgets::{self, Variant},
};
use launcher::menu::{MenuAction, MenuScreen, MenuView};
use ui::IconRef;
use ui_engine::engine::screen::PaintError;
use ui_engine::engine::screen::Translate;

pub(super) fn draw(
    canvas: &mut Canvas<'_>,
    view: &MenuView,
    size: [f32; 2],
    portrait: Option<IconRef>,
    translate: Translate<'_>,
) -> Result<Option<CharacterPreview>, PaintError> {
    let layout = layout::Layout::new(
        canvas.rem,
        size,
        canvas.title_artwork,
        view.feeds.home.live_event.is_some(),
        super::updates::available(view),
    );
    let preview = canvas.with_scale(layout.scale, |canvas| {
        draw_layout(canvas, view, size, portrait, translate, layout)
    })?;
    super::updates::notice(canvas, view, size)?;
    Ok(preview)
}

/// Top bar, big character in the middle, ranked and start buttons below.
fn draw_layout(
    canvas: &mut Canvas<'_>,
    view: &MenuView,
    size: [f32; 2],
    portrait: Option<IconRef>,
    _translate: Translate<'_>,
    layout: layout::Layout,
) -> Result<Option<CharacterPreview>, PaintError> {
    let red = [220, 40, 50, 255];
    let green = [110, 220, 70, 255];
    let [w, h] = size;
    canvas.overlay(size, [20, 0, 0, 120])?;
    let screen = canvas.begin_focus_region(focus::SCREEN, [0.0, 0.0, w, h], None, true)?;
    canvas.focus_delegate(Some(MenuAction::Navigate(MenuScreen::Play)), None);

    // Barra do topo: (rótulo, x inicial, largura) em fração da tela
    let top = h * 0.025;
    let bar_bottom = top + h * 0.085;
    for (label, start, size_x, target, color) in [
        ("Minecraft", 0.02, 0.10, None, red),
        ("Home", 0.12, 0.07, None, red),
        ("Mods", 0.19, 0.09, None, red),
        ("Community", 0.28, 0.11, None, red),
        ("Cosmetics", 0.39, 0.11, Some(MenuScreen::DressingRoom), red),
        ("Hosting", 0.50, 0.10, None, red),
        // Zeqa: por enquanto abre a lista de servidores.
        ("Zeqa", 0.65, 0.09, Some(MenuScreen::Servers), green),
        ("Conta", 0.74, 0.09, Some(MenuScreen::Settings), red),
        ("10", 0.83, 0.05, None, red),
        ("Store", 0.88, 0.10, None, red),
    ] {
        let b = [w * start, top, w * (start + size_x), bar_bottom];
        widgets::button(
            canvas,
            view,
            b,
            Variant::Neutral,
            label,
            target.map(MenuAction::Navigate),
        )?;
        canvas.frame(b, EDGE, color)?;
    }

    // Nick e personagem
    let width = (w * 0.42).min(h * 1.0);
    let left = (w - width) * 0.5;
    let right = left + width;
    canvas.text_centred(
        launcher::menu::profile::current_name(view),
        [left, h * 0.13, right, h * 0.19],
        HEADER5,
        TEXT,
        false,
    )?;
    let preview = [left, h * 0.20, right, h * 0.58];

    // Botões
    let ranked = [left, h * 0.60, right, h * 0.71];
    widgets::button(
        canvas,
        view,
        ranked,
        Variant::Hero,
        "Partida Ranqueada",
        Some(MenuAction::Navigate(MenuScreen::Servers)),
    )?;
    canvas.frame(ranked, EDGE, red)?;

    let gap = h * 0.012;
    let first = left + width * 0.45;
    let second = first + width * 0.15;
    for (x0, x1, label, target) in [
        (left, first, "Começar", Some(MenuScreen::Servers)),
        (first + gap, second, "=", Some(MenuScreen::Settings)),
        (second + gap, right, "Ranks", None),
    ] {
        let b = [x0, h * 0.73, x1, h * 0.825];
        widgets::button(
            canvas,
            view,
            b,
            Variant::Secondary,
            label,
            target.map(MenuAction::Navigate),
        )?;
        canvas.frame(b, EDGE, red)?;
    }

    // Rodapé original (conta / Sign in)
    let footer_top = h * 0.86;
    let footer_width = w.min(layout.width);
    let footer_left = (w - footer_width) * 0.5;
    footer::draw(
        canvas,
        view,
        [
            footer_left,
            footer_top,
            footer_left + footer_width,
            footer_top + layout.footer_height,
        ],
        layout.compact_footer,
        portrait,
    )?;
    canvas.end_focus_region(screen);
    Ok(Some(CharacterPreview {
        control: preview,
        clip: preview,
    }))
}

/// Draws a lighter home surface while leaving the panorama visible beneath it.
fn panel(canvas: &mut Canvas<'_>, bounds: Bounds) -> Result<(), PaintError> {
    let role = canvas.role(NEUTRAL80);
    let mut fill = role.fill;
    fill[3] = 200;
    canvas.fill(bounds, fill)?;
    let mut border = role.border;
    border[3] = 160;
    canvas.frame(bounds, EDGE, border)
}

/// Draws a compact text link with the menu's focus and press feedback.
fn link(
    canvas: &mut Canvas<'_>,
    view: &MenuView,
    bounds: Bounds,
    label: &str,
    action: MenuAction,
) -> Result<(), PaintError> {
    let state = canvas.interaction(view, Some(action));
    let motion = canvas.feedback(state, true, false, Kind::Surface);
    let down = canvas.r(0.2) * motion.press;
    let face = [bounds[0], bounds[1] + down, bounds[2], bounds[3]];
    let role = canvas.role(NEUTRAL80);
    canvas.fill(face, motion.color(role.fill, role.hovered, role.pressed))?;
    if motion.focus > 0.0 {
        canvas.frame(face, EDGE, opacity(OUTLINE, motion.focus))?;
    }
    canvas.text_centred(
        label,
        face,
        CAPTION,
        mix(TEXT_DIMMER, TEXT, motion.hover.max(motion.focus)),
        false,
    )?;
    canvas.hit(action, bounds)
}
