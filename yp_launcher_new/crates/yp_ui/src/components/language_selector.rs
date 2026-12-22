use std::rc::Rc;

use gpui::{
    Anchor, Animation, AnimationExt, App, ElementId, IntoElement, RenderOnce, Window, div,
    prelude::*, pulsating_between, px, relative,
};
use yp_i18n::{Locale, Strings};

use super::button::{Button, ButtonSize, ButtonStyle, IconButton};
use super::icon::{Icon, IconName, IconSize};
use super::menu::{ContextMenu, ContextMenuEntry, PopoverMenu};
use super::tooltip::Tooltip;
use crate::actions::SetLocale;
use crate::i18n::ActiveStrings;
use crate::styled_ext::{h_flex, v_flex};
use crate::theme::{ActiveTheme, Color, ResponsiveExt, ThemeId};
use crate::traits::{ButtonCommon, Toggleable};

pub struct LanguageSelector {
    id: ElementId,
    icon_size: IconSize,
    anchor: Anchor,
    attach: Anchor,
}

crate::impl_into_element!(LanguageSelector);

impl Default for LanguageSelector {
    fn default() -> Self {
        Self::new()
    }
}

impl LanguageSelector {
    pub fn new() -> Self {
        Self {
            id: ElementId::Name("yp-language-selector".into()),
            icon_size: IconSize::Medium,
            anchor: Anchor::TopRight,
            attach: Anchor::BottomRight,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn icon_size(mut self, size: IconSize) -> Self {
        self.icon_size = size;
        self
    }

    pub fn anchor(mut self, anchor: Anchor) -> Self {
        self.anchor = anchor;
        self
    }

    pub fn attach(mut self, attach: Anchor) -> Self {
        self.attach = attach;
        self
    }
}

impl RenderOnce for LanguageSelector {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let tooltip = cx.t().tooltip_language();
        let icon_size = self.icon_size;
        PopoverMenu::<ContextMenu>::new(self.id)
            .accessible_label(tooltip)
            .anchor(self.anchor)
            .attach(self.attach)
            .trigger_with(move |open, _, cx| {
                if cx.theme().id == ThemeId::NierNew {
                    return Button::new("yp-language-trigger", cx.active_locale().display_name())
                        .style(ButtonStyle::Link)
                        .start_icon(IconName::Language)
                        .end_icon(IconName::KeyboardArrowDown)
                        .into_any_element();
                }
                IconButton::new("yp-language-trigger", IconName::Language)
                    .icon_size(icon_size)
                    .icon_color(Color::Accent)
                    .size(ButtonSize::Compact)
                    .toggle_state(open)
                    .tooltip(Tooltip::text(tooltip))
                    .into_any_element()
            })
            .menu(|window, cx| {
                let current = cx.active_locale();
                Some(ContextMenu::build(window, cx, |mut menu, _, _| {
                    for locale in Locale::ALL {
                        let selected = locale == current;
                        menu = menu.item(
                            ContextMenuEntry::new(locale.display_name())
                                .icon(if selected {
                                    IconName::Check
                                } else {
                                    IconName::Language
                                })
                                .icon_color(if selected {
                                    Color::Accent
                                } else {
                                    Color::Secondary
                                })
                                .selected(selected)
                                .handler(move |window, cx| {
                                    window.dispatch_action(Box::new(SetLocale { locale }), cx);
                                }),
                        );
                    }
                    menu.separator().custom_row(move |window, cx| {
                        let sizes = window.sizes(cx);
                        let theme = cx.theme().clone();
                        let notice = cx.t().language_support_notice();
                        let english = Strings::for_locale(Locale::En).language_support_notice();
                        let show_english = cx.active_locale() != Locale::En;
                        h_flex()
                            .items_start()
                            .gap(sizes.spacing_sm)
                            .max_w(px(240.))
                            .child(
                                Icon::new(IconName::InfoOutline)
                                    .size(IconSize::Small)
                                    .color(Color::Warning),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .min_w_0()
                                    .gap(sizes.spacing_xs)
                                    .text_size(sizes.font_xs)
                                    .line_height(relative(1.35))
                                    .text_color(theme.colors.text_muted)
                                    .child(v_flex().child(super::text::Text::new(notice)))
                                    .when(show_english, |this| {
                                        this.child(
                                            v_flex()
                                                .italic()
                                                .text_color(
                                                    theme
                                                        .colors
                                                        .text_muted
                                                        .opacity(theme.alpha.glass),
                                                )
                                                .child(super::text::Text::new(english)),
                                        )
                                    }),
                            )
                            .into_any_element()
                    })
                }))
            })
    }
}

pub struct ThemeToggle {
    id: ElementId,
    icon_size: IconSize,
    highlight: bool,
    on_open: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
}

crate::impl_into_element!(ThemeToggle);

impl Default for ThemeToggle {
    fn default() -> Self {
        Self::new()
    }
}

impl ThemeToggle {
    pub fn new() -> Self {
        Self {
            id: ElementId::Name("yp-theme-toggle".into()),
            icon_size: IconSize::Medium,
            highlight: false,
            on_open: None,
        }
    }

    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    pub fn icon_size(mut self, size: IconSize) -> Self {
        self.icon_size = size;
        self
    }

    pub fn highlight(mut self, highlight: bool) -> Self {
        self.highlight = highlight;
        self
    }

    pub fn on_open(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_open = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ThemeToggle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = cx.t();
        let active = cx.theme().id;
        let label = strings.menu_appearance();
        let icon_size = self.icon_size;
        let highlight = self.highlight;
        let on_open = self.on_open;
        PopoverMenu::<ContextMenu>::new(self.id)
            .accessible_label(label)
            .anchor(Anchor::TopRight)
            .attach(Anchor::BottomRight)
            .trigger_with(move |open, window, cx| {
                if active == ThemeId::NierNew {
                    return Button::new("appearance-trigger", label)
                        .style(ButtonStyle::Link)
                        .end_icon(IconName::KeyboardArrowDown)
                        .into_any_element();
                }
                let blink = highlight && !open;
                let tooltip = if blink {
                    strings.ui_appearance_new_design()
                } else {
                    label
                };
                let button = IconButton::new("appearance-trigger", IconName::WbSunnyOutlined)
                    .icon_size(icon_size)
                    .size(ButtonSize::Compact)
                    .when(blink, |this| this.icon_color(Color::Accent))
                    .tooltip(Tooltip::text(tooltip));
                if !blink {
                    return button.into_any_element();
                }
                let theme = cx.theme();
                let accent = theme.colors.accent_primary;
                let radius = window.sizes(cx).border_radius;
                let reduced = yp_nier_ui::ReducedMotion::enabled(cx);
                let glow = div()
                    .id("appearance-hint-glow")
                    .absolute()
                    .inset_0()
                    .rounded(radius)
                    .border_2()
                    .border_color(accent)
                    .bg(accent.opacity(theme.alpha.hover));
                let dot = div()
                    .id("appearance-hint-dot")
                    .debug_selector(|| "appearance-hint-dot".to_owned())
                    .absolute()
                    .top(px(-2.))
                    .right(px(-2.))
                    .size(px(6.))
                    .rounded_full()
                    .bg(accent);
                let glow = if reduced {
                    glow.opacity(0.85).into_any_element()
                } else {
                    glow.with_animation(
                        "appearance-hint-blink",
                        Animation::new(theme.motion.pulse)
                            .repeat()
                            .with_easing(pulsating_between(0.1, 1.0)),
                        |this, delta| this.opacity(delta),
                    )
                    .into_any_element()
                };
                let dot = if reduced {
                    dot.into_any_element()
                } else {
                    dot.with_animation(
                        "appearance-hint-dot-blink",
                        Animation::new(theme.motion.pulse)
                            .repeat()
                            .with_easing(pulsating_between(0.25, 1.0)),
                        |this, delta| this.opacity(delta),
                    )
                    .into_any_element()
                };
                div()
                    .relative()
                    .child(glow)
                    .child(button)
                    .child(dot)
                    .into_any_element()
            })
            .menu(move |window, cx| {
                if let Some(on_open) = &on_open {
                    on_open(window, cx);
                }
                Some(ContextMenu::build(window, cx, move |menu, _, cx| {
                    let menu = [
                        (ThemeId::Dark, strings.theme_toggle_to_dark()),
                        (ThemeId::Nier, strings.theme_toggle_to_nier()),
                        (ThemeId::NierNew, strings.theme_toggle_to_nier_new()),
                    ]
                    .into_iter()
                    .fold(menu.header(label), |menu, (id, title)| {
                        menu.item(
                            ContextMenuEntry::new(title)
                                .selected(active == id)
                                .handler(move |_, cx| crate::theme::set_theme(id, cx)),
                        )
                    });
                    if active == ThemeId::NierNew {
                        let reduced = yp_nier_ui::ReducedMotion::enabled(cx);
                        let menu = menu.separator().item(
                            ContextMenuEntry::new(strings.menu_reduce_motion())
                                .toggle(reduced)
                                .handler(move |_, cx| {
                                    cx.set_global(yp_nier_ui::ReducedMotion(!reduced));
                                    cx.refresh_windows();
                                }),
                        );
                        let percent = crate::theme::MenuTextSize::percent(cx);
                        crate::theme::MenuTextSize::OPTIONS.into_iter().fold(
                            menu.header(strings.menu_text_size()),
                            |menu, size| {
                                menu.item(
                                    ContextMenuEntry::new(format!("{size}%"))
                                        .selected(size == percent)
                                        .handler(move |_, cx| {
                                            cx.set_global(crate::theme::MenuTextSize::new(size));
                                            cx.refresh_windows();
                                        }),
                                )
                            },
                        )
                    } else {
                        menu
                    }
                }))
            })
    }
}
