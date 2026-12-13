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

/// Tela RustyBed: imagens próprias no fundo, na barra e nos botões.
fn draw_layout(
    canvas: &mut Canvas<'_>,
    view: &MenuView,
    size: [f32; 2],
    portrait: Option<IconRef>,
    _translate: Translate<'_>,
    layout: layout::Layout,
) -> Result<Option<CharacterPreview>, PaintError> {
    let gold = [242, 182, 50, 255];
    let [w, h] = size;
    let art = canvas.artwork;
    let image = |key: &str| art.and_then(|art| art.get(key)).copied();
    let screen = canvas.begin_focus_region(focus::SCREEN, [0.0, 0.0, w, h], None, true)?;
    canvas.focus_delegate(Some(MenuAction::Navigate(MenuScreen::Play)), None);

    // Fundo: cobre a tela sem esticar
    if let Some(icon) = image("rusty_fundo") {
        let width = w.max(h * 2.333);
        let height = width / 2.333;
        let x = (w - width) * 0.5;
        let y = (h - height) * 0.5;
        canvas.icon_ref(icon, [x, y, x + width, y + height])?;
    } else {
        canvas.fill([0.0, 0.0, w, h], [18, 16, 28, 255])?;
    }

    // Barra do topo e áreas de toque (pixels dentro da imagem, de 1098)
    let bar = [w * 0.017, h * 0.005, w * 0.993, h * 0.088];
    if let Some(icon) = image("rusty_barra") {
        canvas.icon_ref(icon, bar)?;
    }
    for (start, end, target) in [
        (291.0, 369.0, MenuScreen::DressingRoom),
        (207.0, 285.0, MenuScreen::Social),
        (591.0, 656.0, MenuScreen::Servers),
        (1014.0, 1038.0, MenuScreen::Settings),
    ] {
        let unit = (bar[2] - bar[0]) / 1098.0;
        canvas.hit(
            MenuAction::Navigate(target),
            [bar[0] + start * unit, bar[1], bar[0] + end * unit, bar[3]],
        )?;
    }

    canvas.text_centred(
        launcher::menu::profile::current_name(view),
        [w * 0.3, h * 0.11, w * 0.7, h * 0.17],
        HEADER5,
        TEXT,
        false,
    )?;
    let preview = [w * 0.3, h * 0.18, w * 0.7, h * 0.575];

    for (key, label, r, target) in [
        ("rusty_ranked", "Partida Ranqueada", [0.284, 0.590, 0.754, 0.713], Some(MenuScreen::Servers)),
        ("rusty_comecar", "Começar", [0.293, 0.718, 0.501, 0.837], Some(MenuScreen::Play)),
        ("rusty_config", "=", [0.505, 0.713, 0.561, 0.837], Some(MenuScreen::Settings)),
        ("rusty_ranks", "Ranks", [0.566, 0.718, 0.740, 0.830], None),
    ] {
        let b = [w * r[0], h * r[1], w * r[2], h * r[3]];
        let action = target.map(MenuAction::Navigate);
        if let Some(icon) = image(key) {
            canvas.icon_ref(icon, b)?;
            if let Some(action) = action {
                canvas.hit(action, b)?;
            }
        } else {
            gold_button(canvas, view, b, label, gold, action)?;
        }
    }

    // Rodapé original (login)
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

/// Botão próprio do launcher: fundo preto, borda colorida e base mais escura.
fn gold_button(
    canvas: &mut Canvas<'_>,
    view: &MenuView,
    bounds: Bounds,
    label: &str,
    border: [u8; 4],
    action: Option<MenuAction>,
) -> Result<(), PaintError> {
    let mut face = bounds;
    let mut fill = [24, 22, 24, 235];
    if let Some(action) = action {
        let state = canvas.interaction(view, Some(action));
        let motion = canvas.feedback(state, true, false, Kind::Surface);
        fill = motion.color(fill, [58, 46, 22, 245], [90, 66, 18, 255]);
        face[1] += canvas.r(0.2) * motion.press;
    }
    canvas.fill(face, fill)?;
    let base = canvas.r(0.5);
    canvas.fill([face[0], face[3] - base, face[2], face[3]], [70, 50, 14, 255])?;
    canvas.frame(face, EDGE, border)?;
    let color = if action.is_some() {
        [255, 214, 90, 255]
    } else {
        [140, 132, 116, 255]
    };
    canvas.text_centred(label, face, CAPTION, color, false)?;
    if let Some(action) = action {
        canvas.hit(action, bounds)?;
    }
    Ok(())
}
