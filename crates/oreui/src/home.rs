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
    let gold = [242, 182, 50, 255];
    let green = [110, 220, 70, 255];
    let [w, h] = size;
    // Fundo original: faixas do céu escuro ao dourado e montanhas
    let sky = [
        [18, 16, 28, 255],
        [34, 25, 32, 255],
        [58, 39, 30, 255],
        [90, 60, 24, 255],
        [138, 90, 18, 255],
    ];
    for (i, color) in sky.into_iter().enumerate() {
        let y = h * 0.2 * i as f32;
        canvas.fill([0.0, y, w, y + h * 0.2], color)?;
    }
    let peaks = [0.70, 0.62, 0.74, 0.58, 0.68, 0.64, 0.76, 0.60, 0.72, 0.66];
    for (i, peak) in peaks.into_iter().enumerate() {
        let x = w * 0.1 * i as f32;
        canvas.fill([x, h * peak, x + w * 0.1, h], [36, 26, 14, 255])?;
    }
    let screen = canvas.begin_focus_region(focus::SCREEN, [0.0, 0.0, w, h], None, true)?;
    canvas.focus_delegate(Some(MenuAction::Navigate(MenuScreen::Play)), None);

    // Barra do topo: (rótulo, x inicial, largura) em fração da tela
    let top = h * 0.025;
    let bar_bottom = top + h * 0.085;
    for (label, start, size_x, target, color) in [
        ("Minecraft", 0.02, 0.10, None, gold),
        ("Home", 0.12, 0.07, None, gold),
        ("Mods", 0.19, 0.09, None, gold),
        ("Community", 0.28, 0.11, None, gold),
        ("Cosmetics", 0.39, 0.11, Some(MenuScreen::DressingRoom), gold),
        ("Hosting", 0.50, 0.10, None, gold),
        // Zeqa: por enquanto abre a lista de servidores.
        ("Zeqa", 0.65, 0.09, Some(MenuScreen::Servers), green),
        ("Conta", 0.74, 0.09, Some(MenuScreen::Settings), gold),
        ("10", 0.83, 0.05, None, gold),
        ("Store", 0.88, 0.10, None, gold),
    ] {
        let b = [w * start, top, w * (start + size_x), bar_bottom];
        gold_button(canvas, view, b, label, color, target.map(MenuAction::Navigate))?;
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
    gold_button(canvas, view, ranked, "Partida Ranqueada", gold, Some(MenuAction::Navigate(MenuScreen::Servers)))?;

    let gap = h * 0.012;
    let first = left + width * 0.45;
    let second = first + width * 0.15;
    for (x0, x1, label, target) in [
        (left, first, "Começar", Some(MenuScreen::Play)),
        (first + gap, second, "=", Some(MenuScreen::Settings)),
        (second + gap, right, "Ranks", None),
    ] {
        let b = [x0, h * 0.73, x1, h * 0.825];
        gold_button(canvas, view, b, label, gold, target.map(MenuAction::Navigate))?;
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
