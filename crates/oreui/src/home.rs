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

/// Top bar, big character in the middle, Play and two buttons below.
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

    // Barra do topo
    let top = h * 0.025;
    let bar = h * 0.085;
    let gap = h * 0.012;
    let item = w * 0.13;
    let mut x = (w - (item * 4.0 + gap * 3.0)) * 0.5;
    let title = [x, top, x + item, top + bar];
    canvas.fill(title, [30, 30, 34, 220])?;
    canvas.text_centred(launcher::PRODUCT_NAME, title, CAPTION, TEXT, false)?;
    canvas.frame(title, EDGE, red)?;
    x += item + gap;
    for (label, target, color) in [
        ("Skins", MenuScreen::DressingRoom, red),
        ("Options", MenuScreen::Settings, red),
        // Zeqa: por enquanto abre a lista de servidores.
        ("Zeqa", MenuScreen::Servers, green),
    ] {
        let b = [x, top, x + item, top + bar];
        widgets::button(
            canvas,
            view,
            b,
            Variant::Neutral,
            label,
            Some(MenuAction::Navigate(target)),
        )?;
        canvas.frame(b, EDGE, color)?;
        x += item + gap;
    }

    // Nick e personagem
    let width = (w * 0.42).min(h * 1.0);
    let left = (w - width) * 0.5;
    let right = left + width;
    canvas.text_centred(
        launcher::menu::profile::current_name(view),
        [left, h * 0.125, right, h * 0.185],
        HEADER5,
        TEXT,
        false,
    )?;
    let preview = [left, h * 0.19, right, h * 0.535];

    // Botões
    let play = [left, h * 0.55, right, h * 0.665];
    widgets::button(
        canvas,
        view,
        play,
        Variant::Hero,
        "Jogar",
        Some(MenuAction::Navigate(MenuScreen::Play)),
    )?;
    canvas.frame(play, EDGE, red)?;

    let middle = w * 0.5;
    for (bounds, label, target) in [
        (
            [left, h * 0.68, middle - gap * 0.5, h * 0.765],
            "Server",
            MenuScreen::Servers,
        ),
        (
            [middle + gap * 0.5, h * 0.68, right, h * 0.765],
            "Options",
            MenuScreen::Settings,
        ),
    ] {
        widgets::button(
            canvas,
            view,
            bounds,
            Variant::Secondary,
            label,
            Some(MenuAction::Navigate(target)),
        )?;
        canvas.frame(bounds, EDGE, red)?;
    }

    // Rodapé original (conta / Sign in)
    let footer_top = h * 0.8;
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
